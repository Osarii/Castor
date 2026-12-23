use std::io::Read;
use super::*;
use crate::mission::{
    AsignacionMision, ManifiestoMision, PresupuestoManifiesto, MISSION_SCHEMA,
};
use std::sync::{MutexGuard, OnceLock};

static ENTORNO: OnceLock<Mutex<()>> = OnceLock::new();

#[test]
fn fallos_resumen_mcp_es_lectura_y_cuenta_la_muestra() {
    let data = std::env::temp_dir().join(format!("mcp-fallos-{}", Uuid::new_v4()));
    let dir = data.join("registro-fallos"); fs::create_dir_all(&dir).unwrap();
    let muestra = include_bytes!("../../../scripts/muestras/fallos/registro-fallos/2025-01.jsonl");
    let ruta = dir.join("2025-01.jsonl"); fs::write(&ruta, muestra).unwrap();
    let modificado = fs::metadata(&ruta).unwrap().modified().unwrap();
    let r = llamar(&data, "fallos_resumen", json!({"desde":"2025-01-01","limite":1})).unwrap();
    assert_eq!(r["total"],2); assert_eq!(r["recientes"].as_array().unwrap().len(),1);
    let motor = r["por_clasificacion"].as_array().unwrap().iter().find(|r| r["nombre"] == "motor").unwrap();
    assert_eq!(motor["conteo"],1); assert_eq!(motor["porcentaje"],50.0);
    assert_eq!(r["motor_top3"][0]["subcausa"],"checkpoint");
    assert!(herramientas().iter().any(|h| h["name"] == "fallos_resumen"));
    assert_eq!(fs::read(&ruta).unwrap(), muestra);
    assert_eq!(fs::metadata(&ruta).unwrap().modified().unwrap(),modificado);
    assert_eq!(fs::read_dir(&data).unwrap().count(),1); assert_eq!(fs::read_dir(&dir).unwrap().count(),1);
    fs::remove_dir_all(data).unwrap();
}

#[test]
fn recuperar_ultima_exige_confirmacion_antes_de_tocar_el_almacen() {
    let _guard = entorno();
    std::env::set_var("CASTOR_MCP_PERMITIR_ESCRITURA", "1");
    let data = std::env::temp_dir().join(format!("mcp-confirmacion-{}", Uuid::new_v4()));
    for confirmado in [Value::Null, json!(false), json!("true")] {
        let error = llamar(&data, "tarea_recuperar_ultima",
            json!({"id":Uuid::new_v4().to_string(),"tarea":"principal","confirmado":confirmado})).unwrap_err();
        assert!(error.contains("confirmarla"), "{error}");
    }
    assert!(llamar(&data, "tarea_recuperar_ultima", json!({"confirmado":true})).unwrap_err().contains("id"));
    assert!(!data.exists());
    std::env::remove_var("CASTOR_MCP_PERMITIR_ESCRITURA");
}

#[test]
fn objetivo_guardado_y_despacho_real_revalidan_repositorios() {
    let _guard = entorno();
    let raiz = std::env::temp_dir().join(format!("mcp-revalidar-{}", Uuid::new_v4()));
    let (data, permitido, externo) = (raiz.join("data"), raiz.join("permitido"), raiz.join("externo"));
    for dir in [&data, &permitido, &externo] { fs::create_dir_all(dir).unwrap(); }
    let id = crear_objetivo(&data, &externo);
    std::env::set_var("CASTOR_MCP_REPOS_PERMITIDOS", &permitido);
    let servidor = ServidorMcp::nuevo(Arc::new(EjecutorFailClosed));
    assert!(lanzar(&data, &id, &servidor).unwrap_err().contains("Repo no permitido"));
    assert!(servidor.trabajadores.lock().unwrap().is_empty());
    let m: ManifiestoMision = serde_json::from_value(solicitud_repo(&externo)["tareas"][0]["variantes"][0]["manifiesto"].clone()).unwrap();
    let ejecutor = ejecutor_real::EjecutorReal::nuevo(data.clone());
    assert!(ejecutor.ejecutar_manifiesto_con_cuenta(&m, &Uuid::new_v4().to_string(),
        &Arc::new(AtomicBool::new(false)), [None; 3], &data)
        .unwrap_err().contains("Repo no permitido"));
    std::env::remove_var("CASTOR_MCP_REPOS_PERMITIDOS");
    assert!(lanzar(&data, &id, &servidor).is_err());
    fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn despacho_permite_worktree_de_fase_solo_de_repo_autorizado() {
    let _guard = entorno();
    let raiz = std::env::temp_dir().join(format!("mcp-worktree-{}", Uuid::new_v4()));
    let (data, repo, externo) = (raiz.join("data"), raiz.join("repo"), raiz.join("externo"));
    let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
    fs::create_dir_all(&externo).unwrap();
    let run = Uuid::new_v4().to_string();
    let fase = crate::fases_git::FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
    std::env::set_var("CASTOR_MCP_REPOS_PERMITIDOS", &repo);
    assert!(repos::validar_despacho(&fase.ruta, &data, &run).is_ok());
    assert!(repos::validar_despacho(&fase.ruta, &data, &Uuid::new_v4().to_string()).is_err());
    std::env::set_var("CASTOR_MCP_REPOS_PERMITIDOS", &externo);
    assert!(repos::validar_despacho(&fase.ruta, &data, &run).is_err());
    std::env::set_var("CASTOR_MCP_REPOS_PERMITIDOS", &repo);
    fase.quitar_worktree();
    fs::create_dir_all(&fase.ruta).unwrap();
    assert!(repos::validar_despacho(&fase.ruta, &data, &run).is_err());
    fase.eliminar_todo(&data);
    std::env::remove_var("CASTOR_MCP_REPOS_PERMITIDOS");
    fs::remove_dir_all(raiz).unwrap();
}

fn entorno() -> MutexGuard<'static, ()> {
    ENTORNO
        .get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

fn guardar_catalogo_mcp(carpeta: &Path, fuente: &str) {
    use crate::biblioteca::{cache, esquema::{CatalogoValidado, VERSION_CATALOGO}};
    let catalogo = CatalogoValidado {
        version: VERSION_CATALOGO,
        elementos: vec![],
        conteos: Default::default(),
    };
    cache::guardar_catalogo(carpeta, fuente, cache::ahora_unix(), &catalogo).unwrap();
}

fn estado_cache_mcp(data: &Path) -> Value {
    let servidor = ServidorMcp::nuevo(Arc::new(EjecutorFailClosed));
    let respuesta = procesar_con_servidor(
        data,
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"biblioteca_estado_cache"}}"#,
        None,
        &servidor,
    );
    assert_ne!(respuesta["result"]["isError"], true, "{respuesta}");
    serde_json::from_str(respuesta["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
}

#[test]
fn biblioteca_mcp_lee_la_biblioteca_hermana_de_fiber_y_desde_la_raiz() {
    let raiz = std::env::temp_dir().join(format!("mcp-biblioteca-{}", Uuid::new_v4()));
    let fiber = raiz.join("fiber");
    let biblioteca = raiz.join("biblioteca");
    fs::create_dir_all(&fiber).unwrap();
    fs::create_dir_all(biblioteca.join("proyectos")).unwrap();
    guardar_catalogo_mcp(&biblioteca, "hermana");

    for datos in [&fiber, &raiz] {
        let estado = estado_cache_mcp(datos);
        assert_eq!(estado["disponible"], true);
        assert_eq!(estado["fuente"], "hermana");
    }
    fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn biblioteca_mcp_lee_el_catalogo_hermano_sin_proyectos() {
    let raiz = std::env::temp_dir().join(format!("mcp-biblioteca-{}", Uuid::new_v4()));
    let fiber = raiz.join("fiber");
    fs::create_dir_all(&fiber).unwrap();
    guardar_catalogo_mcp(&raiz.join("biblioteca"), "solo catálogo");

    let estado = estado_cache_mcp(&fiber);
    assert_eq!(estado["disponible"], true);
    assert_eq!(estado["fuente"], "solo catálogo");
    fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn biblioteca_mcp_prefiere_la_biblioteca_dentro_de_fiber() {
    let raiz = std::env::temp_dir().join(format!("mcp-biblioteca-{}", Uuid::new_v4()));
    let fiber = raiz.join("fiber");
    guardar_catalogo_mcp(&raiz.join("biblioteca"), "hermana");
    guardar_catalogo_mcp(&fiber.join("biblioteca"), "local");

    let estado = estado_cache_mcp(&fiber);
    assert_eq!(estado["disponible"], true);
    assert_eq!(estado["fuente"], "local");
    fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn biblioteca_mcp_solo_busca_en_el_padre_si_la_carpeta_es_fiber() {
    let raiz = std::env::temp_dir().join(format!("mcp-biblioteca-{}", Uuid::new_v4()));
    let datos = raiz.join("datos");
    fs::create_dir_all(&datos).unwrap();
    guardar_catalogo_mcp(&raiz.join("biblioteca"), "hermana");

    assert_eq!(estado_cache_mcp(&datos)["disponible"], false);
    guardar_catalogo_mcp(&datos.join("biblioteca"), "local");
    assert_eq!(estado_cache_mcp(&datos)["fuente"], "local");
    fs::remove_dir_all(raiz).unwrap();
}

fn puente_falso(data: &Path, status: u16, requests: usize, registro: Arc<Mutex<Vec<Value>>>) -> u16 {
    use std::net::TcpListener;
    let listener=TcpListener::bind("127.0.0.1:0").unwrap();
    let port=listener.local_addr().unwrap().port();
    fs::write(data.join("ui-bridge.json"),json!({"puerto":port,"token":"0123456789abcdef0123456789abcdef"}).to_string()).unwrap();
    thread::spawn(move || { for _ in 0..requests {
        let (mut stream,_)=listener.accept().unwrap();
        let mut req=Vec::new(); let mut buf=[0;1024]; let mut header_end=None; let mut content_len=0usize;
        loop { let n=stream.read(&mut buf).unwrap(); if n==0 {break} req.extend_from_slice(&buf[..n]);
            if header_end.is_none() { if let Some(i)=req.windows(4).position(|w|w==b"\r\n\r\n") { header_end=Some(i+4); let h=String::from_utf8_lossy(&req[..i]); content_len=h.lines().find_map(|l|l.to_ascii_lowercase().strip_prefix("content-length: ").and_then(|v|v.parse().ok())).unwrap_or(0); } }
            if header_end.is_some_and(|i|req.len()>=i+content_len){break}
        }
        let i=header_end.unwrap(); let auth=String::from_utf8_lossy(&req[..i]).contains("Bearer 0123456789abcdef0123456789abcdef");
        let body:Value=serde_json::from_slice(&req[i..i+content_len]).unwrap(); registro.lock().unwrap().push(body.clone());
        let (code,payload)=if !auth {(401,json!({"ok":false,"error":"no autorizado"}))} else if status==400 {(400,json!({"ok":false,"error":"La referencia e27 caducó; ejecute ui_snapshot de nuevo"}))} else {(status,json!({"ok":true,"accion":body["accion"],"titulo":"Quimera","url":"http://localhost/","elementos":[],"texto":"visible"}))};
        let payload=payload.to_string(); write!(stream,"HTTP/1.1 {code} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",if code==200{"OK"}else{"Unauthorized"},payload.len()).unwrap();
    }}); port
}

#[test]
fn herramientas_ui_envian_acciones_y_validan_permiso_y_puente() {
    let _guard=entorno(); let data=std::env::temp_dir().join(format!("mcp-ui-{}",Uuid::new_v4())); fs::create_dir_all(&data).unwrap();
    let registro=Arc::new(Mutex::new(Vec::new())); puente_falso(&data,200,6,registro.clone());
    std::env::remove_var("CASTOR_MCP_PERMITIR_UI");
    assert!(llamar(&data,"ui_texto",json!({})).unwrap_err().contains("CASTOR_MCP_PERMITIR_UI=1"));
    std::env::set_var("CASTOR_MCP_PERMITIR_UI","1");
    for (name,args) in [
        ("ui_snapshot",json!({})),
        ("ui_click",json!({"ref":"e1"})),
        ("ui_escribir",json!({"ref":"e2","texto":"hola","enviar":true})),
        ("ui_tecla",json!({"tecla":"Ctrl+N"})),
        ("ui_esperar",json!({"texto":"listo","timeout_ms":100})),
        ("ui_texto",json!({})),
    ] { assert!(llamar(&data,name,args).unwrap()["ok"].as_bool().unwrap()); }
    assert_eq!(*registro.lock().unwrap(),vec![json!({"accion":"snapshot"}),json!({"accion":"click","ref":"e1"}),json!({"accion":"escribir","ref":"e2","texto":"hola","enviar":true}),json!({"accion":"tecla","tecla":"Control+N"}),json!({"accion":"esperar","texto":"listo","timeout_ms":100}),json!({"accion":"texto"})]);
    let auth=Arc::new(Mutex::new(Vec::new())); let mut cfg:Value=serde_json::from_slice(&fs::read(data.join("ui-bridge.json")).unwrap()).unwrap(); let port=puente_falso(&data,401,1,auth);
    cfg["puerto"]=json!(port); cfg["token"]=json!("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"); fs::write(data.join("ui-bridge.json"),cfg.to_string()).unwrap();
    assert!(llamar(&data,"ui_texto",json!({})).unwrap_err().contains("401"));
    let errors=Arc::new(Mutex::new(Vec::new())); puente_falso(&data,400,1,errors);
    let error=llamar(&data,"ui_click",json!({"ref":"e27"})).unwrap_err();
    assert!(error.contains("HTTP 400") && error.contains("referencia e27") && error.contains("ui_snapshot"),"{error}");
    fs::remove_file(data.join("ui-bridge.json")).unwrap();
    assert!(llamar(&data,"ui_texto",json!({})).unwrap_err().contains("ui-bridge.json"));
    assert!(llamar(&data,"ui_click",json!({"ref":"../../x"})).is_err());
    std::env::remove_var("CASTOR_MCP_PERMITIR_UI"); let _=fs::remove_dir_all(data);
}

#[test]
fn ui_escribir_valida_16000_bytes_utf8_antes_de_conectar() {
    let _guard = entorno();
    let data_sin_puente = std::env::temp_dir().join(format!("mcp-ui-{}", Uuid::new_v4()));

    std::env::set_var("CASTOR_MCP_PERMITIR_UI", "1");
    let mut texto = "á\"\n\0".repeat(3_200);
    assert_eq!(texto.len(), 16_000);
    let dentro_del_limite = llamar(&data_sin_puente, "ui_escribir", json!({"ref": "e1", "texto": texto}));

    texto.push('x');
    let fuera_del_limite = llamar(&data_sin_puente, "ui_escribir", json!({"ref": "e1", "texto": texto}));
    std::env::remove_var("CASTOR_MCP_PERMITIR_UI");

    assert!(dentro_del_limite.unwrap_err().contains("ui-bridge.json"));
    assert!(fuera_del_limite.unwrap_err().contains("16000 bytes UTF-8"));
}

#[test]
fn ui_mcp_usa_el_puente_del_padre_de_fiber_con_permiso() {
    let _guard = entorno();
    let raiz = std::env::temp_dir().join(format!("mcp-ui-{}", Uuid::new_v4()));
    let fiber = raiz.join("fiber");
    fs::create_dir_all(&fiber).unwrap();
    let registro = Arc::new(Mutex::new(Vec::new()));
    puente_falso(&raiz, 200, 1, registro.clone());

    std::env::remove_var("CASTOR_MCP_PERMITIR_UI");
    let error = llamar(&fiber, "ui_texto", json!({})).unwrap_err();
    assert!(error.contains("Acceso a UI denegado"), "{error}");
    assert!(registro.lock().unwrap().is_empty());

    std::env::set_var("CASTOR_MCP_PERMITIR_UI", "1");
    let respuesta = llamar(&fiber, "ui_texto", json!({})).unwrap();
    assert_eq!(respuesta["texto"], "visible");
    assert_eq!(*registro.lock().unwrap(), vec![json!({"accion":"texto"})]);
    std::env::remove_var("CASTOR_MCP_PERMITIR_UI");
    fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn ui_mcp_no_busca_en_el_padre_de_una_carpeta_distinta_de_fiber() {
    let _guard = entorno();
    let raiz = std::env::temp_dir().join(format!("mcp-ui-{}", Uuid::new_v4()));
    let datos = raiz.join("datos");
    fs::create_dir_all(&datos).unwrap();
    let registro = Arc::new(Mutex::new(Vec::new()));
    puente_falso(&raiz, 200, 1, registro.clone());

    std::env::set_var("CASTOR_MCP_PERMITIR_UI", "1");
    let error = llamar(&datos, "ui_texto", json!({})).unwrap_err();
    assert!(error.contains("No se encontró el puente de UI"), "{error}");
    assert!(registro.lock().unwrap().is_empty());
    assert_eq!(llamar(&raiz, "ui_texto", json!({})).unwrap()["texto"], "visible");
    std::env::remove_var("CASTOR_MCP_PERMITIR_UI");
    fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn ui_mcp_prefiere_el_puente_local_y_devuelve_sus_errores() {
    let _guard = entorno();
    let raiz = std::env::temp_dir().join(format!("mcp-ui-{}", Uuid::new_v4()));
    let fiber = raiz.join("fiber");
    fs::create_dir_all(&fiber).unwrap();
    let padre = Arc::new(Mutex::new(Vec::new()));
    let local = Arc::new(Mutex::new(Vec::new()));
    puente_falso(&raiz, 200, 1, padre.clone());
    puente_falso(&fiber, 200, 1, local.clone());

    std::env::set_var("CASTOR_MCP_PERMITIR_UI", "1");
    assert_eq!(llamar(&fiber, "ui_texto", json!({})).unwrap()["texto"], "visible");
    assert_eq!(*local.lock().unwrap(), vec![json!({"accion":"texto"})]);

    let ruta = fiber.join("ui-bridge.json");
    for (contenido, esperado) in [
        ("{".to_owned(), "ui-bridge.json inválido"),
        (json!({"puerto":0}).to_string(), "Puerto inválido"),
        (json!({"puerto":1,"token":"corto"}).to_string(), "Token inválido"),
        (" ".repeat(4097), "supera 4096 bytes"),
    ] {
        fs::write(&ruta, contenido).unwrap();
        let error = llamar(&fiber, "ui_texto", json!({})).unwrap_err();
        assert!(error.contains(esperado), "{error}");
    }
    assert!(padre.lock().unwrap().is_empty());
    fs::remove_file(ruta).unwrap();
    assert_eq!(llamar(&fiber, "ui_texto", json!({})).unwrap()["texto"], "visible");
    assert_eq!(*padre.lock().unwrap(), vec![json!({"accion":"texto"})]);
    std::env::remove_var("CASTOR_MCP_PERMITIR_UI");
    fs::remove_dir_all(raiz).unwrap();
}

#[cfg(unix)]
#[test]
fn ui_mcp_rechaza_un_puente_simbolico_en_la_carpeta_padre() {
    let _guard = entorno();
    let raiz = std::env::temp_dir().join(format!("mcp-ui-{}", Uuid::new_v4()));
    let fiber = raiz.join("fiber");
    let destino = raiz.join("destino");
    fs::create_dir_all(&fiber).unwrap();
    fs::create_dir_all(&destino).unwrap();
    let registro = Arc::new(Mutex::new(Vec::new()));
    puente_falso(&destino, 200, 1, registro.clone());
    std::os::unix::fs::symlink(destino.join("ui-bridge.json"), raiz.join("ui-bridge.json")).unwrap();

    std::env::set_var("CASTOR_MCP_PERMITIR_UI", "1");
    let error = llamar(&fiber, "ui_texto", json!({})).unwrap_err();
    assert!(error.contains("enlace simbólico"), "{error}");
    assert!(registro.lock().unwrap().is_empty());
    assert_eq!(llamar(&destino, "ui_texto", json!({})).unwrap()["texto"], "visible");
    std::env::remove_var("CASTOR_MCP_PERMITIR_UI");
    fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn ui_mcp_avisa_si_el_puerto_del_puente_esta_cerrado_y_conserva_el_archivo() {
    let _guard = entorno();
    let raiz = std::env::temp_dir().join(format!("mcp-ui-{}", Uuid::new_v4()));
    let fiber = raiz.join("fiber");
    fs::create_dir_all(&fiber).unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let puerto = listener.local_addr().unwrap().port();
    let ruta = raiz.join("ui-bridge.json");
    let config = json!({"puerto":puerto,"token":"0123456789abcdef0123456789abcdef"}).to_string();
    fs::write(&ruta, &config).unwrap();
    drop(listener);

    std::env::set_var("CASTOR_MCP_PERMITIR_UI", "1");
    let error = llamar(&fiber, "ui_texto", json!({})).unwrap_err();
    assert!(error.contains("sesión anterior"), "{error}");
    assert!(error.contains("versión de desarrollo de Quimera con CASTOR_UI_BRIDGE=1"), "{error}");
    assert_eq!(fs::read_to_string(ruta).unwrap(), config);
    std::env::remove_var("CASTOR_MCP_PERMITIR_UI");
    fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn ui_tecla_normaliza_alias_y_rechaza_combinaciones_invalidas() {
    for (input, expected) in [
        ("Control+n", "Control+n"), ("Ctrl+N", "Control+N"), ("Meta+k", "Meta+k"),
        ("Cmd+K", "Meta+K"), ("⌘K", "Meta+K"), ("Shift+Tab", "Shift+Tab"),
        ("Alt+ArrowLeft", "Alt+ArrowLeft"), ("ESC", "Escape"), ("Shift+Meta+j", "Meta+Shift+j"),
        ("Return", "Enter"), ("Del", "Delete"), ("Space", " "), (" ", " "),
        ("Meta+Space", "Meta+ "), ("Meta+ ", "Meta+ "), ("  Escape  ", "Escape"),
    ] { assert_eq!(super::ui::normaliza_tecla(input).as_deref(), Some(expected), "{input}"); }
    for input in ["", "   ", "Control+", "Control+Control+n", "Ctrl+Meta+Shift+Alt+Control+F1", "alert(1)", "F13", "Control+Control"] {
        assert!(super::ui::normaliza_tecla(input).is_none(), "{input}");
    }
}

#[test]
fn mcp_compila_el_plan_revisado_y_rechaza_el_atajo_de_una_tarea() {
    let mut entrada = solicitud_repo(Path::new("/tmp"));
    assert!(compilar_plan_creacion(entrada.clone()).is_err());
    entrada["plan_confirmado"] = json!(true);
    entrada["pedido_aceptado"] = json!("Añadir estado en la API existente");
    entrada["fases"] = json!([{
        "id":"api", "titulo":"API", "area":"backend", "detalle":"Estado",
        "objetivo":"Exponer el estado", "archivos":["src/a.rs"], "pasos":["Añadir ruta"],
        "criterios":["Devuelve 200"], "pruebas":["Comprobar respuesta"], "endpoints":["/api/salud"]
    }]);
    assert!(compilar_plan_creacion(entrada.clone()).unwrap_err().contains("justificación"));
    entrada["fases"][0]["motivo_fase_unica"] = json!("Cambio de una línea en una ruta existente");
    let plan = compilar_plan_creacion(entrada).unwrap();
    assert_eq!(plan["tareas"][0]["id"], "fase-1");
    assert_eq!(plan["tareas"][0]["variantes"][0]["manifiesto"]["datos_proyecto"]["plan_fase"]["area"], "backend");
}

fn solicitud_repo(repo: &Path) -> Value {
    let manifiesto = ManifiestoMision { turno: Default::default(),
        schema: MISSION_SCHEMA.into(),
        name: None,
        project: crate::mission::ProyectoManifiesto {
            id: "p".into(),
            repo: repo.to_string_lossy().into_owned(),
            base_commit: crate::safe_git::head_sha(repo).unwrap_or_else(|_| "0123456789abcdef0123456789abcdef01234567".into()),
            test_command: Some("true".into()),
        },
        objective: "prueba".into(),
        plantilla: None,
        datos_proyecto: None,
        assignments: vec![AsignacionMision {
            id: "a".into(),
            agent: "codex".into(),
            write_scope: vec!["src/a.rs".into()],
            config: None,
        }],
        authorized_files: vec!["src/a.rs".into()],
        budget: Some(PresupuestoManifiesto {
            max_provider_invocations: 1,
            max_repairs: Some(0),
            timeout_per_invocation_ms: None, silence_timeout_ms: None,
        }),
        supervisor: None,
        auditor: None,
        supervisor_config: None,
        auditor_config: None,
    };
    json!({"solicitud_id":Uuid::new_v4().to_string(),"titulo":"test","tareas":[{"id":"principal","criterio":"cambio","variantes":[{"agente":"codex","manifiesto":manifiesto}]}]})
}

#[test]
fn protocolo_y_errores() {
    let d = std::env::temp_dir();
    assert_eq!(
        procesar(
            &d,
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#
        )["result"]["protocolVersion"],
        "2025-06-18"
    );
    let listado=procesar(&d, r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#)["result"]["tools"].clone();
    assert!(listado.is_array());
    for name in ["ui_snapshot","ui_click","ui_escribir","ui_tecla","ui_esperar","ui_texto"] {
        assert!(listado.as_array().unwrap().iter().any(|tool|tool["name"]==name),"falta {name} en tools/list");
    }
    let escribir = listado.as_array().unwrap().iter().find(|tool| tool["name"] == "ui_escribir").unwrap();
    assert_eq!(escribir["inputSchema"]["properties"]["texto"]["maxLength"], 16_000);
    assert_eq!(
        procesar(&d, r#"{"id":3,"method":"nope"}"#)["error"]["code"],
        -32601
    );
    assert_eq!(procesar(&d, "{")["error"]["code"], -32700);
    assert_eq!(
        procesar(&d, &" ".repeat(LIMITE + 1))["error"]["code"],
        -32600
    );
    assert!(llamar(&d, "fase_resultado", json!({"run_id":"../../escape"})).is_err());
}

#[test]
fn modo_real_sin_permiso_baja_a_fail_closed_y_avisa() {
    let _guard = entorno();
    std::env::set_var("CASTOR_MCP_EJECUTOR", "real");
    std::env::remove_var("CASTOR_MCP_PERMITIR_ESCRITURA");
    let data = std::env::temp_dir();
    assert!(
        procesar(&data, r#"{"id":1,"method":"initialize"}"#)["result"]["_meta"]["warning"]
            .as_str()
            .unwrap()
            .contains("fail_closed")
    );
    assert!(
        procesar(&data, r#"{"id":2,"method":"tools/list"}"#)["result"]["_meta"]["warning"]
            .as_str()
            .unwrap()
            .contains("fail_closed")
    );
    std::env::remove_var("CASTOR_MCP_EJECUTOR");
}

#[test]
fn repo_real_exige_ruta_permitida_exacta_y_resuelta() {
    let _guard = entorno();
    let root = std::env::temp_dir().join(format!("mcp-repos-{}", Uuid::new_v4()));
    let repo = root.join("repo");
    let externo = root.join("otro");
    fs::create_dir_all(&repo).unwrap();
    fs::create_dir_all(&externo).unwrap();
    std::env::set_var(
        "CASTOR_MCP_REPOS_PERMITIDOS",
        repo.to_string_lossy().as_ref(),
    );
    assert!(validar_repo_nuevo(&solicitud_repo(&repo)).is_ok());
    assert!(validar_repo_nuevo(&solicitud_repo(&externo)).is_err());
    let subrepo = repo.join("subrepo");
    fs::create_dir_all(&subrepo).unwrap();
    assert!(validar_repo_nuevo(&solicitud_repo(&subrepo)).is_ok());
    let traversal = repo.join("..").join("otro");
    assert!(validar_repo_nuevo(&solicitud_repo(&traversal)).is_err());
    #[cfg(unix)]
    {
        let enlace = root.join("enlace");
        std::os::unix::fs::symlink(&externo, &enlace).unwrap();
        assert!(validar_repo_nuevo(&solicitud_repo(&enlace)).is_err());
    }
    std::env::remove_var("CASTOR_MCP_REPOS_PERMITIDOS");
    assert!(validar_repo_nuevo(&solicitud_repo(&repo)).is_err());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn objetivo_esperar_devuelve_estado_actual_y_valida_timeout() {
    let dir = std::env::temp_dir().join(format!("mcp-esperar-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let id = Uuid::new_v4().to_string();
    let manifiesto = json!({"schema":MISSION_SCHEMA,"project":{"id":"p","repo":"/tmp/repo","base_commit":"0123456789abcdef0123456789abcdef01234567","test_command":"true"},"objective":"test","assignments":[{"id":"a","agent":"codex","write_scope":["src/a.rs"]}],"authorized_files":["src/a.rs"],"budget":{"max_provider_invocations":1,"max_repairs":0}});
    let entrada: crate::objetivos::NuevoObjetivo = serde_json::from_value(json!({"solicitud_id":id,"titulo":"espera","tareas":[{"id":"principal","criterio":"test","variantes":[{"agente":"codex","manifiesto":manifiesto}]}]})).unwrap();
    StorePorOperacion::nuevo(dir.clone())
        .crear(&entrada.construir())
        .unwrap();
    let estado = llamar(&dir, "objetivo_esperar", json!({"id":id,"timeout_s":1})).unwrap();
    assert_eq!(estado["estado"], "pausado");
    assert!(llamar(&dir, "objetivo_esperar", json!({"id":id,"timeout_s":0})).is_err());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn objetivo_esperar_sondea_estado_persistido_sin_worker() {
    let dir=std::env::temp_dir().join(format!("mcp-poll-{}",Uuid::new_v4())); fs::create_dir_all(&dir).unwrap();
    let repo=std::env::current_dir().unwrap(); let id=crear_objetivo(&dir,&repo);
    let d=dir.clone(); let oid=id.clone();
    let cambio=thread::spawn(move || { thread::sleep(Duration::from_millis(120)); let mut s=StorePorOperacion::nuevo(d); s.cambiar(&oid,"prueba",&mut |o| {o.avisos.push("avance persistido".into());Ok(())}).unwrap(); });
    let resultado=llamar(&dir,"objetivo_esperar",json!({"id":id,"timeout_s":2})).unwrap();
    cambio.join().unwrap(); assert!(resultado["avisos"].as_array().unwrap().iter().any(|x|x=="avance persistido"));
    let _=fs::remove_dir_all(dir);
}

struct EjecutorSimulado { cancelar: Option<Arc<Mutex<Option<Arc<AtomicBool>>>>> }
impl EjecutorMision for EjecutorSimulado {
    fn ejecutar(&self, run_id: &str, project_id: &str, objective: &str, cancelado: &Arc<AtomicBool>) -> Result<crate::evidence::EvidenciaCorrida, String> {
        if let Some(slot) = &self.cancelar { *slot.lock().unwrap() = Some(cancelado.clone()); }
        for _ in 0..200 {
            if cancelado.load(Ordering::SeqCst) { return Err("RUN_CANCELLED".into()); }
            thread::sleep(Duration::from_millis(5));
        }
        Ok(crate::evidence::EvidenciaCorrida { file_diffs:vec![], before_capture_id:None, after_capture_id:None, run_id:run_id.into(), project_id:project_id.into(), mode:"mission".into(), status:"VERIFIED".into(), objective:objective.into(), changed_files:vec![], provider_invocations:0, receipts:vec![], audit_verdict:Some("PASS".into()), reason:None, error:None, extra:json!({}) })
    }
}

fn crear_objetivo(dir: &Path, repo: &Path) -> String {
    let args=solicitud_repo(repo);
    let solicitud: crate::objetivos::NuevoObjetivo=serde_json::from_value(args).unwrap();
    let id=solicitud.solicitud_id.clone();
    StorePorOperacion::nuevo(dir.to_path_buf()).crear(&solicitud.construir()).unwrap(); id
}

#[test]
fn servidor_inyecta_ejecutor_y_unifica_doble_continuar() {
    let _guard=entorno();
    std::env::set_var("CASTOR_MCP_PERMITIR_ESCRITURA","1");
    std::env::set_var("CASTOR_MCP_EJECUTOR","real");
    let dir=std::env::temp_dir().join(format!("mcp-inyectado-{}",Uuid::new_v4())); fs::create_dir_all(&dir).unwrap();
    let repo=std::env::current_dir().unwrap(); std::env::set_var("CASTOR_MCP_REPOS_PERMITIDOS", &repo); let id=crear_objetivo(&dir,&repo);
    let servidor=ServidorMcp::nuevo(Arc::new(EjecutorSimulado{cancelar:None}));
    let args=json!({"id":id,"confirmado":true});
    llamar_con_servidor(&dir,"objetivo_continuar",args.clone(),None,&servidor).unwrap();
    llamar_con_servidor(&dir,"objetivo_continuar",args,None,&servidor).unwrap();
    let estado=llamar_con_servidor(&dir,"objetivo_esperar",json!({"id":id,"timeout_s":2}),None,&servidor).unwrap();
    assert!(matches!(estado["tareas"][0]["estado"].as_str(),Some("en_curso"|"verificada")));
    assert_eq!(servidor.trabajadores.lock().unwrap().len(),1);
    while !servidor.trabajadores.lock().unwrap().is_empty(){thread::sleep(Duration::from_millis(10));}
    let estado=llamar_con_servidor(&dir,"objetivo_estado",json!({"id":id}),None,&servidor).unwrap();
    assert_eq!(estado["tareas"][0]["estado"],"verificada");
    servidor.activos.cerrar();
    while !servidor.trabajadores.lock().unwrap().is_empty(){thread::sleep(Duration::from_millis(10));}
    std::env::remove_var("CASTOR_MCP_PERMITIR_ESCRITURA"); std::env::remove_var("CASTOR_MCP_EJECUTOR"); std::env::remove_var("CASTOR_MCP_REPOS_PERMITIDOS"); let _=fs::remove_dir_all(dir);
}

#[test]
fn cancelar_mision_activa_llega_al_ejecutor_inyectado() {
    for accion in ["objetivo_cancelar", "objetivo_pausar"] {
    let _guard=entorno(); std::env::set_var("CASTOR_MCP_PERMITIR_ESCRITURA","1"); std::env::set_var("CASTOR_MCP_EJECUTOR","real");
    let dir=std::env::temp_dir().join(format!("mcp-cancel-{}",Uuid::new_v4())); fs::create_dir_all(&dir).unwrap();
    let repo=std::env::current_dir().unwrap(); std::env::set_var("CASTOR_MCP_REPOS_PERMITIDOS", &repo); let id=crear_objetivo(&dir,&repo); let slot=Arc::new(Mutex::new(None));
    let servidor=ServidorMcp::nuevo(Arc::new(EjecutorSimulado{cancelar:Some(slot.clone())}));
    llamar_con_servidor(&dir,"objetivo_continuar",json!({"id":id,"confirmado":true}),None,&servidor).unwrap();
    for _ in 0..100 { if slot.lock().unwrap().is_some(){break} thread::sleep(Duration::from_millis(10)); }
    llamar_con_servidor(&dir,accion,json!({"id":id}),None,&servidor).unwrap();
    assert!(slot.lock().unwrap().as_ref().unwrap().load(Ordering::SeqCst));
    assert!(StorePorOperacion::nuevo(dir.clone()).obtener(&id).unwrap().pausado);
    servidor.activos.cerrar(); while !servidor.trabajadores.lock().unwrap().is_empty(){thread::sleep(Duration::from_millis(10));}
    std::env::remove_var("CASTOR_MCP_PERMITIR_ESCRITURA"); std::env::remove_var("CASTOR_MCP_EJECUTOR"); std::env::remove_var("CASTOR_MCP_REPOS_PERMITIDOS"); let _=fs::remove_dir_all(dir);
    }
}

#[cfg(unix)]
#[test]
fn senales_sigterm_y_sigint_cierran_stdio() {
    use std::process::{Command,Stdio};
    let exe=std::env::current_exe().unwrap();
    for signal in [libc::SIGTERM,libc::SIGINT] {
        let ready=std::env::temp_dir().join(format!("mcp-signal-{}",Uuid::new_v4()));
        let mut child=Command::new(&exe).arg("--nocapture").arg("signal_child_stdio").env("CASTOR_DATA_DIR",std::env::temp_dir()).env("CASTOR_MCP_SIGNAL_CHILD",&ready).stdin(Stdio::piped()).stdout(Stdio::null()).spawn().unwrap();
        for _ in 0..200 { if ready.exists(){break} thread::sleep(Duration::from_millis(10)); }
        assert!(ready.exists());
        unsafe { libc::kill(child.id() as i32,signal); }
        assert!(child.wait().unwrap().success());
        let _=fs::remove_file(ready);
    }
}

#[test]
fn signal_child_stdio() { if let Some(ready)=std::env::var_os("CASTOR_MCP_SIGNAL_CHILD") { let ready=PathBuf::from(ready); thread::spawn(move || { thread::sleep(Duration::from_millis(150)); let _=fs::write(ready,b"ready"); }); let _=ejecutar_stdio(); } }

#[test]
fn captura_valida_destino_parametros_y_permiso() {
    let _guard = entorno();
    let data = std::env::temp_dir().join(format!("mcp-captura-{}", Uuid::new_v4()));
    std::env::remove_var("CASTOR_MCP_PERMITIR_CAPTURA");
    let args = json!({"objetivo":{"tipo":"ventana","app":"Quimera"}});
    assert!(capturar(&data, &args).unwrap_err().contains("CASTOR_MCP_PERMITIR_CAPTURA=1"));
    std::env::set_var("CASTOR_MCP_PERMITIR_CAPTURA", "1");
    for url in ["http://localhost:5173/", "https://127.0.0.1:8443/", "http://[::1]:5173/",
        "http://example.com/", "http://localhost.example.com/", "http://[::1]evil/",
        "file:///etc/passwd", "data:text/html,x", "javascript:alert(1)"] {
        assert!(capturar(&data, &json!({"objetivo":{"tipo":"url","url":url}}))
            .unwrap_err().contains("deshabilitada"));
    }
    assert!(capturar(&data, &json!({"objetivo":{"tipo":"ventana","app":"Terminal"}}))
        .unwrap_err().contains("Solo se permite"));
    assert!(capturar(&data, &json!({"objetivo":{"tipo":"ventana","app":"Quimera"},"espera_ms":10001})).is_err());
    assert!(llamar(&data, "captura_pantalla", json!({"objetivo":{"tipo":"ventana","app":"Quimera"},"etiqueta":"Bad label"})).is_err());
    assert!(!data.exists(), "un destino rechazado no debe crear archivos ni iniciar procesos");
    std::env::remove_var("CASTOR_MCP_PERMITIR_CAPTURA");
}

/// Escribe su archivo en el worktree recibido y espera a que haya dos fases a la vez; la de
/// `src/a.rs` además espera a que la cancelen.
#[derive(Default)]
struct EjecutorParalelo { activas: std::sync::atomic::AtomicUsize }
impl EjecutorMision for EjecutorParalelo {
    fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<crate::evidence::EvidenciaCorrida, String> {
        Err("sin manifiesto".into())
    }
    fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, cancelado: &Arc<AtomicBool>) -> Result<crate::evidence::EvidenciaCorrida, String> {
        let archivo = m.authorized_files[0].clone();
        let destino = Path::new(&m.project.repo).join(&archivo);
        fs::create_dir_all(destino.parent().unwrap()).unwrap();
        fs::write(destino, "listo\n").unwrap();
        self.activas.fetch_add(1, Ordering::SeqCst);
        let fin = std::time::Instant::now() + Duration::from_secs(10);
        while std::time::Instant::now() < fin && !cancelado.load(Ordering::SeqCst)
            && (archivo == "src/a.rs" || self.activas.load(Ordering::SeqCst) < 2)
        {
            thread::sleep(Duration::from_millis(10));
        }
        if cancelado.load(Ordering::SeqCst) { return Err("RUN_CANCELLED".into()); }
        if self.activas.load(Ordering::SeqCst) < 2 { return Err("la fase corrió sola".into()); }
        Ok(crate::evidence::EvidenciaCorrida { file_diffs:vec![], before_capture_id:None, after_capture_id:None, run_id:run.into(), project_id:m.project.id.clone(), mode:"mission".into(), status:"VERIFIED".into(), objective:m.objective.clone(), changed_files:vec![archivo], provider_invocations:0, receipts:vec![], audit_verdict:Some("PASS".into()), reason:None, error:None, extra:json!({}) })
    }
}

#[test]
fn mcp_corre_fases_a_la_vez_cancela_una_e_integra_la_otra() {
    let _guard = entorno();
    std::env::set_var("CASTOR_MCP_PERMITIR_ESCRITURA", "1");
    std::env::set_var("CASTOR_MCP_EJECUTOR", "real");
    let raiz = std::env::temp_dir().join(format!("mcp-fases-{}", Uuid::new_v4()));
    let (data, repo) = (raiz.join("data"), raiz.join("repo"));
    crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
    fs::create_dir_all(&data).unwrap();
    std::env::set_var("CASTOR_MCP_REPOS_PERMITIDOS", &repo);
    fs::write(data.join("concurrencia_fases.json"), "2").unwrap();
    let tarea = |id: &str| {
        let mut t = solicitud_repo(&repo)["tareas"][0].clone();
        let archivo = format!("src/{id}.rs");
        t["id"] = json!(id);
        t["variantes"][0]["manifiesto"]["assignments"][0]["write_scope"] = json!([archivo]);
        t["variantes"][0]["manifiesto"]["authorized_files"] = json!([archivo]);
        t
    };
    let mut pedido = solicitud_repo(&repo);
    pedido["politica"] = json!({"modo":"semiautonomo","intentos_por_agente":2,"intentos_totales":2,"sustituciones":0,"estancamiento":2,"concurrencia_maxima_fases":2});
    pedido["tareas"] = json!([tarea("a"), tarea("b")]);
    let solicitud: crate::objetivos::NuevoObjetivo = serde_json::from_value(pedido).unwrap();
    let id = solicitud.solicitud_id.clone();
    StorePorOperacion::nuevo(data.clone()).crear(&solicitud.construir()).unwrap();
    let ejecutor = Arc::new(EjecutorParalelo::default());
    let servidor = ServidorMcp::nuevo(ejecutor.clone());
    let mcp = |nombre: &str, args: Value| llamar_con_servidor(&data, nombre, args, None, &servidor);

    mcp("objetivo_continuar", json!({"id":id,"confirmado":true})).unwrap();
    for _ in 0..500 { if ejecutor.activas.load(Ordering::SeqCst) == 2 { break; } thread::sleep(Duration::from_millis(10)); }
    assert_eq!(ejecutor.activas.load(Ordering::SeqCst), 2, "el límite guardado permite dos fases");
    assert_eq!(mcp("fase_cancelar", json!({"id":id,"tarea":"a"})).unwrap()["cancelada"], true);
    for _ in 0..500 { if servidor.trabajadores.lock().unwrap().is_empty() { break; } thread::sleep(Duration::from_millis(10)); }

    let estado = mcp("objetivo_estado", json!({"id":id})).unwrap();
    assert_eq!(estado["tareas"][0]["estado"], "esperando_aprobacion");
    assert_eq!(estado["tareas"][1]["estado"], "verificada", "{estado}");
    assert!(estado["tareas"][1]["rama_fase"].as_str().unwrap().starts_with("castor/fase/"));
    mcp("integracion_confirmar", json!({"id":id,"tarea":"b"})).unwrap();
    let estado = mcp("objetivo_estado", json!({"id":id})).unwrap();
    assert!(estado["tareas"][1]["integrada_en"].is_string());
    assert!(repo.join("src/b.rs").exists() && !repo.join("src/a.rs").exists());
    assert!(mcp("fase_cancelar", json!({"id":id,"tarea":"b"})).is_err());

    std::env::remove_var("CASTOR_MCP_PERMITIR_ESCRITURA");
    std::env::remove_var("CASTOR_MCP_EJECUTOR");
    std::env::remove_var("CASTOR_MCP_REPOS_PERMITIDOS");
    let _ = fs::remove_dir_all(raiz);
}
#[test]
fn lectura_del_store_supera_limite_de_mensajes_y_recoge_hilos() {
    let dir = std::env::temp_dir().join(format!("mcp-grande-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let doc = json!({"esquema":crate::objetivos_store::ESQUEMA_OBJETIVOS_JSON, "version":1, "objetivos":[], "relleno":"x".repeat(LIMITE)});
    fs::write(dir.join("objetivos.json"), doc.to_string()).unwrap();
    assert!(leer_objetivos(&dir).unwrap().is_empty());
    let hilo = thread::spawn(|| {});
    while !hilo.is_finished() { thread::yield_now(); }
    let solicitudes = Mutex::new(vec![hilo]);
    recoger_solicitudes(&solicitudes);
    assert!(solicitudes.lock().unwrap().is_empty());
    fs::remove_dir_all(dir).unwrap();
}
