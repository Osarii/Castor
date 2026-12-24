//! Archivos que una herramienta escribe sola al compilar: no son trabajo del agente.
//!
//! La lista es cerrada a propósito. Tauri regenera `src-tauri/gen/schemas/` en cada compilación.
//! `dist/` y `build/` no están: ahí también puede haber código escrito a mano y nada permite distinguirlo.
use std::path::Path;

use crate::evidence::EvidenciaCorrida;
use crate::scope_audit::{ruta_autorizada, ruta_sin_enlaces};

const CARPETAS: [&[&str]; 1] = [&["src-tauri", "gen", "schemas"]];

/// Compara componentes exactos, con mayúsculas; exige al menos un archivo dentro de la carpeta.
fn es_ruta_generada(ruta: &str) -> bool {
    if ruta.contains('\\') || crate::contracts::es_ruta_protegida(ruta) || crate::contratos::es_reservado(ruta) { return false; }
    let partes: Vec<_> = ruta.split('/').collect();
    if partes.iter().any(|p| matches!(*p, "" | "." | "..")) { return false; }
    CARPETAS.iter().any(|carpeta| partes[..partes.len() - 1].windows(carpeta.len()).any(|v| v == *carpeta))
}

/// Una ruta que el alcance de la fase autoriza es trabajo de la fase, aunque la escriba una herramienta.
pub(crate) fn sin_autorizar(ruta: &str, alcance: &[String]) -> bool {
    es_ruta_generada(ruta) && !ruta_autorizada(ruta, alcance)
}

/// Además exige que en disco sea un archivo normal (o borrado) sin enlaces en el camino.
pub(crate) fn omitible(repo: &Path, ruta: &str, alcance: &[String]) -> bool {
    sin_autorizar(ruta, alcance) && ruta_sin_enlaces(repo, ruta).is_ok_and(|archivo| {
        match std::fs::symlink_metadata(archivo) {
            Ok(meta) => meta.is_file(),
            Err(e) => e.kind() == std::io::ErrorKind::NotFound,
        }
    })
}

/// Lo modificado en `repo` sin lo que generó una herramienta fuera del alcance.
pub(crate) fn modificados(repo: &Path, alcance: &[String]) -> Result<Vec<String>, String> {
    let rutas = crate::safe_git::archivos_modificados(repo)?;
    if !rutas.iter().any(|r| omitible(repo, r, alcance)) { return Ok(rutas); }
    // Un archivo movido a la carpeta omitida no debe esconder que desapareció del sitio original.
    let mut rutas = crate::safe_git::archivos_modificados_sin_renombrados(repo)?;
    rutas.retain(|r| !omitible(repo, r, alcance));
    Ok(rutas)
}

/// La evidencia solo describe el trabajo de la fase.
pub(crate) fn limpiar_evidencia(ev: &mut EvidenciaCorrida, repo: &Path, alcance: &[String]) {
    ev.changed_files.retain(|r| !omitible(repo, r, alcance));
    ev.file_diffs.retain(|d| !omitible(repo, &d.path, alcance));
}

#[cfg(test)]
#[path = "generados_tests.rs"]
mod tests;
