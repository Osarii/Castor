use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use tempfile::tempdir;
use weir_desktop::{
    backend::{BackendError, FiberBackend},
    RealFiberBackend,
};

// 1. Traducido de `tests/live-runner-api.test.mjs`:
// "API shutdown ends live runs, kills their providers, and closes attached SSE streams"
// Al cancelar una misión activa o apagar el motor, se señalan los grupos de procesos,
// la misión pasa inmediatamente a CANCELLED (nunca VERIFIED) y se emiten los eventos finales.
#[test]
fn test_live_runner_api_cancel_ends_runs_and_emits_terminal_event() {
    let temp = tempdir().unwrap();
    let data_dir = temp.path().join("weir");
    let evidence_dir = data_dir.join("evidence");
    let backend = RealFiberBackend::with_config(
        data_dir,
        vec![evidence_dir],
        "http://127.0.0.1:1".into(),
        Duration::from_millis(100),
    );

    let eventos = Arc::new(Mutex::new(Vec::new()));
    let ev_clone = Arc::clone(&eventos);
    backend.set_event_sink(Arc::new(move |ev| {
        ev_clone.lock().unwrap().push(ev);
    }));

    let m006 = include_str!("../../../../evidence-mvp-real/E2E_MANIFEST_006.json");
    let creada = backend
        .crear_mision(m006)
        .expect("crear misión debe ser exitoso");
    assert_eq!(creada.resumen.estado, "RUNNING");
    assert_eq!(creada.veredicto.estado, "EN_CURSO");
    assert!(!creada.veredicto.verificado);

    // Cancelar la misión en curso
    let cancelada = backend
        .cancelar_mision(&creada.resumen.id)
        .expect("cancelar debe tener éxito");
    assert_eq!(cancelada.resumen.estado, "CANCELLED");
    assert_eq!(cancelada.veredicto.estado, "CANCELLED");
    assert_eq!(cancelada.resumen.veredicto, "CANCELLED");
    assert_eq!(cancelada.veredicto.motivo, "OPERATOR_CANCELLED");
    assert!(
        !cancelada.veredicto.verificado,
        "Una corrida cancelada NUNCA debe quedar VERIFIED"
    );

    let evs = eventos.lock().unwrap();
    assert!(
        evs.iter().any(|e| e.tipo == "mission_started"),
        "debe emitir mission_started"
    );
    assert!(
        evs.iter()
            .any(|e| e.tipo == "mission_finished" && e.fase.as_deref() == Some("cancelled")),
        "debe emitir mission_finished cancelado"
    );
}

// 2. Traducido de `tests/b3-api.test.mjs`:
// "projects come only from the registry" y validación de nombres de proyecto
#[test]
fn test_b3_api_live_projects_creation_and_listing() {
    let temp = tempdir().unwrap();
    let data_dir = temp.path().join("weir");
    let lp = fiber::live_projects::LiveProjects::new(&data_dir.join("live-projects")).unwrap();

    // Creación válida
    let proj = lp
        .create("proyecto-test-alpha")
        .expect("crear proyecto válido");
    assert!(proj.id.starts_with("project-"));
    assert_eq!(proj.status, "AVAILABLE");
    assert!(proj.repo_path.join(".orchestor-disposable").exists());
    assert!(proj.repo_path.join("package.json").exists());
    assert!(proj.repo_path.join("README.md").exists());

    // Nombres inválidos
    assert_eq!(lp.create("").unwrap_err(), "PROJECT_NAME_INVALID");
    assert_eq!(lp.create("   ").unwrap_err(), "PROJECT_NAME_INVALID");
    assert_eq!(
        lp.create(&"x".repeat(65)).unwrap_err(),
        "PROJECT_NAME_INVALID"
    );
    assert_eq!(lp.create("proj\0bad").unwrap_err(), "PROJECT_NAME_INVALID");

    let list = lp.list();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, proj.id);
}

// 3. Traducido de `tests/b3-api.test.mjs`:
// Validación estricta de manifiesto S0 (alcance, presupuestos, hashes, seguridad)
#[test]
fn test_b3_api_manifest_validation_s0_rules() {
    let backend = RealFiberBackend::new();

    // 006 es el manifiesto canónico real válido
    let m006 = include_str!("../../../../evidence-mvp-real/E2E_MANIFEST_006.json");
    let res_006 = backend.validar_manifiesto(m006).unwrap();
    assert!(res_006.valido);
    let s0 = res_006.resumen.unwrap();
    assert_eq!(
        s0.proyecto_id,
        "project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b"
    );
    assert_eq!(s0.asignaciones.len(), 2);
    assert_eq!(s0.presupuesto.max_provider_invocations, 10);
    assert_eq!(s0.presupuesto.max_repairs, 2);

    // 005 excede el límite de 1200 caracteres de objetivo
    let m005 = include_str!("../../../../evidence-mvp-real/E2E_MANIFEST_005.json");
    let res_005 = backend.validar_manifiesto(m005).unwrap();
    assert!(
        !res_005.valido,
        "005 debe ser rechazado por longitud de objetivo"
    );

    // Manifiesto con comodines o rutas fuera de raíces permitidas
    let mut val: serde_json::Value = serde_json::from_str(m006).unwrap();
    val["assignments"][0]["write_scope"] = serde_json::json!(["src/*.js"]);
    let res_wildcard = backend.validar_manifiesto(&val.to_string()).unwrap();
    assert!(!res_wildcard.valido, "debe rechazar comodines (*)");

    val["assignments"][0]["write_scope"] = serde_json::json!(["etc/passwd"]);
    let res_root = backend.validar_manifiesto(&val.to_string()).unwrap();
    assert!(!res_root.valido, "debe rechazar raíces no permitidas");

    // Solapamiento entre implementadores
    val["assignments"][0]["write_scope"] = serde_json::json!(["src/comun.js"]);
    val["assignments"][1]["write_scope"] = serde_json::json!(["src/comun.js"]);
    let res_overlap = backend.validar_manifiesto(&val.to_string()).unwrap();
    assert!(!res_overlap.valido, "debe rechazar solapamiento de alcance");
}

// 4. Traducido de `tests/b3-api.test.mjs`:
// "JCVH F3 handoff preserves only the validated task scopes in declared order"
#[test]
fn test_b3_api_jcvh_f3_handoff_preserves_task_scopes_in_declared_order() {
    let backend = RealFiberBackend::new();
    let m006 = include_str!("../../../../evidence-mvp-real/E2E_MANIFEST_006.json");
    let res = backend.validar_manifiesto(m006).unwrap();
    let s0 = res.resumen.unwrap();

    assert_eq!(s0.asignaciones.len(), 2);
    assert_eq!(s0.asignaciones[0].id, "codex-events");
    assert_eq!(s0.asignaciones[0].agent, "codex");
    assert_eq!(
        s0.asignaciones[0].write_scope,
        vec![
            "src/mission-control-events.js".to_string(),
            "tests/mission-control-events.test.js".to_string(),
        ]
    );

    assert_eq!(s0.asignaciones[1].id, "antigravity-insights");
    assert_eq!(s0.asignaciones[1].agent, "antigravity");
    assert_eq!(
        s0.asignaciones[1].write_scope,
        vec![
            "src/run-insights.js".to_string(),
            "tests/run-insights.test.js".to_string(),
        ]
    );
}

// 5. Traducido de `tests/b3-api.test.mjs`:
// Configuración y estado de servicios (Castor apagado por defecto, toggle seguro)
#[test]
fn test_b3_api_castor_bridge_opt_in_toggle() {
    let temp = tempdir().unwrap();
    let data_dir = temp.path().join("weir");
    let backend = RealFiberBackend::with_config(
        data_dir.clone(),
        vec![data_dir.join("evidence")],
        "http://127.0.0.1:1".into(),
        Duration::from_millis(100),
    );

    let inicial = backend.estado_servicios().unwrap();
    assert!(
        !inicial.motor.puente_castor,
        "Castor debe estar apagado por defecto"
    );

    let encendido = backend.configurar_puente_castor(true).unwrap();
    assert!(encendido.motor.puente_castor);

    let apagado = backend.configurar_puente_castor(false).unwrap();
    assert!(!apagado.motor.puente_castor);
}

// 6. Traducido de `tests/b3-api.test.mjs`:
// Consulta de misiones históricas, detalle y persistencia inmutable
#[test]
fn test_b3_api_mission_evidence_recovery_and_immutability() {
    let backend = RealFiberBackend::new();
    let misiones = backend.listar_misiones(None).unwrap();
    assert!(!misiones.is_empty());

    let m006_id = "79e410c6-3911-4f36-b9bd-1e907fc8e723";
    let detalle = backend.detalle_mision(m006_id).unwrap();

    assert_eq!(detalle.resumen.id, m006_id);
    assert_eq!(detalle.resumen.veredicto, "VERIFIED");
    assert!(detalle.veredicto.verificado);
    assert_eq!(
        detalle.veredicto.motivo,
        "TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED"
    );
    assert!(!detalle.ciclos.is_empty());
    assert!(!detalle.recibos.is_empty());

    // Misión no encontrada
    assert_eq!(
        backend.detalle_mision("no-existe-000"),
        Err(BackendError::MisionNoEncontrada("no-existe-000".into()))
    );
}

// 7. Traducido de `tests/b3-api.test.mjs`:
// Reglas de cancelación: una misión finalizada no se puede cancelar;
// cancelar una corrida nunca la deja en VERIFIED
#[test]
fn test_b3_api_cancellation_rules() {
    let backend = RealFiberBackend::new();
    let m006_id = "79e410c6-3911-4f36-b9bd-1e907fc8e723";

    // Intentar cancelar una misión ya finalizada da error MisionNoActiva
    let err = backend.cancelar_mision(m006_id);
    assert_eq!(err, Err(BackendError::MisionNoActiva(m006_id.into())));

    // Intentar cancelar una misión inexistente da error MisionNoActiva
    let err_inex = backend.cancelar_mision("00000000-0000-0000-0000-000000000000");
    assert_eq!(
        err_inex,
        Err(BackendError::MisionNoActiva(
            "00000000-0000-0000-0000-000000000000".into()
        ))
    );
}

// 8. Configuración y prueba de Ollama remoto (Tauri API parity)
#[test]
fn test_configuracion_ollama_y_prueba_conexion() {
    let temp = tempfile::tempdir().unwrap();
    let data_dir = temp.path().join("weir");
    let config_path = data_dir.join("config.json");
    std::env::set_var("WEIR_CONFIG_PATH", &config_path);

    let backend = RealFiberBackend::with_config(
        data_dir.clone(),
        vec![data_dir.join("evidence")],
        "http://127.0.0.1:1".into(),
        Duration::from_millis(100),
    );

    // Inicialmente no hay URL configurada
    let cfg_inicial = backend.obtener_configuracion().unwrap();
    assert_eq!(cfg_inicial.ollama_url, None);

    // Guardar URL válida de Tailscale
    let guardada = backend
        .guardar_configuracion_ollama("http://100.64.0.15:11434")
        .unwrap();
    assert_eq!(
        guardada.ollama_url.as_deref(),
        Some("http://100.64.0.15:11434")
    );
    assert_eq!(guardada.origen, "archivo");

    // Comprobar que obtener_configuracion ahora la devuelve
    let cfg_actualizada = backend.obtener_configuracion().unwrap();
    assert_eq!(
        cfg_actualizada.ollama_url.as_deref(),
        Some("http://100.64.0.15:11434")
    );

    // Rechaza credenciales en la URL
    let err_cred = backend.guardar_configuracion_ollama("http://user:secret@100.64.0.15:11434");
    assert!(matches!(
        err_cred,
        Err(BackendError::ConfiguracionInvalida(_))
    ));

    // Rechaza esquemas que no sean http o https
    let err_scheme = backend.guardar_configuracion_ollama("ftp://100.64.0.15:11434");
    assert!(matches!(
        err_scheme,
        Err(BackendError::ConfiguracionInvalida(_))
    ));

    // Probar conexión con URL inválida reporta disponible = false
    let prueba_invalida = backend.probar_conexion_ollama("").unwrap();
    assert!(!prueba_invalida.disponible);
    assert!(prueba_invalida.error.is_some());

    // Probar conexión contra un servidor local de prueba
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server_handle = std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            use std::io::{Read, Write};
            let mut buf = [0u8; 512];
            let _ = stream.read(&mut buf);
            let body = r#"{"version":"0.5.4"}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    let prueba_ok = backend
        .probar_conexion_ollama(&format!("http://127.0.0.1:{port}"))
        .unwrap();
    assert!(prueba_ok.disponible);
    assert_eq!(prueba_ok.version.as_deref(), Some("0.5.4"));
    assert!(prueba_ok.latencia_ms.is_some());
    assert!(prueba_ok.error.is_none());

    let _ = server_handle.join();
    std::env::remove_var("WEIR_CONFIG_PATH");
}
