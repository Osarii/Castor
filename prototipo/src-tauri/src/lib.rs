mod despertar;
mod automatizaciones;
mod internet;
mod importacion;
mod internet_policy;
mod auth_github;
mod captura_movil;
mod movil;
mod skills;
mod cerebro;
mod apps;
mod biblioteca;

mod browser_lifecycle;
mod capture_export;
mod paquete_app;
mod evidencia_fase;
mod cierre_proyecto;
mod design;
mod design_agent;
mod quimera;
mod chat;
mod asistente;
mod voz;
mod coordinador;
mod coordinador_alcance;
mod asistente_acciones;
mod asistente_proceso;
mod cuentas_codex;
mod cuentas_correo;
mod api_keys;
mod planificador_api;
mod consumo;
mod cuotas;
mod config_agentes;
pub mod escucha;
mod fiber;
mod entrega_pr;
mod secretos;
mod git_resumen;
pub mod objetivos;
mod vista_cambios;
mod vista_fases;
mod plan_por_partes;
mod plan_vivo;
#[cfg(debug_assertions)]
mod plan_vivo_demo;
mod recomendacion_proyecto;
mod rutas_datos;
mod llavero;
mod prueba_ui;
mod preparacion;
mod dependencias;
mod instalador;
mod instalador_plan;
mod instalador_faltante;
#[cfg(test)]
mod e2e_motor;
mod terminal;
mod inspector;
mod integraciones;
#[cfg(debug_assertions)]
mod ui_bridge;
mod escritorio;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let contexto = tauri::generate_context!();
    #[cfg(debug_assertions)]
    let contexto = {
        let mut contexto = contexto;
        prueba_ui::configurar(contexto.config_mut()).expect("No se pudo aislar el modo de prueba");
        contexto
    };
    let mut builder = tauri::Builder::default();
    if !prueba_ui::activa() {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(ventana) = app.get_window("main") { let _ = escritorio::mostrar(&ventana); }
        }));
    }
    let builder = builder
        .plugin(tauri_plugin_window_state::Builder::default()
            .with_denylist(&["panel-rapido"])
            .with_state_flags(escritorio::ESTADO_VENTANAS)
            .build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(|app, _, evento| {
            if evento.state != tauri_plugin_global_shortcut::ShortcutState::Pressed { return; }
            if let Some(ventana) = app.get_window("main") {
                if ventana.is_focused().unwrap_or(false) { let _ = ventana.hide(); }
                else { let _ = escritorio::mostrar(&ventana); }
            }
        }).build())
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_autostart::Builder::new().build());
    #[cfg(target_os = "macos")]
    let builder = builder.plugin(tauri_nspanel::init());
    #[cfg(not(debug_assertions))]
    let builder = builder.plugin(tauri_plugin_prevent_default::with_flags(
        tauri_plugin_prevent_default::Flags::all().difference(tauri_plugin_prevent_default::Flags::FOCUS_MOVE),
    ));
    builder
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(escritorio::PanelRapido::default())
        .manage(design::DesignState::default())
        .manage(internet::InternetState::default())
        .manage(auth_github::AuthGithub::default())
        .manage(terminal::Terminales::default())
        .manage(voz::Voz::default())
        .setup(|app| {
            #[cfg(debug_assertions)]
            prueba_ui::crear_ventanas(app.handle())?;
            escritorio::configurar(app.handle())?;
            if let Ok(ruta) = app.path().resolve("resources/rtk/rtk", tauri::path::BaseDirectory::Resource) {
                fiber_rs::rtk::configurar_binario(ruta);
            }
            voz::iniciar_expiracion(app.handle());
            if let Ok(directorio) = app.path().app_data_dir() {
                let directorio = directorio.join("design-mode");
                let lectura_visual = directorio.clone();
                fiber_rs::evidencia_fase::conectar_lectura_visual(move |proyecto, id| {
                    evidencia_fase::leer_captura_auditoria(&lectura_visual, proyecto, id)
                });
                fiber_rs::evidencia_fase::conectar_capturas(move |repo, proyecto, ruta, origen, momento| {
                    evidencia_fase::capturar(&directorio, repo, proyecto, ruta, origen, momento)
                });
            }
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                if !prueba_ui::activa() {
                    let data = handle.path().app_data_dir().ok();
                    tauri::async_runtime::spawn_blocking(move || {
                        if let Some(data) = data { browser_lifecycle::recover(&data); }
                    }).await.ok();
                }
                loop {
                    tokio::time::sleep(std::time::Duration::from_secs(60)).await;
                    let design = handle.state::<design::DesignState>().inner().clone();
                    tauri::async_runtime::spawn_blocking(move || {
                        design.expire();
                    }).await.ok();
                }
            });
            if let Ok(maximo) = config_agentes::concurrencia_fases_global(app.handle().clone()) {
                objetivos::despacho::fijar_concurrencia_global(maximo as usize);
            }
            #[cfg(debug_assertions)]
            if !prueba_ui::activa() {
                ui_bridge::iniciar(app.handle().clone(), None);
            }
            app.handle().plugin(
                tauri_plugin_log::Builder::default()
                    .level(log::LevelFilter::Info)
                    .filter(|registro| cfg!(debug_assertions) || registro.target() == quimera::token::LOG_TARGET)
                    .build(),
            )?;
            let data_dir = rutas_datos::directorio_datos_o_temporal(app.handle());
            if !prueba_ui::activa() {
                objetivos::iniciar_recuperacion(data_dir.clone());
                app.manage(objetivos::despacho::iniciar_vigilante_cuotas(data_dir)?);
            }
            app.manage(despertar::iniciar(app.handle().clone())?);
            automatizaciones::iniciar(app.handle()).map_err(std::io::Error::other)?;
            llavero::configurar(app.handle());
            movil::iniciar(app.handle());
            api_keys::conectar();
            fiber_rs::revision_api::conectar(
                |agente| fiber_rs::revision_api::admite(agente) && api_keys::llave_planificador(agente).is_ok(),
                planificador_api::revisar,
            );
            fiber_rs::agente_personalizado::conectar(&rutas_datos::directorio_datos_o_temporal(app.handle()));
            if !prueba_ui::activa() {
                quimera::servidor::iniciar(app.handle().clone());
            }
            #[cfg(debug_assertions)]
            let puerto_prueba = prueba_ui::datos()
                .map(|datos| quimera::servidor::iniciar_prueba(app.handle(), datos))
                .transpose()?;
            app.manage(fiber::iniciar(app.handle()).map_err(std::io::Error::other)?);
            #[cfg(debug_assertions)]
            if let Some(puerto) = puerto_prueba {
                ui_bridge::iniciar(app.handle().clone(), Some(puerto));
            }
            Ok(())
        })
        .invoke_handler(|invoke| {
            if !escritorio::admite_comando(invoke.message.webview_ref().label(), invoke.message.command()) {
                invoke.resolver.reject("Acceso exclusivo de Quimera");
                return true;
            }
            if prueba_ui::activa() && (matches!(invoke.message.command(),
                "iniciar_mision_fiber" | "chat_quimera" | "asistente_consultar" | "crear_objetivo_por_fases"
                | "planificar_fases" | "planificar_decisiones" | "mejorar_prompt_fases"
                | "redactar_skill_proyecto" | "aceptar_plan_importacion"
            ) || (invoke.message.command() == "preguntar_fase_en_curso" && !plan_vivo::demo_activo())) {
                invoke.resolver.reject("La ejecución de agentes está desactivada en el modo de prueba de interfaz");
                return true;
            }
            let handler: fn(tauri::ipc::Invoke<tauri::Wry>) -> bool = tauri::generate_handler![
            movil::telefono_estado,
            movil::telefono_codigo,
            movil::telefono_olvidar_codigo,
            movil::telefono_responder,
            movil::telefono_quitar,
            movil::telefono_acceso_github,
            movil::telefono_cuenta_configurar,
            automatizaciones::automatizaciones_listar,
            automatizaciones::automatizaciones_guardar,
            automatizaciones::automatizaciones_borrar,
            automatizaciones::automatizaciones_pausar,
            automatizaciones::automatizaciones_ejecutar,
            automatizaciones::automatizaciones_corridas,
            automatizaciones::automatizaciones_cancelar,
            automatizaciones::automatizaciones_probar_paso,
            automatizaciones::automatizaciones_aprobar,
            automatizaciones::automatizaciones_rechazar,
            escritorio::escritorio_fases,
            escritorio::escritorio_edicion,
            escritorio::escritorio_tray,
            escritorio::escritorio_panel,
            escritorio::escritorio_cerrar_panel,
            escritorio::escritorio_worktree,
            escritorio::escritorio_ir,
            escritorio::escritorio_transparencia_reducida,
            escritorio::escritorio_decision,
            api_keys::agentes_registro,
            api_keys::agente_instalacion,
            planificador_api::modelos_planificador_api,
            api_keys::agente_personalizado_leer,
            api_keys::agente_personalizado_guardar,
            api_keys::api_costos_guardar,
            api_keys::api_costos_config,
            api_keys::api_keys_listar,
            api_keys::api_key_guardar,
            api_keys::api_key_probar,
            api_keys::api_key_modo,
            api_keys::api_key_eliminar,
            terminal::terminal_abrir,
            terminal::terminal_escribir,
            terminal::terminal_redimensionar,
            terminal::terminal_cerrar,
            inspector::inspector_arbol,
            inspector::inspector_contenido,
            inspector::inspector_cambios,
            inspector::inspector_cambios_archivos,
            inspector::inspector_diff,
            inspector::imagen::inspector_imagen,
            auth_github::github_preparar,
            auth_github::github_esperar,
            auth_github::github_cancelar,
            auth_github::github_abrir,
            skills::skills_abrir_repositorio,
            secretos::secretos,
            internet::internet_browser,
            internet::escritorio_navegador,
            cuentas_codex::cuentas_agente_listar,
            cuentas_codex::cuentas_agente_crear,
            cuentas_codex::cuentas_agente_estado,
            cuentas_codex::cuentas_agente_elegir,
            cuentas_codex::cuentas_agente_eliminar,
            cuentas_codex::cuentas_agente_iniciar_sesion,
            cuentas_codex::cuentas_agente_guardar_token,
            cuentas_codex::gemini_iniciar_sesion,
            consumo::listar_consumo,
            cuotas::cuotas_cuentas,
            cuotas::cuota_cuenta,
            cuotas::cuotas_resumen_hoy,
            config_agentes::sistema_macos,
            config_agentes::ajuste_rtk,
            config_agentes::guardar_ajuste_rtk,
            config_agentes::ajuste_chat_nuevo,
            config_agentes::guardar_ajuste_chat_nuevo,
            config_agentes::concurrencia_fases_global,
            config_agentes::guardar_concurrencia_fases_global,
            config_agentes::llavero_antigravity,
            config_agentes::guardar_llavero_antigravity,
            quimera::comandos::listar_dispositivos,
            quimera::comandos::listar_proyectos,
            quimera::comandos::crear_proyecto,
            importacion::importar_proyecto,
            importacion::cancelar_importacion,
            importacion::informe_importacion,
            importacion::analizar_importacion,
            importacion::aceptar_plan_importacion,
            quimera::comandos::eliminar_proyecto,
            quimera::comandos::propuesta_pendiente,
            quimera::comandos::listar_reuniones,
            quimera::comandos::obtener_transcripcion,
            quimera::comandos::buscar_casos,
            quimera::comandos::guardar_token,
            quimera::comandos::borrar_token,
            quimera::comandos::estado_conexion,
            quimera::comandos::aceptar_sesion,
            integraciones::integraciones_estado,
            integraciones::integraciones_desconectar,
            integraciones::oauth::integraciones_oauth_conectar,
            integraciones::oauth::integraciones_oauth_configurar_client_id,
            integraciones::trello::trello_conectar,
            integraciones::trello::trello_tableros,
            integraciones::trello::trello_listas,
            integraciones::trello::trello_tarjetas,
            integraciones::trello::trello_crear_tarjeta,
            integraciones::trello::trello_mover_tarjeta,
            integraciones::trello::trello_editar_tarjeta,
            integraciones::gmail::gmail_listar,
            integraciones::gmail::gmail_leer,
            integraciones::gmail::gmail_enviar,
            integraciones::spotify::spotify_actual,
            integraciones::spotify::spotify_control,
            integraciones::spotify::spotify_buscar,
            integraciones::devtools::devtools_estado,
            integraciones::devtools::devtools_github_repos,
            integraciones::devtools::devtools_github_prs,
            integraciones::devtools::devtools_postman_ejecutar,
            integraciones::servicios_cloud::devtools_servicios_estado,
            integraciones::servicios_cloud::devtools_servicios_conectar,
            integraciones::servicios_cloud::devtools_servicios_listar,
            integraciones::servicios_cloud::devtools_servicios_desconectar,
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
            cerebro::cerebro,
            apps::apps,
            biblioteca::biblioteca,
            objetivos::objetivos,
            entrega_pr::entrega_pr,
            objetivos::fase_evidencia,
            cierre_proyecto::proyecto_cierre,
            chat::chat_quimera,
            asistente::asistente_proveedores,
            asistente::asistente_consultar,
            voz::voz_estado,
            voz::voz_descargar_modelo,
            voz::transcribir_audio,
            coordinador::coordinador_borrador,
            coordinador::coordinador_preparar,
            coordinador::coordinador_validar,
            asistente::asistente_cancelar,
            design::design_mode,
            vista_cambios::diff_lineas,
            vista_cambios::resumen_actividad,
            vista_fases::git_head,
            preparacion::preparacion_estado,
            preparacion::preparacion_aprobar,
            preparacion::preparacion_revocar,
            dependencias::dependencias_plan,
            dependencias::dependencias_confirmar,
            dependencias::dependencias_nueva_app,
            preparacion::dependencias_estado,
            preparacion::dependencias_aprobar,
            vista_fases::detectar_contexto_proyecto,
            vista_fases::actividad_corrida,
            vista_fases::planificar_fases,
            instalador_plan::instalacion_stack_estado,
            vista_fases::planificar_decisiones,
            vista_fases::mejorar_prompt_fases,
            vista_fases::redactar_skill_proyecto,
            vista_fases::fases_previstas_guardadas,
            vista_fases::crear_objetivo_por_fases,
            plan_vivo::avance_fases_en_curso,
            plan_vivo::preguntar_fase_en_curso,
            plan_vivo::resumen_hoy_proyectos,
            plan_vivo::portada_hoy,
            design::export_design_capture,
            ];
            handler(invoke)
        })
        .on_page_load(|view, payload| {
            // Si la interfaz se recarga, nadie más cerraría la página que Diseño dejó encima.
            if view.label() == "main" && matches!(payload.event(), tauri::webview::PageLoadEvent::Started) {
                let design = view.state::<design::DesignState>().inner().clone();
                let app = view.app_handle().clone();
                tauri::async_runtime::spawn_blocking(move || design.recoger_vistas(&app));
            }
            if view.label() == "navegador" && matches!(payload.event(), tauri::webview::PageLoadEvent::Started) {
                let state = view.state::<internet::InternetState>().inner().clone();
                let generation = state.invalidate();
                // No tomar el cerrojo en el hilo de interfaz: add_child puede estar esperándolo.
                tauri::async_runtime::spawn_blocking(move || state.close_invalidated(generation));
            }
        })
        .on_window_event(|window, event| {
            if window.label() == "navegador" && matches!(event, tauri::WindowEvent::Resized(size) if size.width == 0 || size.height == 0) {
                let state = window.state::<internet::InternetState>().inner().clone();
                let parent = window.clone();
                tauri::async_runtime::spawn_blocking(move || state.hide_if_minimized(&parent));
            }
            if window.label() == "navegador" && matches!(event, tauri::WindowEvent::CloseRequested { .. }) {
                let state = window.state::<internet::InternetState>().inner().clone();
                let generation = state.invalidate();
                tauri::async_runtime::spawn_blocking(move || state.close_invalidated(generation));
            }
            #[cfg(target_os = "macos")]
            if window.label() == "main" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
            if ["main", "terminal"].contains(&window.label()) && matches!(event, tauri::WindowEvent::Destroyed) {
                window.state::<terminal::Terminales>().cerrar_todas();
            }
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                asistente::cancelar_activa();
                let design = window.state::<design::DesignState>().inner().clone();
                let internet = window.state::<internet::InternetState>().inner().clone();
                tauri::async_runtime::spawn_blocking(move || {
                    design.close();
                    internet.close();
                });
            }
        })
        .build(contexto)
        .expect("error while building tauri application")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                app.state::<despertar::Vigilante>().detener();
                app.state::<terminal::Terminales>().cerrar_todas();
                asistente::cancelar_activa();
                asistente_proceso::cancelar_todos();
                let fiber = app.try_state::<fiber::Fiber>();
                let misiones = objetivos::despacho::misiones();
                let mut listo_misiones = misiones.cerrar();
                let mut listo_fiber = fiber.as_ref().map(|f| f.cancelar_activas()).unwrap_or(true);
                let mut listas_vistas = cierre_proyecto::cerrar_vistas();
                let limite = std::time::Instant::now() + std::time::Duration::from_secs(2);
                while (!listo_misiones || !listo_fiber || !listas_vistas) && std::time::Instant::now() < limite {
                    std::thread::sleep(std::time::Duration::from_millis(25));
                    if !listo_misiones {
                        listo_misiones = misiones.cerrar();
                    }
                    if !listo_fiber {
                        listo_fiber = fiber.as_ref().map(|f| f.cancelar_activas()).unwrap_or(true);
                    }
                    if !listas_vistas { listas_vistas = cierre_proyecto::cerrar_vistas(); }
                }
                apps::cerrar_todo();
                app.state::<design::DesignState>().close();
            }
        });
}
