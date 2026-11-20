//! Only the executor writes these records, after returning from mission cleanup.
use crate::live_runner::RunEvidence;
use serde_json::Value;
use std::{fs, path::Path};

fn ruta(dir: &Path, id: &str) -> Result<std::path::PathBuf, String> {
    uuid::Uuid::parse_str(id).map_err(|e| e.to_string())?;
    Ok(dir.join(format!("{id}.json")))
}

pub(crate) fn guardar(dir: &Path, evidence: &RunEvidence) -> Result<(), String> {
    let path = ruta(dir, &evidence.id)?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut temp = tempfile::NamedTempFile::new_in(dir).map_err(|e| e.to_string())?;
    serde_json::to_writer(temp.as_file_mut(), evidence).map_err(|e| e.to_string())?;
    temp.as_file().sync_all().map_err(|e| e.to_string())?;
    temp.persist_noclobber(path).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    fs::File::open(dir)
        .and_then(|file| file.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn terminacion_confirmada(estado: &str) -> bool {
    matches!(estado, "CLEAN" | "CONFIRMED")
}

pub(crate) fn leer(
    dir: &Path,
    id: &str,
    manifiesto: &Value,
) -> Result<Option<RunEvidence>, String> {
    let path = ruta(dir, id)?;
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let run: RunEvidence = serde_json::from_reader(file).map_err(|e| e.to_string())?;
    if run.id != id
        || run.manifest.as_ref() != Some(manifiesto)
        || run.mode != "mission"
        || run.finished_at.is_none()
        || !matches!(
            run.status.as_str(),
            "VERIFIED" | "FAILED" | "BLOCKED" | "CANCELLED" | "INTERRUPTED"
        )
        || (run.status == "VERIFIED"
            && (!run
                .tests
                .last()
                .is_some_and(|t| t.ok && t.exit_code == Some(0))
                || !run.audits.last().is_some_and(|a| a.verdict == "PASS")
                || !run.candidates.last().is_some_and(|c| c.scope_ok)))
        || run.receipts.is_empty()
        || run
            .receipts
            .iter()
            .any(|r| !terminacion_confirmada(&r.termination))
        || run
            .tests
            .iter()
            .any(|t| !terminacion_confirmada(&t.termination))
    {
        return Err(
            "El resultado no confirma la identidad, el manifiesto o la terminación de la misión"
                .into(),
        );
    }
    Ok(Some(run))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recuperacion_exige_identidad_manifiesto_y_terminacion() {
        let dir = tempfile::tempdir().unwrap();
        let id = uuid::Uuid::new_v4().to_string();
        let manifiesto = serde_json::json!({"objective":"Comprobar recuperación"});
        let mut run: RunEvidence = serde_json::from_value(serde_json::json!({
            "id": id, "mode": "mission", "supervisor_backend": "claude", "implementers": ["codex"],
            "project_id": "p", "project_name": "p", "repo_path": "/tmp/p", "base_sha": "base",
            "manifest": manifiesto, "max_repairs": 0, "max_invocations": 3, "invocation_timeout_ms": 5000,
            "test_contract": crate::contracts::default_test_contract(),
            "objective": "Comprobar recuperación", "status": "FAILED",
            "created_at": "2026-11-20T00:00:00Z", "started_at": "2026-11-20T00:00:00Z",
            "finished_at": "2026-11-20T00:00:01Z", "runtime": {}, "summary": {},
            "receipts": [{
                "id": "r1", "provider": "codex", "role": "implementer", "attempt": 1,
                "executable": "codex", "args": [], "cwd": "/tmp/p",
                "started_at": "2026-11-20T00:00:00Z", "finished_at": "2026-11-20T00:00:01Z",
                "duration_ms": 1000, "timed_out": false, "cancelled": false, "termination": "CLEAN",
                "ok": false, "stdout_sha256": "", "stderr_sha256": ""
            }],
            "scope_reports": [], "candidates": [], "tests": [], "audits": [], "repairs": [], "events": []
        })).unwrap();
        assert!(leer(dir.path(), &id, &manifiesto).unwrap().is_none());
        guardar(dir.path(), &run).unwrap();
        assert!(leer(dir.path(), &id, &manifiesto).unwrap().is_some());
        assert!(leer(dir.path(), &id, &Value::Null).is_err());
        assert!(leer(dir.path(), "../wrong", &manifiesto).is_err());
        assert!(guardar(dir.path(), &run).is_err());

        run.id = uuid::Uuid::new_v4().to_string();
        run.receipts[0].termination = "UNCONFIRMED".into();
        guardar(dir.path(), &run).unwrap();
        assert!(leer(dir.path(), &run.id, &manifiesto).is_err());
    }
}
