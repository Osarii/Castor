use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FasePrevista {
    #[serde(deserialize_with = "id_a_string")]
    pub id: String,
    pub titulo: String,
    pub area: String,
    pub detalle: String,
    pub archivos: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depende_de: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cuenta: Option<String>,
}

fn id_a_string<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Id {
        Texto(String),
        Entero(i64),
    }
    Ok(match Id::deserialize(deserializer)? {
        Id::Texto(s) => s,
        Id::Entero(n) => n.to_string(),
    })
}

fn primer_array_json(texto: &str) -> Option<&str> {
    let inicio = texto.find('[')?;
    let mut profundidad = 0;
    let mut en_cadena = false;
    let mut escape = false;
    for (offset, caracter) in texto[inicio..].char_indices() {
        if en_cadena {
            if escape {
                escape = false;
            } else if caracter == '\\' {
                escape = true;
            } else if caracter == '"' {
                en_cadena = false;
            }
        } else {
            match caracter {
                '"' => en_cadena = true,
                '[' => profundidad += 1,
                ']' => {
                    profundidad -= 1;
                    if profundidad == 0 {
                        return Some(&texto[inicio..inicio + offset + caracter.len_utf8()]);
                    }
                }
                _ => {}
            }
        }
    }
    None
}

pub fn validar_fases(texto: &str) -> Result<Vec<FasePrevista>, String> {
    let json = primer_array_json(texto).unwrap_or(texto);
    let mut fases: Vec<FasePrevista> =
        serde_json::from_str(json).map_err(|e| format!("JSON de fases inválido: {e}"))?;
    if fases.is_empty() {
        return Err("El plan debe contener al menos una fase".into());
    }
    for f in &mut fases {
        if f.id.trim().is_empty() || f.titulo.trim().is_empty() {
            return Err("El plan contiene una fase sin id o título".into());
        }
        if !matches!(
            f.area.as_str(),
            "backend" | "frontend" | "pruebas" | "docs" | "datos" | "otro"
        ) {
            f.area = "otro".into();
        }
        if f.detalle.chars().count() > 600 {
            f.detalle = f.detalle.chars().take(600).collect();
        }
        f.archivos = f
            .archivos
            .iter()
            .filter_map(|ruta| {
            let ruta = ruta.trim();
                if ruta.is_empty()
                    || ruta.starts_with('/')
                    || ruta.split('/').any(|parte| parte == "..")
                {
                    return None;
                }
            if let Some((prefijo, _)) = ruta.split_once('*') {
                let directorio = prefijo.rsplit_once('/').map(|(dir, _)| format!("{dir}/"))?;
                    if directorio.split('/').any(|parte| parte == "..") {
                        return None;
                    }
                return Some(directorio);
            }
            Some(ruta.to_owned())
            })
            .collect();
        let mut archivos = std::mem::take(&mut f.archivos);
        archivos.sort();
        archivos.dedup();
        for ruta in archivos {
            if !f.archivos.last().is_some_and(|prev| prev.ends_with('/') && ruta.starts_with(prev)) {
                f.archivos.push(ruta);
            }
        }
    }
    let indices: HashMap<_, _> = fases
        .iter()
        .enumerate()
        .map(|(i, f)| (f.id.as_str(), i))
        .collect();
    if indices.len() != fases.len() {
        return Err("El plan contiene ids de fase duplicados".into());
    }
    let deps: Vec<Vec<usize>> = fases
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let ids = f
                .depende_de
                .as_ref()
                .map(|d| d.iter().map(String::as_str).collect::<Vec<_>>())
                .unwrap_or_else(|| {
                    if i == 0 {
                        vec![]
                    } else {
                        vec![fases[i - 1].id.as_str()]
                    }
                });
            let mut unicos = HashSet::new();
            ids.into_iter()
                .map(|id| {
                    if !unicos.insert(id) {
                        return Err(format!("La fase '{}' repite la dependencia '{id}'", f.id));
                    }
                    if id == f.id {
                        return Err(format!("La fase '{}' no puede depender de sí misma", f.id));
                    }
                    indices.get(id).copied().ok_or_else(|| {
                        format!("La fase '{}' depende del id inexistente '{id}'", f.id)
                    })
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<_, _>>()?;
    let mut estado = vec![0u8; fases.len()];
    fn visitar(i: usize, deps: &[Vec<usize>], estado: &mut [u8]) -> bool {
        if estado[i] == 1 {
            return false;
        }
        if estado[i] == 2 {
            return true;
        }
        estado[i] = 1;
        if deps[i].iter().all(|&d| visitar(d, deps, estado)) {
            estado[i] = 2;
            true
        } else {
            false
        }
    }
    if (0..fases.len()).any(|i| !visitar(i, &deps, &mut estado)) {
        return Err("El plan contiene un ciclo de dependencias entre fases".into());
    }
    let mut alcanzables = vec![HashSet::new(); fases.len()];
    fn ancestros(i: usize, deps: &[Vec<usize>], cache: &mut [HashSet<usize>]) {
        for &d in &deps[i] {
            if cache[i].insert(d) {
                ancestros(d, deps, cache);
                let anteriores = cache[d].clone();
                cache[i].extend(anteriores);
            }
        }
    }
    for i in 0..fases.len() {
        ancestros(i, &deps, &mut alcanzables);
    }
    for i in 0..fases.len() {
        for j in i + 1..fases.len() {
            if alcanzables[i].contains(&j) || alcanzables[j].contains(&i) {
                continue;
            }
            let compartidos: Vec<_> = fases[i]
                .archivos
                .iter()
                .filter(|a| fases[j].archivos.contains(a))
                .collect();
            if !compartidos.is_empty() {
                return Err(format!(
                    "Las fases '{}' y '{}' son independientes pero comparten archivos: {}",
                    fases[i].id,
                    fases[j].id,
                    compartidos
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
        }
    }
    Ok(fases)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valida_estructura_y_rechaza_array_vacio() {
        let ok = r#"[{"id":"1","titulo":"Base","area":"backend","detalle":"Crear la base. Verificar compilación.","archivos":["src/lib.rs"]},{"id":"2","titulo":"UI","area":"frontend","detalle":"Añadir vista. Revisar flujo.","archivos":["src/view.rs"]}]"#;
        assert_eq!(validar_fases(ok).unwrap().len(), 2);
        assert!(validar_fases("[]").is_err());
        assert!(
            validar_fases(&ok.replace("src/lib.rs", "../secreto")).unwrap()[0]
                .archivos
                .is_empty()
        );
    }

    #[test]
    fn normaliza_campos_informativos_y_rutas() {
        let entrada = r#"[{"id":"1","titulo":"Base","area":"infra","detalle":"Una sola frase.","archivos":["", "/etc/passwd", "../secreto", "src/*.rs", "src/**", "src/lib.rs"]}]"#;
        let fase = &validar_fases(entrada).unwrap()[0];
        assert_eq!(fase.area, "otro");
        assert_eq!(fase.detalle, "Una sola frase.");
        assert_eq!(fase.archivos, ["src/"]);
    }

    #[test]
    fn compacta_directorios_sin_confundir_prefijos_de_nombres() {
        let entrada = r#"[{"id":"1","titulo":"Base","area":"backend","detalle":"","archivos":["src/a.ts","src/","src/sub/b.ts","src2/a.ts","LEEME.md","LEEME.md"]}]"#;
        assert_eq!(validar_fases(entrada).unwrap()[0].archivos, ["LEEME.md", "src/", "src2/a.ts"]);
    }

    #[test]
    fn permite_archivos_vacios_y_trunca_detalle_largo() {
        let entrada = format!(
            r#"[{{"id":"1","titulo":"Base","area":"otro","detalle":"{}","archivos":[]}}]"#,
            "a".repeat(601)
        );
        let fase = &validar_fases(&entrada).unwrap()[0];
        assert_eq!(fase.detalle.chars().count(), 600);
        assert!(fase.archivos.is_empty());
    }

    #[test]
    fn rechaza_solo_campos_obligatorios_ausentes_o_json_invalido() {
        for entrada in [
            r#"[{"titulo":"Base","area":"otro","detalle":"","archivos":[]}]"#,
            r#"[{"id":"1","area":"otro","detalle":"","archivos":[]}]"#,
            "no json",
        ] {
            assert!(validar_fases(entrada).is_err());
        }
    }

    fn fases_con_id(id: &str) -> String {
        format!(
            r#"[{{"id":{id},"titulo":"Base","area":"backend","detalle":"Crear la base. Verificar compilación.","archivos":["src/lib.rs"]}},{{"id":"2","titulo":"UI","area":"frontend","detalle":"Añadir vista. Revisar flujo.","archivos":["src/view.rs"]}}]"#
        )
    }

    #[test]
    fn acepta_id_numerico() {
        assert_eq!(validar_fases(&fases_con_id("1")).unwrap()[0].id, "1");
    }

    #[test]
    fn acepta_bloque_markdown() {
        let entrada = format!("```json\n{}\n```", fases_con_id("\"1\""));
        assert_eq!(validar_fases(&entrada).unwrap().len(), 2);
    }

    #[test]
    fn acepta_texto_alrededor_del_array() {
        let entrada = format!("Resultado del agente:\n{}\nFin.", fases_con_id("\"1\""));
        assert_eq!(validar_fases(&entrada).unwrap().len(), 2);
    }

    fn fase(id: &str, archivos: &[&str], depende_de: Option<Vec<&str>>) -> String {
        let mut value = serde_json::json!({"id":id,"titulo":id,"area":"otro","detalle":"x","archivos":archivos});
        if let Some(deps) = depende_de {
            value["depende_de"] = serde_json::json!(deps);
        }
        value.to_string()
    }

    #[test]
    fn rechaza_ciclo_e_id_inexistente() {
        assert!(validar_fases(&format!(
            "[{},{}]",
            fase("a", &["a.rs"], Some(vec!["b"])),
            fase("b", &["b.rs"], Some(vec!["a"]))
        ))
        .unwrap_err()
        .contains("ciclo"));
        assert!(validar_fases(&format!(
            "[{}]",
            fase("a", &["a.rs"], Some(vec!["fantasma"]))
        ))
        .unwrap_err()
        .contains("inexistente"));
    }

    #[test]
    fn rechaza_ids_duplicados_dependencia_repetida_y_archivos_independientes_compartidos() {
        assert!(validar_fases(&format!(
            "[{},{}]",
            fase("a", &["a.rs"], None),
            fase("a", &["b.rs"], None)
        ))
        .unwrap_err()
        .contains("duplicados"));
        assert!(validar_fases(&format!(
            "[{},{}]",
            fase("a", &["a.rs"], None),
            fase("b", &["b.rs"], Some(vec!["a", "a"]))
        ))
        .unwrap_err()
        .contains("repite"));
        let e = validar_fases(&format!(
            "[{},{}]",
            fase("a", &["shared.rs"], Some(vec![])),
            fase("b", &["shared.rs"], Some(vec![]))
        ))
        .unwrap_err();
        assert!(e.contains("a") && e.contains("b") && e.contains("shared.rs"));
    }

    #[test]
    fn ausencia_de_dependencias_preserva_cadena_y_compartir_archivo_en_secuencia_es_valido() {
        let fases = validar_fases(&format!(
            "[{},{}]",
            fase("a", &["shared.rs"], None),
            fase("b", &["shared.rs"], None)
        ))
        .unwrap();
        assert_eq!(fases[0].depende_de, None);
        assert_eq!(fases[1].depende_de, None);
    }
}
