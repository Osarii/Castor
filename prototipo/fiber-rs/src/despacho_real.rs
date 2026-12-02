//! Helpers compartidos para construir el entorno real de ejecución de misiones
//! y cancelar fases activas desde MCP (`fiber-rs`) y el escritorio (`src-tauri`).

use crate::{
    agents::ejecutor_desde_env,
    evidence::EvidenciaCorrida,
    misiones_activas::MisionesActivas,
    mission::ManifiestoMision,
    objetivos::EstadoTarea,
    objetivos_store::JsonObjetivosStore,
};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    path::Path,
    sync::{atomic::AtomicBool, Arc},
};

/// Mismo ajuste «Permitir que Claude use el llavero» que guarda la app en su carpeta de datos.
/// Sin archivo (o si no dice `true`) el sandbox sigue bloqueando el llavero.
pub fn permitir_llavero_guardado(data: &Path, env: &mut HashMap<String, String>) {
    let activo = cfg!(target_os = "macos")
        && std::fs::read(data.join("permitir_llavero_claude.json"))
            .ok()
            .and_then(|b| serde_json::from_slice::<bool>(&b).ok())
            .unwrap_or(false);
    if activo {
        env.insert("CASTOR_CLAUDE_KEYCHAIN".into(), "1".into());
    }
}

/// Construye el entorno base heredado para ejecutar o prevalidar un manifiesto.
pub fn entorno_base(data: &Path, forzar_data_dir: bool) -> HashMap<String, String> {
    let mut env: HashMap<String, String> = std::env::vars().collect();
    if forzar_data_dir {
        env.insert(
            "ORCHESTOR_DATA_DIR".into(),
            data.to_string_lossy().into_owned(),
        );
    } else {
        env.entry("ORCHESTOR_DATA_DIR".into())
            .or_insert_with(|| data.to_string_lossy().into_owned());
    }
    permitir_llavero_guardado(data, &mut env);
    env
}

/// Aplica las variables de cuenta seleccionadas para Codex, Claude y Antigravity.
pub fn aplicar_cuentas(env: &mut HashMap<String, String>, cuentas: [Option<&str>; 3]) {
    for (clave, id) in [
        ("CASTOR_CUENTA_CODEX", cuentas[0]),
        ("CASTOR_CUENTA_CLAUDE", cuentas[1]),
        ("CASTOR_CUENTA_AGY", cuentas[2]),
    ] {
        if let Some(id) = id {
            env.insert(clave.into(), id.into());
        }
    }
}

/// Ejecuta un manifiesto ya validado con el entorno y cuentas proporcionados.
pub fn ejecutar_manifiesto_real(
    manifiesto: ManifiestoMision,
    run_id: &str,
    cancelar: &Arc<AtomicBool>,
    env: &HashMap<String, String>,
) -> Result<EvidenciaCorrida, String> {
    let project_id = manifiesto.project.id.clone();
    let objective = manifiesto.objective.clone();
    ejecutor_desde_env(manifiesto, env)?.ejecutar(run_id, &project_id, &objective, cancelar)
}

/// Señala la cancelación de una única fase en curso de un objetivo.
pub fn cancelar_fase_activa(
    misiones: &MisionesActivas,
    data: &Path,
    objetivo_id: &str,
    tarea_id: &str,
) -> Result<Value, String> {
    let objetivo = JsonObjetivosStore::obtener_solo_lectura(data, objetivo_id)?;
    let tarea = objetivo
        .tareas
        .iter()
        .find(|t| t.entrada.id == tarea_id)
        .ok_or_else(|| format!("Tarea '{tarea_id}' desconocida"))?;
    if tarea.estado != EstadoTarea::EnCurso {
        return Err("Solo se puede cancelar una fase en curso".into());
    }
    let run = tarea.mision.clone().ok_or("La fase no tiene misión activa")?;
    Ok(json!({
        "cancelada": misiones.cancelar(&run),
        "mision": run,
        "tarea": tarea_id,
    }))
}
