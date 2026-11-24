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
    let fases: Vec<FasePrevista> = serde_json::from_str(json).map_err(|e| format!("JSON de fases inválido: {e}"))?;
    if !(2..=6).contains(&fases.len()) { return Err("El plan debe contener entre 2 y 6 fases".into()); }
    for f in &fases {
        let frases = f.detalle.split_terminator(['.', '!', '?']).filter(|s| !s.trim().is_empty()).count();
        if f.id.trim().is_empty() || f.titulo.trim().is_empty() || !matches!(f.area.as_str(), "backend"|"frontend"|"pruebas"|"docs"|"datos"|"otro") || !(2..=4).contains(&frases) || f.archivos.is_empty() || f.archivos.iter().any(|p| p.is_empty() || p.starts_with('/') || p.split('/').any(|s| s == "..") || p.contains('*')) {
            return Err("El plan contiene una fase incompleta o una ruta no válida".into());
        }
    }
    Ok(fases)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valida_estructura_y_rechaza_fase_incompleta() {
        let ok = r#"[{"id":"1","titulo":"Base","area":"backend","detalle":"Crear la base. Verificar compilación.","archivos":["src/lib.rs"]},{"id":"2","titulo":"UI","area":"frontend","detalle":"Añadir vista. Revisar flujo.","archivos":["src/view.rs"]}]"#;
        assert_eq!(validar_fases(ok).unwrap().len(), 2);
        assert!(validar_fases("[]").is_err());
        assert!(validar_fases(&ok.replace("src/lib.rs", "../secreto")).is_err());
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
