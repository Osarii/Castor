mod internet;
mod browser_lifecycle;
mod capture_export;
mod design;
mod design_agent;
mod castor;
mod chat;
mod cuentas_codex;
mod consumo;
mod limites_codex;
mod uso_ia;
mod config_agentes;
pub mod escucha;
mod fiber;
mod entrega_pr;
mod secretos;
mod git_resumen;
pub mod objetivos;
mod vista_cambios;
mod vista_fases;
mod preparacion;
#[cfg(debug_assertions)]
mod ui_bridge;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(design::DesignState::default())
        .manage(internet::InternetState::default())
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let data = handle.path().app_data_dir().ok();
                tauri::async_runtime::spawn_blocking(move || {
                    if let Some(data) = data { browser_lifecycle::recover(&data); }
                }).await.ok();
                loop {
                    tokio::time::sleep(std::time::Duration::from_secs(60)).await;
                    let design = handle.state::<design::DesignState>().inner().clone();
                    let internet = handle.state::<internet::InternetState>().inner().clone();
                    tauri::async_runtime::spawn_blocking(move || {
                        design.expire();
                        internet.expire();
                    }).await.ok();
                }
            });
            if let Ok(maximo) = config_agentes::concurrencia_fases_global(app.handle().clone()) {
                objetivos::despacho::fijar_concurrencia_global(maximo as usize);
            }
            #[cfg(debug_assertions)]
            ui_bridge::iniciar(app.handle().clone());
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            let data_dir = std::env::var_os("ORCHESTOR_DATA_DIR")
                .map(std::path::PathBuf::from)
                .or_else(|| std::env::var_os("CASTOR_DATA_DIR").map(std::path::PathBuf::from))
                .unwrap_or_else(|| app.path().app_data_dir().unwrap_or_else(|_| std::path::PathBuf::from("/tmp/castor")).join("fiber"));
            let recuperacion = (|| -> Result<(), String> {
                let mut store = fiber_rs::objetivos_store::JsonObjetivosStore::abrir(&data_dir)?;
                fiber_rs::objetivo_reinicio::recuperar(&mut store, &data_dir)?;
                // Después de recuperar los intentos: confirma resultados sin commit y borra worktrees de fase sobrantes.
                fiber_rs::fases_reconciliar::reconciliar(&mut store, &data_dir).map(|_| ())
            })();
            if let Err(error) = recuperacion {
                eprintln!("No se pudieron recuperar misiones pendientes al arrancar: {error}");
            }
            castor::comandos::iniciar_latido(app.handle().clone());
            castor::servidor::iniciar(app.handle().clone());
            app.manage(fiber::iniciar(app.handle()).map_err(std::io::Error::other)?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            secretos::secretos,
            internet::internet_browser,
            cuentas_codex::cuentas_codex_listar,
            cuentas_codex::cuentas_codex_crear,
            cuentas_codex::cuentas_codex_iniciar_sesion,
            cuentas_codex::cuentas_codex_estado,
            cuentas_codex::cuentas_codex_eliminar,
            cuentas_codex::cuentas_codex_elegir,
            cuentas_codex::cuentas_agente_listar,
            cuentas_codex::cuentas_agente_crear,
            cuentas_codex::cuentas_agente_estado,
            cuentas_codex::cuentas_agente_elegir,
            cuentas_codex::cuentas_agente_eliminar,
            cuentas_codex::cuentas_agente_iniciar_sesion,
            cuentas_codex::agy_iniciar_sesion,
            cuentas_codex::agy_estado_sesion,
            consumo::listar_consumo,
            limites_codex::limites_codex,
            uso_ia::uso_claude,
            uso_ia::uso_antigravity,
            config_agentes::claude_llavero,
            config_agentes::guardar_claude_llavero,
            config_agentes::sistema_macos,
            config_agentes::concurrencia_fases_global,
            config_agentes::guardar_concurrencia_fases_global,
            castor::comandos::listar_dispositivos,
            castor::comandos::listar_proyectos,
            castor::comandos::crear_proyecto,
            castor::comandos::eliminar_proyecto,
            castor::comandos::propuesta_pendiente,
            castor::comandos::listar_reuniones,
            castor::comandos::obtener_transcripcion,
            castor::comandos::buscar_casos,
            castor::comandos::recientes_castor,
            castor::comandos::guardar_token,
            castor::comandos::borrar_token,
            castor::comandos::estado_conexion,
            castor::comandos::aceptar_sesion,
            fiber::estado_fiber,
            fiber::iniciar_mision_fiber,
            fiber::listar_plantillas_fiber,
            fiber::cancelar_mision_fiber,
            fiber::eventos_fiber,
            fiber::evidencia_fiber,
            fiber::corridas_fiber,
            fiber::progreso_fiber,
            git_resumen::estado_git,
            escucha::generar_clave_seguimiento,
            escucha::hashear_clave_seguimiento,
            escucha::validar_adjuntos_escucha,
            escucha::preparar_propuesta_mision,
            objetivos::objetivos,
            entrega_pr::entrega_pr,
            objetivos::fase_evidencia,
            chat::chat_castor,
            design::design_mode,
            vista_cambios::diff_lineas,
            vista_cambios::resumen_actividad,
            vista_cambios::churn_cuadros,
            vista_fases::git_head,
            preparacion::preparacion_estado,
            preparacion::preparacion_aprobar,
            preparacion::preparacion_revocar,
            vista_fases::detectar_contexto_proyecto,
            vista_fases::actividad_corrida,
            vista_fases::planificar_fases,
            vista_fases::fases_previstas_guardadas,
            vista_fases::crear_objetivo_por_fases,
            design::export_design_capture,
        ])
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                let design = window.state::<design::DesignState>().inner().clone();
                let internet = window.state::<internet::InternetState>().inner().clone();
                let data = window.app_handle().path().app_data_dir().ok();
                tauri::async_runtime::spawn_blocking(move || {
                    if let Some(data) = data { browser_lifecycle::shutdown(&data); }
                    design.close();
                    internet.close();
                });
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                if let Ok(data) = app.path().app_data_dir() { browser_lifecycle::shutdown(&data); }
                app.state::<design::DesignState>().close();
                app.state::<internet::InternetState>().close();
            }
        });
}
