use std::path::PathBuf;
use tauri::Manager;

pub(crate) fn directorio_datos(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    #[cfg(debug_assertions)]
    if let Some(datos) = crate::prueba_ui::datos() {
        return Ok(datos.join("fiber"));
    }
    if let Some(dir) = std::env::var_os("ORCHESTOR_DATA_DIR")
        .or_else(|| std::env::var_os("CASTOR_DATA_DIR"))
    {
        return Ok(PathBuf::from(dir));
    }
    Ok(app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("fiber"))
}

pub(crate) fn directorio_datos_o_temporal(app: &tauri::AppHandle) -> PathBuf {
    directorio_datos(app).unwrap_or_else(|_| PathBuf::from("/tmp/castor").join("fiber"))
}
