use std::fs;
use tauri::Manager;

pub fn url(app: &tauri::AppHandle) -> Result<String, String> {
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let archivo = dir.join("servidor.txt");
    let valor = if archivo.exists() {
        fs::read_to_string(archivo).map_err(|e| e.to_string())?
    } else {
        fs::write(archivo, "http://127.0.0.1:8080\n").map_err(|e| e.to_string())?;
        "http://127.0.0.1:8080".into()
    };
    let valor = valor.trim().trim_end_matches('/');
    let parsed = reqwest::Url::parse(valor).map_err(|e| e.to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err("La URL del servidor debe usar HTTP o HTTPS".into());
    }
    Ok(valor.into())
}
