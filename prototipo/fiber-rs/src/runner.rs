//! Motor de corridas en memoria con inyección de dobles de prueba (port de `server/live-runner.mjs`).

use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::evidence::{guardar_evidencia, EvidenciaCorrida, ReciboInvocacion};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventoCorrida {
    #[serde(rename = "type")]
    pub tipo: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
}

#[derive(Debug, Clone)]
pub struct CorridaActiva {
    pub id: String,
    pub owner: String,
    pub project_id: String,
    pub status: String,
    pub events: Vec<EventoCorrida>,
}

/// Abstracción para ejecutar una misión; en pruebas se inyecta un doble sin agentes reales.
pub trait EjecutorMision: Send + Sync {
    fn ejecutar(
        &self,
        run_id: &str,
        project_id: &str,
        objetivo: &str,
    ) -> Result<EvidenciaCorrida, String>;
}

/// Ejecutor fail-closed por defecto cuando no hay agentes reales autorizados.
pub struct EjecutorFailClosed;

impl EjecutorMision for EjecutorFailClosed {
    fn ejecutar(
        &self,
        _run_id: &str,
        _project_id: &str,
        _objetivo: &str,
    ) -> Result<EvidenciaCorrida, String> {
        Err("MISSION_NOT_AUTHORIZED: requiere autorización explícita del operador para agentes reales".into())
    }
}

pub struct LiveRunner {
    data_dir: PathBuf,
    ejecutor: Box<dyn EjecutorMision>,
    pub runs: HashMap<String, CorridaActiva>,
    pub provider_invocations: u32,
}

impl LiveRunner {
    pub fn nuevo(data_dir: PathBuf, ejecutor: Box<dyn EjecutorMision>) -> Self {
        Self {
            data_dir,
            ejecutor,
            runs: HashMap::new(),
            provider_invocations: 0,
        }
    }

    pub fn iniciar_mision(
        &mut self,
        owner: &str,
        project_id: &str,
        objetivo: &str,
    ) -> Result<CorridaActiva, String> {
        let run_id = Uuid::new_v4().to_string();
        let mut events = vec![EventoCorrida {
            tipo: "run_started".into(),
            status: "RUNNING".into(),
            message: Some("Misión iniciada".into()),
            result: None,
        }];

        let (status, evidencia) = match self.ejecutor.ejecutar(&run_id, project_id, objetivo) {
            Ok(ev) => {
                self.provider_invocations += ev.provider_invocations;
                events.push(EventoCorrida {
                    tipo: "finished".into(),
                    status: ev.status.clone(),
                    message: None,
                    result: Some(json!({
                        "changed_files": ev.changed_files,
                        "audit": { "verdict": ev.audit_verdict },
                        "error": ev.error,
                    })),
                });
                (ev.status.clone(), ev)
            }
            Err(err) => {
                events.push(EventoCorrida {
                    tipo: "finished".into(),
                    status: "FAILED".into(),
                    message: Some(err.clone()),
                    result: Some(json!({ "error": err })),
                });
                (
                    "FAILED".to_string(),
                    EvidenciaCorrida {
                        run_id: run_id.clone(),
                        project_id: project_id.to_string(),
                        mode: "mission".into(),
                        status: "FAILED".into(),
                        objective: objetivo.to_string(),
                        changed_files: vec![],
                        provider_invocations: 0,
                        receipts: vec![],
                        audit_verdict: None,
                        error: Some(err),
                        extra: json!({}),
                    },
                )
            }
        };

        let _ = guardar_evidencia(&self.data_dir, &evidencia);

        let corrida = CorridaActiva {
            id: run_id.clone(),
            owner: owner.to_string(),
            project_id: project_id.to_string(),
            status,
            events,
        };
        self.runs.insert(run_id, corrida.clone());
        Ok(corrida)
    }

    pub fn construir_evidencia_falsa(
        run_id: &str,
        project_id: &str,
        objetivo: &str,
    ) -> EvidenciaCorrida {
        EvidenciaCorrida {
            run_id: run_id.to_string(),
            project_id: project_id.to_string(),
            mode: "mission".into(),
            status: "VERIFIED".into(),
            objective: objetivo.to_string(),
            changed_files: vec!["src/demo.js".into()],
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
        }
    }
}
