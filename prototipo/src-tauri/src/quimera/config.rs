use std::fs;
use tauri::Manager;

use super::transporte::{Destino, URL_LOCAL};

pub(super) fn destino(app: &tauri::AppHandle) -> Result<Destino, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let archivo = dir.join("servidor.txt");
    let valor = if archivo.exists() {
        fs::read_to_string(archivo).map_err(|e| e.to_string())?
    } else {
        fs::write(archivo, format!("{URL_LOCAL}\n")).map_err(|e| e.to_string())?;
        URL_LOCAL.into()
    };
    Destino::leer(&valor)
}
