use std::{collections::HashMap, path::PathBuf, sync::atomic::AtomicBool};
use tauri::Manager;
use fiber_rs::{agents::{construir_solicitud_rol, ConfigAgentes, RolAgente}, isolation::aislamiento_nativo, safe_git::head_sha, actividad_corrida};

#[tauri::command]
pub async fn detectar_contexto_proyecto(repo: String) -> Result<fiber_rs::contexto_proyecto::ContextoProyecto, String> {
    tauri::async_runtime::spawn_blocking(move || fiber_rs::contexto_proyecto::detectar_contexto(&PathBuf::from(repo)))
        .await
        .map_err(|e| format!("Fallo interno al detectar el contexto del proyecto: {e}"))?
}

#[tauri::command]
pub fn git_head(repo: String) -> Result<String, String> {
    let ruta = PathBuf::from(repo);
    head_sha(&ruta).map_err(|e| format!("No se pudo obtener HEAD. Verifica que la ruta sea un repositorio Git con commits: {e}"))
}

#[tauri::command]
pub fn actividad_corrida(app: tauri::AppHandle, mision: String, desde: usize) -> Result<fiber_rs::actividad_corrida::ActividadCorrida, String> {
    let data = directorio_datos(&app)?;
    actividad_corrida::leer(&data, &mision, desde)
}

#[tauri::command]
pub async fn planificar_fases(prompt: String, repo: String) -> Result<Vec<fiber_rs::planificacion_fases::FasePrevista>, String> {
    tauri::async_runtime::spawn_blocking(move || planificar_fases_bloqueante(prompt, repo))
        .await
        .map_err(|e| format!("Fallo interno del hilo de planificación: {e}"))?
}

fn planificar_fases_bloqueante(prompt: String, repo: String) -> Result<Vec<fiber_rs::planificacion_fases::FasePrevista>, String> {
    let repo = PathBuf::from(repo);
    head_sha(&repo).map_err(|e| format!("Repositorio inválido o sin commits: {e}"))?;
    let env: HashMap<String, String> = std::env::vars().collect();
    let cfg = ConfigAgentes::desde_env(&env, repo.clone())?;
    let instrucciones = format!("Descompón esta solicitud en 2 a 6 fases ordenadas. Devuelve SOLO JSON como array; cada objeto tendrá id, titulo, area (backend/frontend/pruebas/docs/datos/otro), detalle (2-4 frases que expliquen qué hará y cómo se verifica), archivos (rutas previstas relativas, explícitas, sin comodines). Solicitud: {prompt}");
    let aislamiento = aislamiento_nativo();
    let agente = if std::path::Path::new(&cfg.claude_bin).is_file() { "claude" } else if std::path::Path::new(&cfg.codex_bin).is_file() { "codex" } else { "agy" };
    let cancelado = AtomicBool::new(false);
    for intento in 0..2 {
        let solicitud = construir_solicitud_rol(&cfg, agente, RolAgente::Revision, &instrucciones)?;
        let salida = aislamiento.ejecutar_cancelable(&solicitud, &cancelado).map_err(|e| format!("No se pudo invocar al agente {agente}: {e}"))?;
        if salida.exit_code != 0 { return Err(format!("El agente {agente} terminó con código {}", salida.exit_code)); }
        let texto = extraer_texto(agente, &salida.stdout);
        match fiber_rs::planificacion_fases::validar_fases(&texto) { Ok(f) => return Ok(f), Err(e) => { if intento == 1 { return Err(format!("El agente devolvió fases inválidas tras un reintento: {e}")); } } }
    }
    Err("No se pudo validar el plan de fases".into())
}

fn extraer_texto(agente: &str, stdout: &str) -> String {
    if agente == "claude" { return fiber_rs::runner::claude_final_text(stdout); }
    stdout.lines().filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| v.pointer("/item/text").or_else(|| v.pointer("/msg/message")).or_else(|| v.get("text")).or_else(|| v.pointer("/result/response")).and_then(serde_json::Value::as_str).map(str::to_owned)).last().unwrap_or_else(|| stdout.to_owned())
}

fn directorio_datos(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(std::env::var_os("ORCHESTOR_DATA_DIR").map(PathBuf::from).or_else(|| std::env::var_os("CASTOR_DATA_DIR").map(PathBuf::from)).unwrap_or(app.path().app_data_dir().map_err(|e| e.to_string())?.join("fiber")))
}
