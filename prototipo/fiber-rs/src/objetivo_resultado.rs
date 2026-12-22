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

pub(crate) fn ruta_resultado(dir: &Path, id: &str) -> Result<PathBuf, String> {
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
    let mut seguro = serde_json::to_value(ev).map_err(|e| format!("RESULT_SERIALIZE: {e}"))?;
    crate::secretos::redactar_json(&mut seguro);
    let json_bytes = serde_json::to_vec_pretty(&seguro)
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

    #[cfg(test)]
    crate::banco_caidas::abortar_en("persistiendo");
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
/// 4. Si el estado es VERIFIED: auditoría PASS y alcance autorizado, incluida la instalación registrada.
pub fn leer_resultado(
    dir: &Path,
    id: &str,
    manifiesto: &ManifiestoMision,
) -> Result<Option<EvidenciaCorrida>, String> {
    let Some(ev) = leer_evidencia(dir, id)? else { return Ok(None) };

    // Validar correspondencia de manifiesto
    if ev.project_id != manifiesto.project.id {
        return Err("RESULT_PROJECT_MISMATCH: el proyecto no coincide con el manifiesto".into());
    }
    if ev.objective != manifiesto.objective {
        return Err("RESULT_OBJECTIVE_MISMATCH: el objetivo no coincide con el manifiesto".into());
    }
    validar_resultado(ev, manifiesto)
}

/// La evidencia de uso sigue siendo válida si no se pudo confirmar la terminación.
pub(crate) fn leer_evidencia(dir: &Path, id: &str) -> Result<Option<EvidenciaCorrida>, String> {
    let ruta = ruta_resultado(dir, id)?;
    let file = match File::open(&ruta) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("RESULT_READ: {e}")),
    };

    let ev: EvidenciaCorrida = serde_json::from_reader(std::io::BufReader::new(file))
        .map_err(|e| format!("RESULT_PARSE: error al parsear evidencia de resultado: {e}"))?;

    if ev.run_id != id {
        return Err("RESULT_ID_MISMATCH: el ID de la evidencia no coincide".into());
    }
    Ok(Some(ev))
}

fn validar_resultado(ev: EvidenciaCorrida, manifiesto: &ManifiestoMision) -> Result<Option<EvidenciaCorrida>, String> {
    if !matches!(
        ev.status.as_str(),
        "VERIFIED" | "FAILED" | "BLOCKED" | "AUDIT_INCOMPLETE" | "CANCELLED" | "INTERRUPTED"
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
        let alcance = ev.alcance_con_instalacion(&manifiesto.authorized_files);
        for cambio in &ev.changed_files {
            if !crate::scope_audit::ruta_autorizada(cambio, &alcance) {
                return Err(format!(
                    "RESULT_SCOPE_VIOLATION: archivo modificado '{cambio}' fuera de los autorizados"
                ));
            }
        }
    }

    Ok(Some(ev))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evidence::{EvidenciaCorrida, ReciboInvocacion};

    #[test]
    fn resultado_persistido_conserva_reason_y_error() {
        let dir = std::env::temp_dir().join(format!("resultado-{}", Uuid::new_v4()));
        let id = Uuid::new_v4().to_string();
        let ev = EvidenciaCorrida {
            file_diffs: vec![], before_capture_id: None, after_capture_id: None,
            run_id: id.clone(), project_id: "p".into(), mode: "mission".into(),
            status: "FAILED".into(), objective: "o".into(), changed_files: vec![],
            provider_invocations: 1,
            receipts: vec![ReciboInvocacion { agent: "codex".into(), role: "implementer".into(), executable: "codex".into(), exit_code: 0, termination: "CONFIRMED".into(), start_ms: None, end_ms: None, uso: None, modelo: None, costo_api: None, rtk_tokens_ahorrados: None, contexto_codex: None, fecha_ms: None }],
            audit_verdict: None, reason: Some("IMPLEMENTER_NO_CHANGES".into()),
            error: Some("El implementador codex (a1) terminó sin modificar archivos".into()),
            extra: serde_json::json!({}),
        };
        guardar_resultado(&dir, &ev).unwrap();
        let ruta = ruta_resultado(&dir, &id).unwrap();
        let leido: EvidenciaCorrida = serde_json::from_slice(&fs::read(ruta).unwrap()).unwrap();
        assert_eq!(leido.reason.as_deref(), Some("IMPLEMENTER_NO_CHANGES"));
        assert_eq!(leido.error.as_deref(), ev.error.as_deref());
        let _ = fs::remove_dir_all(dir);
    }
}
