//! Motor de corridas en memoria y utilidades de `server/live-runner.mjs`:
//! `claude_final_text`, `diagnostic_text`, `resolve_executable`, perfiles de sandbox,
//! `credential_probe`, `test_canary_expected`, `runtime_identity` y `LiveRunner`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::evidence::{guardar_evidencia, EvidenciaCorrida, ReciboInvocacion};

/// Extrae el texto final de la salida JSON o JSONL de Claude Code.
pub fn claude_final_text(output: &str) -> String {
    for linea in output.lines().rev() {
        let trim = linea.trim();
        if trim.is_empty() {
            continue;
        }
        if let Ok(val) = serde_json::from_str::<Value>(trim) {
            if let Some(res) = val.get("result").and_then(Value::as_str) {
                return res.to_string();
            }
            if let Some(txt) = val.get("text").and_then(Value::as_str) {
                return txt.to_string();
            }
        }
    }
    output.trim().to_string()
}

/// Recorta un texto de diagnóstico a `limit` caracteres preservando límites UTF-8.
pub fn diagnostic_text(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    text.chars().take(limit).collect()
}

/// Resuelve un ejecutable en `path_env` (separado por `:` en Unix o `;` en Windows).
pub fn resolve_executable(name: &str, path_env: &str) -> Option<PathBuf> {
    if name.trim().is_empty() {
        return None;
    }
    let sep = if cfg!(windows) { ';' } else { ':' };
    for dir in path_env.split(sep).filter(|d| !d.is_empty()) {
        let candidato = Path::new(dir).join(name);
        if candidato.is_file() {
            return Some(candidato);
        }
    }
    None
}

/// Perfil Seatbelt de sandbox de pruebas (solo escritura en `tmp_dir`, sin red).
pub fn build_test_sandbox_profile(worktree: &Path, tmp_dir: &Path) -> String {
    let wt = worktree.to_string_lossy().replace('"', "\\\"");
    let tmp = tmp_dir.to_string_lossy().replace('"', "\\\"");
    format!(
        "(version 1)\n(allow default)\n(deny file-write*)\n(allow file-write* (subpath \"{tmp}\"))\n(allow file-read* (subpath \"{wt}\"))\n(deny network*)"
    )
}

/// Perfil Seatbelt de solo lectura para Claude Supervisor/Auditor (sin escritura en el worktree).
pub fn build_claude_read_only_profile(worktree: &Path, tmp_dir: &Path) -> String {
    let wt = worktree.to_string_lossy().replace('"', "\\\"");
    let tmp = tmp_dir.to_string_lossy().replace('"', "\\\"");
    format!(
        "(version 1)\n(allow default)\n(deny file-write*)\n(allow file-write* (subpath \"{tmp}\"))\n(allow file-read* (subpath \"{wt}\"))"
    )
}

/// Detecta nombres de variables de credenciales que no deberían heredarse en un sandbox limpio.
pub fn credential_probe(env: &HashMap<String, String>) -> Vec<String> {
    const SENSIBLES: &[&str] = &[
        "ANTHROPIC_API_KEY",
        "OPENAI_API_KEY",
        "SUPABASE_SERVICE_ROLE_KEY",
        "AWS_SECRET_ACCESS_KEY",
        "GITHUB_TOKEN",
    ];
    let mut halladas: Vec<String> = env
        .keys()
        .filter(|k| SENSIBLES.contains(&k.as_str()))
        .cloned()
        .collect();
    halladas.sort();
    halladas
}

/// Verifica si la salida contiene el marcador exacto del canario de pruebas.
pub fn test_canary_expected(stdout: &str) -> bool {
    stdout.contains("ORCHESTOR_CANARY_V1")
}

/// Identidad del entorno de ejecución actual.
pub fn runtime_identity() -> Value {
    json!({
        "engine": "fiber-rs",
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
    })
}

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

    pub fn cancelar_mision(&mut self, run_id: &str, owner: &str) -> bool {
        if let Some(run) = self.runs.get_mut(run_id) {
            if run.owner == owner && run.status == "RUNNING" {
                run.status = "CANCELLED".into();
                run.events.push(EventoCorrida {
                    tipo: "cancelled".into(),
                    status: "CANCELLED".into(),
                    message: Some("Cancelado por el operador".into()),
                    result: None,
                });
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utilidades_de_live_runner_funcionan_igual_que_node() {
        assert_eq!(
            claude_final_text("{\"type\":\"init\"}\n{\"result\":\"plan listo\"}"),
            "plan listo"
        );
        assert_eq!(diagnostic_text("abcdef", 3), "abc");
        assert!(test_canary_expected("salida ORCHESTOR_CANARY_V1 fin"));
        assert!(!test_canary_expected("otra salida"));

        let mut env = HashMap::new();
        env.insert("OPENAI_API_KEY".into(), "x".into());
        env.insert("HOME".into(), "/tmp".into());
        assert_eq!(credential_probe(&env), vec!["OPENAI_API_KEY"]);

        let sb = build_test_sandbox_profile(Path::new("/tmp/wt"), Path::new("/tmp/t"));
        assert!(sb.contains("(deny file-write*)"));
        assert!(sb.contains("(deny network*)"));

        let cl = build_claude_read_only_profile(Path::new("/tmp/wt"), Path::new("/tmp/t"));
        assert!(cl.contains("(deny file-write*)"));
        assert!(!cl.contains("(deny network*)"));

        assert_eq!(runtime_identity()["engine"], "fiber-rs");
    }
}
