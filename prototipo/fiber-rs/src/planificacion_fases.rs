use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FasePrevista { #[serde(deserialize_with = "id_a_string")] pub id: String, pub titulo: String, pub area: String, pub detalle: String, pub archivos: Vec<String> }

fn id_a_string<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Id { Texto(String), Entero(i64) }
    Ok(match Id::deserialize(deserializer)? { Id::Texto(s) => s, Id::Entero(n) => n.to_string() })
}

fn primer_array_json(texto: &str) -> Option<&str> {
    let inicio = texto.find('[')?;
    let mut profundidad = 0;
    let mut en_cadena = false;
    let mut escape = false;
    for (offset, caracter) in texto[inicio..].char_indices() {
        if en_cadena {
            if escape { escape = false; }
            else if caracter == '\\' { escape = true; }
            else if caracter == '"' { en_cadena = false; }
        } else {
            match caracter {
                '"' => en_cadena = true,
                '[' => profundidad += 1,
                ']' => {
                    profundidad -= 1;
                    if profundidad == 0 { return Some(&texto[inicio..inicio + offset + caracter.len_utf8()]); }
                }
                _ => {}
            }
        }
    }
    None
}

pub fn validar_fases(texto: &str) -> Result<Vec<FasePrevista>, String> {
    let json = primer_array_json(texto).unwrap_or(texto);
    let mut fases: Vec<FasePrevista> = serde_json::from_str(json).map_err(|e| format!("JSON de fases inválido: {e}"))?;
    if fases.is_empty() { return Err("El plan debe contener al menos una fase".into()); }
    for f in &mut fases {
        if f.id.trim().is_empty() || f.titulo.trim().is_empty() {
            return Err("El plan contiene una fase sin id o título".into());
        }
        if !matches!(f.area.as_str(), "backend"|"frontend"|"pruebas"|"docs"|"datos"|"otro") { f.area = "otro".into(); }
        if f.detalle.chars().count() > 600 { f.detalle = f.detalle.chars().take(600).collect(); }
        f.archivos = f.archivos.iter().filter_map(|ruta| {
            let ruta = ruta.trim();
            if ruta.is_empty() || ruta.starts_with('/') || ruta.split('/').any(|parte| parte == "..") { return None; }
            if let Some((prefijo, _)) = ruta.split_once('*') {
                let directorio = prefijo.rsplit_once('/').map(|(dir, _)| format!("{dir}/"))?;
                if directorio.split('/').any(|parte| parte == "..") { return None; }
                return Some(directorio);
            }
            Some(ruta.to_owned())
        }).collect();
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
        assert!(validar_fases(&ok.replace("src/lib.rs", "../secreto")).unwrap()[0].archivos.is_empty());
    }

    #[test]
    fn normaliza_campos_informativos_y_rutas() {
        let entrada = r#"[{"id":"1","titulo":"Base","area":"infra","detalle":"Una sola frase.","archivos":["", "/etc/passwd", "../secreto", "src/*.rs", "src/**", "src/lib.rs"]}]"#;
        let fase = &validar_fases(entrada).unwrap()[0];
        assert_eq!(fase.area, "otro");
        assert_eq!(fase.detalle, "Una sola frase.");
        assert_eq!(fase.archivos, ["src/", "src/", "src/lib.rs"]);
    }

    #[test]
    fn permite_archivos_vacios_y_trunca_detalle_largo() {
        let entrada = format!(r#"[{{"id":"1","titulo":"Base","area":"otro","detalle":"{}","archivos":[]}}]"#, "a".repeat(601));
        let fase = &validar_fases(&entrada).unwrap()[0];
        assert_eq!(fase.detalle.chars().count(), 600);
        assert!(fase.archivos.is_empty());
    }

    #[test]
    fn rechaza_solo_campos_obligatorios_ausentes_o_json_invalido() {
        for entrada in [r#"[{"titulo":"Base","area":"otro","detalle":"","archivos":[]}]"#, r#"[{"id":"1","area":"otro","detalle":"","archivos":[]}]"#, "no json"] {
            assert!(validar_fases(entrada).is_err());
        }
    }

    fn fases_con_id(id: &str) -> String {
        format!(r#"[{{"id":{id},"titulo":"Base","area":"backend","detalle":"Crear la base. Verificar compilación.","archivos":["src/lib.rs"]}},{{"id":"2","titulo":"UI","area":"frontend","detalle":"Añadir vista. Revisar flujo.","archivos":["src/view.rs"]}}]"#)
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
}
