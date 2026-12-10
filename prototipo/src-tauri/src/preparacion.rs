use std::path::{Path, PathBuf};
use fiber_rs::{preparacion, safe_git::{es_sha_git, head_sha}};

pub(crate) fn repo_valido(repo: &str) -> Result<PathBuf, String> {
    let ruta = Path::new(repo);
    if !ruta.is_absolute() { return Err("El repositorio debe tener una ruta absoluta".into()); }
    ruta.canonicalize().map_err(|e| format!("No se pudo abrir el repositorio: {e}"))
}

fn commit_valido(repo: &Path, commit: Option<String>) -> Result<String, String> {
    let commit = match commit { Some(c) => c, None => head_sha(repo)? };
    if !es_sha_git(&commit) { return Err("El commit debe ser un SHA de Git".into()); }
    Ok(commit)
}

#[tauri::command]
pub async fn preparacion_estado(app: tauri::AppHandle, repo: String, commit: Option<String>) -> Result<preparacion::Estado, String> {
    let data = crate::vista_fases::directorio_datos(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let repo = repo_valido(&repo)?;
        let commit = commit_valido(&repo, commit)?;
        preparacion::estado(&repo, &commit, Some(&data))
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn preparacion_aprobar(app: tauri::AppHandle, repo: String, commit: String, hash: String) -> Result<(), String> {
    // El puente de UI de pruebas permite a un agente pulsar botones: con él activo no se aprueba nada.
    if cfg!(debug_assertions) && std::env::var("CASTOR_UI_BRIDGE").ok().as_deref() == Some("1") {
        return Err("No se puede aprobar la preparación con el puente de UI de pruebas activo".into());
    }
    let data = crate::vista_fases::directorio_datos(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let repo = repo_valido(&repo)?;
        let commit = commit_valido(&repo, Some(commit))?;
        preparacion::aprobar(&repo, &commit, &hash, &data)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn preparacion_revocar(app: tauri::AppHandle, repo: String) -> Result<(), String> {
    let data = crate::vista_fases::directorio_datos(&app)?;
    tauri::async_runtime::spawn_blocking(move || crate::dependencias::revocar(&repo_valido(&repo)?, &data))
        .await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn dependencias_estado(app: tauri::AppHandle, repo: String) -> Result<Option<preparacion::Estado>, String> {
    let data = crate::vista_fases::directorio_datos(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let repo = repo_valido(&repo)?;
        preparacion::estado_dependencias(&repo, &head_sha(&repo)?, &data)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn dependencias_aprobar(app: tauri::AppHandle, repo: String, commit: String) -> Result<(), String> {
    if cfg!(debug_assertions) && std::env::var("CASTOR_UI_BRIDGE").ok().as_deref() == Some("1") {
        return Err("No se puede aprobar la instalación con el puente de UI de pruebas activo.".into());
    }
    let data = crate::vista_fases::directorio_datos(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let repo = repo_valido(&repo)?;
        preparacion::aprobar_dependencias(&repo, &commit_valido(&repo, Some(commit))?, &data)
    }).await.map_err(|e| e.to_string())?
}
