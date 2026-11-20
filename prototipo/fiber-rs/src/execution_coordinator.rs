//! Coordinador de ejecución M0 con persistencia JSON atómica y fail-closed
//! (port de `src/execution-coordinator.mjs`).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::contracts::{plan_hash, validate_plan, PlanV2};
use crate::safe_git::head_sha;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventoCoordinador {
    pub seq: usize,
    pub kind: String,
    pub status: String,
    pub payload: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EstadoCoordinador {
    pub schema: String,
    pub status: String,
    pub plan_sha: String,
    pub base_sha: String,
    pub task_id: String,
    pub approved: bool,
    pub events: Vec<EventoCoordinador>,
}

pub struct ExecutionCoordinator {
    archivo: PathBuf,
    repo: PathBuf,
    estado: Option<EstadoCoordinador>,
}

impl ExecutionCoordinator {
    pub fn abrir(archivo: PathBuf, repo: PathBuf) -> Result<Self, String> {
        let mut coord = Self {
            archivo: archivo.clone(),
            repo,
            estado: None,
        };
        if archivo.exists() {
            let txt = std::fs::read_to_string(&archivo).map_err(|e| format!("ORCH_M0_READ: {e}"))?;
            let st: EstadoCoordinador =
                serde_json::from_str(&txt).map_err(|e| format!("ORCH_M0_PARSE: {e}"))?;
            coord.estado = Some(st);
            if matches!(
                coord.estado.as_ref().map(|s| s.status.as_str()),
                Some("RUNNING" | "AUDITING")
            ) {
                coord.registrar_evento(
                    "RECOVERY_REQUIRED",
                    "BLOCKED_RECOVERY",
                    json!({ "reason": "ambiguous_restart" }),
                )?;
            }
        }
        Ok(coord)
    }

    pub fn estado(&self) -> Option<&EstadoCoordinador> {
        self.estado.as_ref()
    }

    fn guardar(&self) -> Result<(), String> {
        if let Some(ref st) = self.estado {
            if let Some(padre) = self.archivo.parent() {
                std::fs::create_dir_all(padre).map_err(|e| format!("ORCH_M0_MKDIR: {e}"))?;
            }
            let next = self.archivo.with_extension("json.next");
            let data = serde_json::to_string_pretty(st).map_err(|e| e.to_string())?;
            std::fs::write(&next, data).map_err(|e| format!("ORCH_M0_WRITE: {e}"))?;
            std::fs::rename(&next, &self.archivo).map_err(|e| format!("ORCH_M0_RENAME: {e}"))?;
        }
        Ok(())
    }

    fn registrar_evento(&mut self, kind: &str, status: &str, payload: Value) -> Result<(), String> {
        let st = self
            .estado
            .as_mut()
            .ok_or_else(|| "ORCH_M0_NO_STATE".to_string())?;
        st.status = status.to_string();
        let seq = st.events.last().map(|e| e.seq + 1).unwrap_or(1);
        st.events.push(EventoCoordinador {
            seq,
            kind: kind.to_string(),
            status: status.to_string(),
            payload,
        });
        if st.events.len() > 128 {
            let sobra = st.events.len() - 128;
            st.events.drain(0..sobra);
        }
        self.guardar()
    }

    pub fn prepare(&mut self, plan: &PlanV2, task_id: &str) -> Result<&EstadoCoordinador, String> {
        if self.archivo.exists() {
            return Err("ORCH_M0_ALREADY_PREPARED".into());
        }
        validate_plan(plan)?;
        if !plan.tasks.iter().any(|t| t.id == task_id) {
            return Err("ORCH_M0_TASK_UNKNOWN".into());
        }
        let base_sha = head_sha(&self.repo)?;
        let plan_val = serde_json::to_value(plan).map_err(|e| e.to_string())?;
        let psha = plan_hash(&plan_val);
        self.estado = Some(EstadoCoordinador {
            schema: "orchestor.execution/v1".into(),
            status: "PLAN_VALID".into(),
            plan_sha: psha.clone(),
            base_sha: base_sha.clone(),
            task_id: task_id.into(),
            approved: false,
            events: vec![],
        });
        self.registrar_evento(
            "PLAN_VALID",
            "AWAITING_APPROVAL",
            json!({ "plan_sha": psha, "base_sha": base_sha, "task_id": task_id }),
        )?;
        Ok(self.estado.as_ref().unwrap())
    }

    pub fn approve(&mut self, token: &str, plan_sha: &str, base_sha: &str) -> Result<&EstadoCoordinador, String> {
        let actual_head = head_sha(&self.repo)?;
        let valido = match self.estado.as_ref() {
            Some(s) => {
                s.status == "AWAITING_APPROVAL"
                    && actual_head == s.base_sha
                    && token == "I_AUTHORIZE_ORCHESTOR_EXECUTION"
                    && plan_sha == s.plan_sha
                    && base_sha == s.base_sha
            }
            None => false,
        };
        if !valido {
            return Err("ORCH_M0_AUTHORIZATION_REQUIRED".into());
        }
        self.estado.as_mut().unwrap().approved = true;
        self.registrar_evento("APPROVED", "APPROVED", json!({}))?;
        Ok(self.estado.as_ref().unwrap())
    }

    pub fn mark_running(&mut self) -> Result<&EstadoCoordinador, String> {
        if self.estado.as_ref().map(|s| s.status.as_str()) != Some("APPROVED") {
            return Err("ORCH_M0_NOT_READY".into());
        }
        self.registrar_evento("RUNNING", "RUNNING", json!({}))?;
        Ok(self.estado.as_ref().unwrap())
    }

    pub fn cancel(&mut self) -> Result<&EstadoCoordinador, String> {
        if !matches!(
            self.estado.as_ref().map(|s| s.status.as_str()),
            Some("RUNNING" | "AUDITING")
        ) {
            return Err("ORCH_M0_NOT_RUNNING".into());
        }
        self.registrar_evento("CANCELLED", "CANCELLED", json!({}))?;
        Ok(self.estado.as_ref().unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::{Budget, PlanTask, ProviderSpec, PLAN_SCHEMA};
    use crate::safe_git::inicializar_repo_desechable;
    use uuid::Uuid;

    #[test]
    fn prepare_approve_y_recuperacion_en_reinicio_ambiguo() {
        let base = std::env::temp_dir().join(format!("fiber-rs-ec-{}", Uuid::new_v4()));
        let repo = base.join("repo");
        let sha = inicializar_repo_desechable(&repo).unwrap();
        let archivo = base.join("coord.json");

        let plan = PlanV2 {
            schema: PLAN_SCHEMA.into(),
            objective: "Probar coordinador M0".into(),
            disposable_only: true,
            tasks: vec![PlanTask {
                id: "t1".into(),
                owner: "codex".into(),
                write_scope: vec!["src/a.js".into()],
                depends_on: vec![],
                acceptance_criteria: vec!["ok".into()],
                provider: ProviderSpec {
                    name: "codex".into(),
                    model: "default".into(),
                    budget: Budget {
                        timeout_ms: 1000,
                        context_bytes: 1024,
                        output_bytes: 1024,
                    },
                },
                verification_commands: vec![vec!["true".into()]],
            }],
        };

        let mut c = ExecutionCoordinator::abrir(archivo.clone(), repo.clone()).unwrap();
        let st = c.prepare(&plan, "t1").unwrap();
        assert_eq!(st.status, "AWAITING_APPROVAL");
        let psha = st.plan_sha.clone();

        c.approve("I_AUTHORIZE_ORCHESTOR_EXECUTION", &psha, &sha).unwrap();
        c.mark_running().unwrap();

        // Simular reinicio mientras estaba en RUNNING -> debe pasar a BLOCKED_RECOVERY
        let c2 = ExecutionCoordinator::abrir(archivo.clone(), repo.clone()).unwrap();
        assert_eq!(c2.estado().unwrap().status, "BLOCKED_RECOVERY");

        let _ = std::fs::remove_dir_all(&base);
    }
}
