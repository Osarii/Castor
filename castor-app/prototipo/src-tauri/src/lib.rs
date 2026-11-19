mod castor;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      castor::comandos::iniciar_latido(app.handle().clone());
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      castor::comandos::listar_dispositivos,
      castor::comandos::listar_proyectos,
      castor::comandos::propuesta_pendiente,
      castor::comandos::listar_reuniones,
      castor::comandos::obtener_transcripcion,
      castor::comandos::buscar_casos,
      castor::comandos::recientes_castor,
      castor::comandos::guardar_token,
      castor::comandos::borrar_token,
      castor::comandos::estado_conexion,
      castor::comandos::aceptar_sesion,
    ])
    .run(tauri::generate_context!())
    .expect("error while building tauri application");
}
