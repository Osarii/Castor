use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FasePrevista { pub id: String, pub titulo: String, pub area: String, pub detalle: String, pub archivos: Vec<String> }

pub fn validar_fases(texto: &str) -> Result<Vec<FasePrevista>, String> {
    let fases: Vec<FasePrevista> = serde_json::from_str(texto).map_err(|e| format!("JSON de fases inválido: {e}"))?;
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
}
