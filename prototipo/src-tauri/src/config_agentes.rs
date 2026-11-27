use std::path::Path;
use tauri::Manager;

const AJUSTE: &str = "permitir_llavero_claude.json";
const CONCURRENCIA: &str = "concurrencia_fases.json";

fn directorio_datos(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    Ok(std::env::var_os("ORCHESTOR_DATA_DIR").map(Into::into)
        .or_else(|| std::env::var_os("CASTOR_DATA_DIR").map(Into::into))
        .unwrap_or(app.path().app_data_dir().map_err(|e| e.to_string())?.join("fiber")))
}

#[tauri::command]
pub fn claude_llavero(app: tauri::AppHandle) -> Result<bool, String> {
    permitir_llavero_claude(&directorio_datos(&app)?)
}

#[tauri::command]
pub fn guardar_claude_llavero(app: tauri::AppHandle, permitir: bool) -> Result<(), String> {
    guardar_permitir_llavero_claude(&directorio_datos(&app)?, permitir)
}

#[tauri::command]
pub fn sistema_macos() -> bool { cfg!(target_os = "macos") }

#[tauri::command]
pub fn concurrencia_fases_global(app: tauri::AppHandle) -> Result<u8, String> {
    let ruta = directorio_datos(&app)?.join(CONCURRENCIA);
    if !ruta.exists() { return Ok(1); }
    let valor: u8 = serde_json::from_slice(&std::fs::read(ruta).map_err(|e| e.to_string())?)
        .map_err(|e| format!("Ajuste de concurrencia inválido: {e}"))?;
    if !(1..=4).contains(&valor) { return Err("La concurrencia global debe estar entre 1 y 4".into()); }
    Ok(valor)
}

#[tauri::command]
pub fn guardar_concurrencia_fases_global(app: tauri::AppHandle, maximo: u8) -> Result<(), String> {
    if !(1..=4).contains(&maximo) { return Err("La concurrencia global debe estar entre 1 y 4".into()); }
    let ruta = directorio_datos(&app)?.join(CONCURRENCIA);
    std::fs::create_dir_all(ruta.parent().ok_or("Ruta de ajustes inválida")?).map_err(|e| e.to_string())?;
    let temporal = ruta.with_extension("tmp");
    std::fs::write(&temporal, serde_json::to_vec(&maximo).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(temporal, ruta).map_err(|e| e.to_string())?;
    crate::objetivos::despacho::fijar_concurrencia_global(maximo as usize);
    Ok(())
}

pub fn permitir_llavero_claude(data: &Path) -> Result<bool, String> {
    if !cfg!(target_os = "macos") { return Ok(false); }
    let ruta = data.join(AJUSTE);
    if !ruta.exists() { return Ok(false); }
    serde_json::from_slice(&std::fs::read(ruta).map_err(|e| e.to_string())?)
        .map_err(|e| format!("Ajuste de Claude inválido: {e}"))
}

pub fn guardar_permitir_llavero_claude(data: &Path, permitir: bool) -> Result<(), String> {
    if !cfg!(target_os = "macos") { return Err("El acceso al llavero de macOS no está disponible en este sistema".into()); }
    let ruta = data.join(AJUSTE);
    std::fs::create_dir_all(data).map_err(|e| e.to_string())?;
    let tmp = data.join(format!(".{AJUSTE}.tmp"));
    std::fs::write(&tmp, serde_json::to_vec(&permitir).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(tmp, ruta).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valor_predeterminado_y_guardado_persistente() {
        let data = std::env::temp_dir().join(format!("quimera-ajuste-{}", uuid::Uuid::new_v4()));
        assert!(!permitir_llavero_claude(&data).unwrap());
        #[cfg(target_os = "macos")] {
            guardar_permitir_llavero_claude(&data, true).unwrap();
            assert!(permitir_llavero_claude(&data).unwrap());
        }
        let _ = std::fs::remove_dir_all(data);
    }
}
