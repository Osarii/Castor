//! Lectura y escritura de evidencia por corrida (`evidence/<run_id>.json`).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReciboInvocacion {
    pub agent: String,
    pub role: String,
    pub executable: String,
    pub exit_code: i32,
    pub termination: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EvidenciaCorrida {
    pub run_id: String,
    pub project_id: String,
    pub mode: String,
    pub status: String,
    pub objective: String,
    pub changed_files: Vec<String>,
    pub provider_invocations: u32,
    pub receipts: Vec<ReciboInvocacion>,
    #[serde(default)]
    pub audit_verdict: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub extra: Value,
}

pub fn ruta_evidencia(data_dir: &Path, run_id: &str) -> PathBuf {
    data_dir.join("evidence").join(format!("{run_id}.json"))
}

pub fn guardar_evidencia(data_dir: &Path, ev: &EvidenciaCorrida) -> Result<PathBuf, String> {
    let ruta = ruta_evidencia(data_dir, &ev.run_id);
    if let Some(padre) = ruta.parent() {
        std::fs::create_dir_all(padre)
            .map_err(|e| format!("EVIDENCE_MKDIR: no se pudo crear carpeta de evidencia: {e}"))?;
    }
    let json = serde_json::to_string_pretty(ev)
        .map_err(|e| format!("EVIDENCE_SERIALIZE: {e}"))?;
    std::fs::write(&ruta, json)
        .map_err(|e| format!("EVIDENCE_WRITE: no se pudo escribir evidencia: {e}"))?;
    Ok(ruta)
}

pub fn leer_evidencia(data_dir: &Path, run_id: &str) -> Result<EvidenciaCorrida, String> {
    let ruta = ruta_evidencia(data_dir, run_id);
    let texto = std::fs::read_to_string(&ruta)
        .map_err(|e| format!("EVIDENCE_READ: no se pudo leer evidencia: {e}"))?;
    serde_json::from_str(&texto).map_err(|e| format!("EVIDENCE_PARSE: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn guarda_y_lee_evidencia_json_con_mismo_formato() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-ev-{}", Uuid::new_v4()));
        let ev = EvidenciaCorrida {
            run_id: "run-prueba-1".into(),
            project_id: "project-1".into(),
            mode: "mission".into(),
            status: "VERIFIED".into(),
            objective: "Objetivo de prueba".into(),
            changed_files: vec!["src/a.js".into()],
            provider_invocations: 4,
            receipts: vec![ReciboInvocacion {
                agent: "codex".into(),
                role: "implementer".into(),
                executable: "fake-codex".into(),
                exit_code: 0,
                termination: "CONFIRMED".into(),
            }],
            audit_verdict: Some("PASS".into()),
            error: None,
            extra: json!({}),
        };

        let ruta = guardar_evidencia(&dir, &ev).unwrap();
        assert!(ruta.exists());
        let leida = leer_evidencia(&dir, "run-prueba-1").unwrap();
        assert_eq!(leida, ev);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
