//! Almacén de estado transaccional con archivos JSON atómicos y recibos verificables
//! (port ligero de `src/state-store.mjs` sin dependencia de SQLite).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::contracts::{plan_hash, receipt_hash, validate_plan, PlanV2, STATE_SCHEMA};
use crate::safe_git::es_sha_git;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EstadoTareaStore {
    pub status: String,
    pub worktree_path: Option<String>,
    pub branch: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReciboStore {
    pub seq: usize,
    pub kind: String,
    pub payload: Value,
    pub hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SnapshotEstado {
    pub schema: String,
    pub plan: PlanV2,
    pub plan_hash: String,
    pub base_sha: String,
    pub current_sha: String,
    pub repo: String,
    #[serde(default)]
    pub disposable_root: String,
    #[serde(default)]
    pub worktree_root: String,
    pub approved: bool,
    pub revision: u64,
    pub tasks: BTreeMap<String, EstadoTareaStore>,
    pub receipts: Vec<ReciboStore>,
}

pub struct StateStore {
    archivo: PathBuf,
    estado: Option<SnapshotEstado>,
}

fn escribir_json_atomico<T: Serialize>(archivo: &Path, valor: &T) -> Result<(), String> {
    if let Some(padre) = archivo.parent() {
        std::fs::create_dir_all(padre)
            .map_err(|e| format!("ORCH_M05B1_MKDIR: {e}"))?;
    }
    let tmp = archivo.with_extension("json.next");
    let data = serde_json::to_string_pretty(valor)
        .map_err(|e| format!("ORCH_M05B1_SERIALIZE: {e}"))?;
    std::fs::write(&tmp, data).map_err(|e| format!("ORCH_M05B1_WRITE: {e}"))?;
    std::fs::rename(&tmp, archivo).map_err(|e| format!("ORCH_M05B1_RENAME: {e}"))?;
    Ok(())
}

impl StateStore {
    pub fn abrir(archivo: PathBuf) -> Result<Self, String> {
        let estado = if archivo.exists() {
            let txt = std::fs::read_to_string(&archivo)
                .map_err(|e| format!("ORCH_M05B1_READ: {e}"))?;
            let snap: SnapshotEstado =
                serde_json::from_str(&txt).map_err(|e| format!("ORCH_M05B1_PARSE: {e}"))?;
            Some(snap)
        } else {
            None
        };
        Ok(Self { archivo, estado })
    }

    pub fn snapshot(&self) -> Option<&SnapshotEstado> {
        self.estado.as_ref()
    }

    fn agregar_recibo(snap: &mut SnapshotEstado, kind: &str, payload: Value) -> ReciboStore {
        let seq = snap.receipts.len() + 1;
        let record = json!({ "seq": seq, "kind": kind, "payload": payload });
        let hash = receipt_hash(&record);
        let rec = ReciboStore {
            seq,
            kind: kind.to_string(),
            payload,
            hash,
        };
        snap.receipts.push(rec.clone());
        rec
    }

    pub fn create(&mut self, plan: PlanV2, base_sha: &str, repo: &str) -> Result<ReciboStore, String> {
        self.create_con_frontera(plan, base_sha, repo, "", "")
    }

    pub fn create_con_frontera(
        &mut self,
        plan: PlanV2,
        base_sha: &str,
        repo: &str,
        disposable_root: &str,
        worktree_root: &str,
    ) -> Result<ReciboStore, String> {
        if self.estado.is_some() {
            return Err("ORCH_M05B1_ALREADY_EXISTS".into());
        }
        validate_plan(&plan)?;
        if !es_sha_git(base_sha) {
            return Err("ORCH_M05B1_INVALID_SHA".into());
        }
        let plan_val = serde_json::to_value(&plan).map_err(|e| e.to_string())?;
        let ph = plan_hash(&plan_val);
        let mut tasks = BTreeMap::new();
        for t in &plan.tasks {
            tasks.insert(
                t.id.clone(),
                EstadoTareaStore {
                    status: "PENDING".into(),
                    worktree_path: None,
                    branch: None,
                },
            );
        }
        let mut snap = SnapshotEstado {
            schema: STATE_SCHEMA.into(),
            plan,
            plan_hash: ph.clone(),
            base_sha: base_sha.into(),
            current_sha: base_sha.into(),
            repo: repo.into(),
            disposable_root: disposable_root.into(),
            worktree_root: worktree_root.into(),
            approved: false,
            revision: 0,
            tasks,
            receipts: vec![],
        };
        let rec = Self::agregar_recibo(
            &mut snap,
            "PROPOSAL_RECEIVED",
            json!({ "plan_hash": ph, "base_sha": base_sha }),
        );
        escribir_json_atomico(&self.archivo, &snap)?;
        self.estado = Some(snap);
        Ok(rec)
    }

    pub fn verify_integrity(&self) -> Result<(), String> {
        let s = self
            .estado
            .as_ref()
            .ok_or_else(|| "ORCH_M05B1_RECEIPT_CORRUPT".to_string())?;
        if s.schema != STATE_SCHEMA || !es_sha_git(&s.current_sha) || s.receipts.is_empty() {
            return Err("ORCH_M05B1_RECEIPT_CORRUPT".into());
        }
        let plan_val = serde_json::to_value(&s.plan).map_err(|_| "ORCH_M05B1_RECEIPT_CORRUPT")?;
        if plan_hash(&plan_val) != s.plan_hash {
            return Err("ORCH_M05B1_RECEIPT_CORRUPT".into());
        }
        for (idx, r) in s.receipts.iter().enumerate() {
            let esperado = receipt_hash(&json!({
                "seq": idx + 1,
                "kind": r.kind,
                "payload": r.payload,
            }));
            if r.seq != idx + 1 || r.hash != esperado {
                return Err("ORCH_M05B1_RECEIPT_CORRUPT".into());
            }
        }
        Ok(())
    }

    pub fn approve(&mut self, expected_plan_hash: &str, base_sha: &str, token: &str) -> Result<ReciboStore, String> {
        self.verify_integrity()?;
        let s = self.estado.as_mut().unwrap();
        if s.plan_hash != expected_plan_hash
            || s.base_sha != base_sha
            || s.approved
            || token != "I_APPROVE_ORCHESTOR_PLAN"
        {
            return Err("ORCH_M05B1_INVALID_APPROVAL".into());
        }
        s.approved = true;
        s.revision += 1;
        let rec = Self::agregar_recibo(
            s,
            "PLAN_APPROVED",
            json!({ "plan_hash": expected_plan_hash, "base_sha": base_sha }),
        );
        escribir_json_atomico(&self.archivo, s)?;
        Ok(rec)
    }

    pub fn begin_provision(&mut self, task_id: &str) -> Result<ReciboStore, String> {
        self.verify_integrity()?;
        let s = self.estado.as_mut().unwrap();
        if !s.approved {
            return Err("ORCH_M05B1_NOT_APPROVED".into());
        }
        let t = s
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| "ORCH_M05B1_TASK_UNKNOWN".to_string())?;
        if t.status != "PENDING" {
            return Err("ORCH_M05B1_TASK_NOT_PENDING".into());
        }
        t.status = "PROVISIONING".into();
        s.revision += 1;
        let rec = Self::agregar_recibo(s, "EXECUTION_STARTED", json!({ "task_id": task_id }));
        escribir_json_atomico(&self.archivo, s)?;
        Ok(rec)
    }

    pub fn await_inference(
        &mut self,
        task_id: &str,
        worktree_path: &str,
        branch: &str,
        worktree_payload: Value,
    ) -> Result<ReciboStore, String> {
        self.verify_integrity()?;
        let s = self.estado.as_mut().unwrap();
        let t = s
            .tasks
            .get_mut(task_id)
            .ok_or_else(|| "ORCH_M05B1_TASK_NOT_PROVISIONING".to_string())?;
        if t.status != "PROVISIONING" {
            return Err("ORCH_M05B1_TASK_NOT_PROVISIONING".into());
        }
        t.status = "AWAITING_INFERENCE_APPROVAL".into();
        t.worktree_path = Some(worktree_path.into());
        t.branch = Some(branch.into());
        s.revision += 1;
        let rec = Self::agregar_recibo(
            s,
            "EXECUTION_AWAITING_INFERENCE_APPROVAL",
            json!({ "task_id": task_id, "worktree": worktree_payload }),
        );
        escribir_json_atomico(&self.archivo, s)?;
        Ok(rec)
    }

    pub fn recover(&mut self) -> Result<Vec<String>, String> {
        self.verify_integrity()?;
        let s = self.estado.as_mut().unwrap();
        let mut bloqueadas = Vec::new();
        for (id, t) in &mut s.tasks {
            if t.status == "PROVISIONING" || t.status == "INTEGRATING" {
                t.status = "BLOCKED_RECOVERY".into();
                bloqueadas.push(id.clone());
            }
        }
        if !bloqueadas.is_empty() {
            s.revision += 1;
            Self::agregar_recibo(s, "RECOVERY_REQUIRED", json!({ "task_ids": bloqueadas }));
            escribir_json_atomico(&self.archivo, s)?;
        }
        Ok(bloqueadas)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::{Budget, PlanTask, ProviderSpec, PLAN_SCHEMA};
    use uuid::Uuid;

    fn plan_demo() -> PlanV2 {
        PlanV2 {
            schema: PLAN_SCHEMA.into(),
            objective: "Probar almacén de estado atómico".into(),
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
        }
    }

    #[test]
    fn ciclo_de_vida_recibos_integridad_y_recuperacion() {
        let archivo = std::env::temp_dir().join(format!("fiber-rs-st-{}.json", Uuid::new_v4()));
        let sha = "a".repeat(40);
        let mut st = StateStore::abrir(archivo.clone()).unwrap();
        let r0 = st.create(plan_demo(), &sha, "/tmp/repo").unwrap();
        let ph = st.snapshot().unwrap().plan_hash.clone();
        assert_eq!(r0.kind, "PROPOSAL_RECEIVED");

        assert!(st.approve(&ph, &sha, "TOKEN_MALO").is_err());
        st.approve(&ph, &sha, "I_APPROVE_ORCHESTOR_PLAN").unwrap();
        st.begin_provision("t1").unwrap();

        // Reabrir desde disco y recuperar tarea en PROVISIONING -> BLOCKED_RECOVERY
        let mut st2 = StateStore::abrir(archivo.clone()).unwrap();
        let rec = st2.recover().unwrap();
        assert_eq!(rec, vec!["t1"]);
        assert_eq!(st2.snapshot().unwrap().tasks["t1"].status, "BLOCKED_RECOVERY");
        assert!(st2.verify_integrity().is_ok());

        let _ = std::fs::remove_file(&archivo);
    }
}
