use std::fs;
use std::sync::OnceLock;
use tauri::Manager;

use super::transporte::{Destino, URL_LOCAL};

static DESTINO_CACHE: OnceLock<Destino> = OnceLock::new();

pub(super) fn destino(app: &tauri::AppHandle) -> Result<Destino, String> {
    if let Some(d) = DESTINO_CACHE.get() {
        return Ok(d.clone());
    }
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let archivo = dir.join("servidor.txt");
    let valor = if archivo.exists() {
        fs::read_to_string(archivo).map_err(|e| e.to_string())?
    } else {
        fs::write(archivo, format!("{URL_LOCAL}\n")).map_err(|e| e.to_string())?;
        URL_LOCAL.into()
    };
    let destino = Destino::leer(&valor)?;
    let _ = DESTINO_CACHE.set(destino.clone());
    Ok(destino)
}
