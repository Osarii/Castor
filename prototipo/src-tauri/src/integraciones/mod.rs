pub mod comun;
pub mod devtools;
pub mod servicios_cloud;
pub mod gmail;
pub mod oauth;
pub mod spotify;
pub mod trello;

#[derive(Clone, serde::Serialize)]
pub struct EstadoIntegracion {
    pub proveedor: &'static str,
    pub conectado: bool,
}

#[tauri::command]
pub fn integraciones_estado() -> Vec<EstadoIntegracion> {
    ["trello", "gmail", "spotify"].map(|proveedor| EstadoIntegracion {
        proveedor,
        conectado: comun::leer(proveedor).ok().flatten().is_some(),
    }).to_vec()
}

#[tauri::command]
pub fn integraciones_desconectar(proveedor: String) -> Result<(), String> {
    if !["trello", "gmail", "spotify"].contains(&proveedor.as_str()) {
        return Err("Integración desconocida.".into());
    }
    comun::borrar(&proveedor)
}
