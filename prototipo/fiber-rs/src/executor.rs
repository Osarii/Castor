//! Ejecutor de planes v2 sobre `StateStore` y `git_worktrees` (port de `src/executor.mjs`).
//! Expone `create_plan`, `inspect`, `approve`, `next` y `verify` con los mismos códigos de error.

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::contracts::{plan_hash, validate_plan, PlanV2};
use crate::dag::{next_ready, validate_dag, EstadoTareaDag};
use crate::git_worktrees::{
    assert_disposable_repository, assert_state_file, head_sha, pinned_repository_identity,
    provision_worktree, WorktreeProvisionado,
};
use crate::state_store::{ReciboStore, SnapshotEstado, StateStore};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultadoCrearPlan {
    pub plan_hash: String,
    pub base_sha: String,
    pub receipt: ReciboStore,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultadoNext {
    pub task_id: Option<String>,
    pub status: String,
    pub worktree: Option<WorktreeProvisionado>,
    pub receipt: Option<ReciboStore>,
    pub provider_invocations: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultadoVerify {
    pub status: String,
    pub reason: Option<String>,
    pub plan_hash: Option<String>,
    pub base_sha_matches: bool,
    pub recovered: Vec<String>,
    pub provider_invocations: u32,
}

pub fn create_plan(
    plan_file: &Path,
    state_file: &Path,
    repo: &Path,
    disposable_root: &Path,
    worktree_root: &Path,
) -> Result<ResultadoCrearPlan, String> {
    let raw = std::fs::read_to_string(plan_file)
        .map_err(|e| format!("ORCH_M05B1_PLAN_READ: {e}"))?;
    let plan: PlanV2 =
        serde_json::from_str(&raw).map_err(|e| format!("ORCH_M05B1_PLAN_JSON: {e}"))?;
    validate_plan(&plan)?;
    validate_dag(&plan)?;

    let base_sha = head_sha(repo)?;
    let boundary =
        assert_disposable_repository(repo, disposable_root, worktree_root, &base_sha, None)?;
    let trusted_state = assert_state_file(
        state_file,
        &boundary.root,
        &boundary.repository,
        &boundary.worktrees,
        true,
    )?;

    let plan_val = serde_json::to_value(&plan).map_err(|e| e.to_string())?;
    let ph = plan_hash(&plan_val);
    let mut store = StateStore::abrir(trusted_state)?;
    let receipt = store.create_con_frontera(
        plan,
        &base_sha,
        &boundary.repository.to_string_lossy(),
        &boundary.root.to_string_lossy(),
        &boundary.worktrees.to_string_lossy(),
    )?;

    Ok(ResultadoCrearPlan {
        plan_hash: ph,
        base_sha,
        receipt,
    })
}

fn abrir_estado_validado(state_file: &Path) -> Result<StateStore, String> {
    let store = StateStore::abrir(state_file.to_path_buf())?;
    let snap = store
        .snapshot()
        .ok_or_else(|| "ORCH_M05B1_STATE_MISSING".to_string())?;
    assert_state_file(
        state_file,
        Path::new(&snap.disposable_root),
        Path::new(&snap.repo),
        Path::new(&snap.worktree_root),
        false,
    )?;
    Ok(store)
}

pub fn inspect(state_file: &Path) -> Result<SnapshotEstado, String> {
    let store = abrir_estado_validado(state_file)?;
    store
        .snapshot()
        .cloned()
        .ok_or_else(|| "ORCH_M05B1_STATE_MISSING".to_string())
}

pub fn approve(
    state_file: &Path,
    expected_plan_hash: &str,
    base_sha: &str,
    token: &str,
) -> Result<ReciboStore, String> {
    let mut store = abrir_estado_validado(state_file)?;
    store.verify_integrity()?;
    let snap = store
        .snapshot()
        .ok_or_else(|| "ORCH_M05B1_STATE_MISSING".to_string())?;
    if head_sha(Path::new(&snap.repo))? != snap.base_sha {
        return Err("ORCH_M05B1_STALE_APPROVAL".into());
    }
    store.approve(expected_plan_hash, base_sha, token)
}

fn mapear_estado_dag(s: &str) -> EstadoTareaDag {
    match s {
        "APPLIED" => EstadoTareaDag::Completada,
        "PROVISIONING" | "AWAITING_INFERENCE_APPROVAL" | "APPROVED" | "INTEGRATING" => {
            EstadoTareaDag::EnCurso
        }
        "BLOCKED_RECOVERY" => EstadoTareaDag::Fallida,
        _ => EstadoTareaDag::Pendiente,
    }
}

pub fn next(state_file: &Path) -> Result<ResultadoNext, String> {
    let mut store = abrir_estado_validado(state_file)?;
    store.verify_integrity()?;
    store.recover()?;

    let snap = store
        .snapshot()
        .cloned()
        .ok_or_else(|| "ORCH_M05B1_STATE_MISSING".to_string())?;
    if !snap.approved {
        return Err("ORCH_M05B1_PLAN_APPROVAL_REQUIRED".into());
    }
    let pinned = pinned_repository_identity(&store);
    let repo_check = pinned
        .as_ref()
        .map(|p| Path::new(p.repo.as_str()))
        .unwrap_or_else(|| Path::new(snap.repo.as_str()));
    if head_sha(repo_check)? != snap.current_sha {
        return Err("ORCH_M05B1_STALE_BASE".into());
    }
    if snap.tasks.values().any(|t| t.status == "BLOCKED_RECOVERY") {
        return Err("ORCH_M05B1_RECOVERY_REQUIRED".into());
    }
    if let Some((tid, t)) = snap
        .tasks
        .iter()
        .find(|(_, t)| t.status == "AWAITING_INFERENCE_APPROVAL")
    {
        return Ok(ResultadoNext {
            task_id: Some(tid.clone()),
            status: t.status.clone(),
            worktree: None,
            receipt: None,
            provider_invocations: 0,
        });
    }

    let estados_dag: HashMap<String, EstadoTareaDag> = snap
        .tasks
        .iter()
        .map(|(k, v)| (k.clone(), mapear_estado_dag(&v.status)))
        .collect();
    let listas = next_ready(&snap.plan, &estados_dag);
    let Some(task_id) = listas.into_iter().next() else {
        return Ok(ResultadoNext {
            task_id: None,
            status: "NO_READY_TASK".into(),
            worktree: None,
            receipt: None,
            provider_invocations: 0,
        });
    };

    store.begin_provision(&task_id)?;
    match provision_worktree(
        Path::new(&snap.repo),
        Path::new(&snap.disposable_root),
        Path::new(&snap.worktree_root),
        &task_id,
        &snap.current_sha,
        pinned.as_ref(),
    ) {
        Ok(wt) => {
            let wt_val = serde_json::to_value(&wt).map_err(|e| e.to_string())?;
            let receipt = store.await_inference(&task_id, &wt.path, &wt.branch, wt_val)?;
            Ok(ResultadoNext {
                task_id: Some(task_id),
                status: "AWAITING_INFERENCE_APPROVAL".into(),
                worktree: Some(wt),
                receipt: Some(receipt),
                provider_invocations: 0,
            })
        }
        Err(e) => {
            let _ = store.recover();
            Err(e)
        }
    }
}

pub fn verify(state_file: &Path) -> ResultadoVerify {
    let mut store = match abrir_estado_validado(state_file) {
        Ok(s) => s,
        Err(e) => {
            return ResultadoVerify {
                status: "BLOCKED".into(),
                reason: Some(e),
                plan_hash: None,
                base_sha_matches: false,
                recovered: vec![],
                provider_invocations: 0,
            };
        }
    };
    if let Err(e) = store.verify_integrity() {
        return ResultadoVerify {
            status: "BLOCKED".into(),
            reason: Some(e),
            plan_hash: None,
            base_sha_matches: false,
            recovered: vec![],
            provider_invocations: 0,
        };
    }
    let recovered = store.recover().unwrap_or_default();
    let snap = store.snapshot().cloned();
    match snap {
        Some(s) => {
            let pinned = pinned_repository_identity(&store);
            let repo_check = pinned
                .as_ref()
                .map(|p| Path::new(p.repo.as_str()))
                .unwrap_or_else(|| Path::new(s.repo.as_str()));
            let matches = head_sha(repo_check)
                .map(|h| h == s.current_sha)
                .unwrap_or(false);
            ResultadoVerify {
                status: "OK".into(),
                reason: None,
                plan_hash: Some(s.plan_hash),
                base_sha_matches: matches,
                recovered,
                provider_invocations: 0,
            }
        }
        None => ResultadoVerify {
            status: "BLOCKED".into(),
            reason: Some("ORCH_M05B1_STATE_MISSING".into()),
            plan_hash: None,
            base_sha_matches: false,
            recovered: vec![],
            provider_invocations: 0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::{Budget, PlanTask, ProviderSpec, PLAN_SCHEMA};
    use crate::git_worktrees::DISPOSABLE_MARKER;
    use crate::safe_git::{git_seguro, inicializar_repo_desechable};
    use uuid::Uuid;

    #[test]
    fn ciclo_completo_create_plan_approve_next_inspect_y_verify() {
        let tmp = crate::git_worktrees::canonica(std::env::temp_dir()).unwrap();
        let root = tmp.join(format!("fiber-rs-ex-{}", Uuid::new_v4()));
        let repo = root.join("repo");
        let wts = root.join("worktrees");
        let state_file = root.join("estado.json");
        let plan_file = root.join("plan.json");

        inicializar_repo_desechable(&repo).unwrap();
        std::fs::write(repo.join(".orchestor-disposable"), DISPOSABLE_MARKER).unwrap();
        git_seguro(&repo, &["add", ".orchestor-disposable"]).unwrap();
        git_seguro(&repo, &["commit", "-m", "Marca desechable"]).unwrap();

        let plan = PlanV2 {
            schema: PLAN_SCHEMA.into(),
            objective: "Ejecutar flujo completo del executor".into(),
            disposable_only: true,
            tasks: vec![PlanTask {
                id: "tarea-a".into(),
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
        std::fs::write(&plan_file, serde_json::to_string(&plan).unwrap()).unwrap();

        let creado = create_plan(&plan_file, &state_file, &repo, &root, &wts).unwrap();
        // Antes de aprobar, next debe fallar con PLAN_APPROVAL_REQUIRED
        assert!(next(&state_file)
            .unwrap_err()
            .contains("PLAN_APPROVAL_REQUIRED"));

        approve(
            &state_file,
            &creado.plan_hash,
            &creado.base_sha,
            "I_APPROVE_ORCHESTOR_PLAN",
        )
        .unwrap();

        let n1 = next(&state_file).unwrap();
        assert_eq!(n1.task_id.as_deref(), Some("tarea-a"));
        assert_eq!(n1.status, "AWAITING_INFERENCE_APPROVAL");
        assert!(n1.worktree.is_some());

        let insp = inspect(&state_file).unwrap();
        assert!(insp.approved);

        let ver = verify(&state_file);
        assert_eq!(ver.status, "OK");
        assert!(ver.base_sha_matches);

        let _ = std::fs::remove_dir_all(&root);
    }
}
