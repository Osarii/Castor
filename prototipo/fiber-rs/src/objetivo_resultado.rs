//! Evidencia final y resultados persistidos de misiones de objetivos.
//!
//! Solo el ejecutor o el trabajador escriben estos registros en `objetivos-resultados/`
//! una vez confirmada la terminación del proceso y su limpieza.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::evidence::EvidenciaCorrida;
use crate::mission::ManifiestoMision;

fn ruta_resultado(dir: &Path, id: &str) -> Result<PathBuf, String> {
    Uuid::parse_str(id).map_err(|e| format!("ID de misión inválido ('{id}'): {e}"))?;
    Ok(dir.join("objetivos-resultados").join(format!("{id}.json")))
}

fn terminacion_confirmada(estado: &str) -> bool {
    matches!(estado, "CLEAN" | "CONFIRMED")
}

/// Guarda atómicamente la evidencia final en la carpeta `objetivos-resultados/`.
pub fn guardar_resultado(dir: &Path, ev: &EvidenciaCorrida) -> Result<(), String> {
    let ruta = ruta_resultado(dir, &ev.run_id)?;
    let carpeta = ruta
        .parent()
        .ok_or_else(|| "Ruta de resultado sin directorio padre".to_string())?;
    fs::create_dir_all(carpeta).map_err(|e| format!("RESULT_MKDIR: {e}"))?;

    let tmp_ruta = carpeta.join(format!(".tmp.{}.{}", ev.run_id, Uuid::new_v4()));
    let json_bytes = serde_json::to_vec_pretty(ev)
        .map_err(|e| format!("RESULT_SERIALIZE: {e}"))?;

    let mut tmp_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp_ruta)
        .map_err(|e| format!("RESULT_TMP_CREATE: {e}"))?;

    tmp_file
        .write_all(&json_bytes)
        .map_err(|e| format!("RESULT_WRITE: {e}"))?;

    tmp_file
        .sync_all()
        .map_err(|e| format!("RESULT_FSYNC: {e}"))?;

    fs::rename(&tmp_ruta, &ruta).map_err(|e| {
        let _ = fs::remove_file(&tmp_ruta);
        format!("RESULT_RENAME: {e}")
    })?;

    #[cfg(unix)]
    if let Ok(dir_f) = File::open(carpeta) {
        let _ = dir_f.sync_all();
    }

    Ok(())
}

/// Lee y valida exhaustivamente la evidencia final de una misión recuperada o terminada.
///
/// Exige:
/// 1. Coincidencia exacta de ID y manifiesto (proyecto y objetivo).
/// 2. Estado terminal válido (VERIFIED, FAILED, BLOCKED, CANCELLED, INTERRUPTED).
/// 3. Terminación confirmada de todos los recibos y procesos.
/// 4. Si el estado es VERIFIED: auditoría PASS y alcance limpio dentro de `authorized_files`.
pub fn leer_resultado(
    dir: &Path,
    id: &str,
    manifiesto: &ManifiestoMision,
) -> Result<Option<EvidenciaCorrida>, String> {
    let ruta = ruta_resultado(dir, id)?;
    let file = match File::open(&ruta) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("RESULT_READ: {e}")),
    };

    let ev: EvidenciaCorrida = serde_json::from_reader(file)
        .map_err(|e| format!("RESULT_PARSE: error al parsear evidencia de resultado: {e}"))?;

    // Validar identidad y correspondencia de manifiesto
    if ev.run_id != id {
        return Err("RESULT_ID_MISMATCH: el ID de la evidencia no coincide".into());
    }
    if ev.project_id != manifiesto.project.id {
        return Err("RESULT_PROJECT_MISMATCH: el proyecto no coincide con el manifiesto".into());
    }
    if ev.objective != manifiesto.objective {
        return Err("RESULT_OBJECTIVE_MISMATCH: el objetivo no coincide con el manifiesto".into());
    }

    if !matches!(
        ev.status.as_str(),
        "VERIFIED" | "FAILED" | "BLOCKED" | "CANCELLED" | "INTERRUPTED"
    ) {
        return Err(format!("RESULT_STATUS_INVALID: estado terminal inesperado '{}'", ev.status));
    }

    // Terminación confirmada en todos los recibos existentes
    if ev.receipts.is_empty() {
        return Err("RESULT_NO_RECEIPTS: la misión no contiene recibos de invocación".into());
    }
    for r in &ev.receipts {
        if !terminacion_confirmada(&r.termination) {
            return Err(format!(
                "RESULT_UNCONFIRMED_TERMINATION: terminación no confirmada ('{}') en agente '{}'",
                r.termination, r.agent
            ));
        }
    }

    // Criterio de verificación estricto
    if ev.status == "VERIFIED" {
        if ev.audit_verdict.as_deref() != Some("PASS") {
            return Err("RESULT_AUDIT_NOT_PASS: estado VERIFIED sin veredicto de auditoría PASS".into());
        }
        // Alcance de archivos modificados debe ser un subconjunto de los autorizados
        for cambio in &ev.changed_files {
            if !crate::scope_audit::ruta_autorizada(cambio, &manifiesto.authorized_files) {
                return Err(format!(
                    "RESULT_SCOPE_VIOLATION: archivo modificado '{cambio}' fuera de los autorizados"
                ));
            }
        }
    }

    Ok(Some(ev))
}
