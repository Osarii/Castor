//! Exercise the real server and SQLite worker. Provider evidence is synthetic.
use fiber::objetivos::{EstadoTarea, NuevoObjetivo, UsoIntento};
use fiber::objetivos_store::ObjetivosStore;
use reqwest::blocking::Client;
use serde_json::{json, Value};
use std::{
    fs,
    io::{BufRead, BufReader},
    path::Path,
    process::{Child, Command, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};
use uuid::Uuid;

const TOKEN: &str = "integration-test-only-objective-token";

struct Servicio(Child);
impl Drop for Servicio {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn iniciar(data: &Path) -> (Servicio, String) {
    let mut proceso = Servicio(
        Command::new(env!("CARGO_BIN_EXE_weir-server"))
            .env("WEIR_LISTEN", "127.0.0.1:0")
            .env("WEIR_DATA_DIR", data)
            .env("WEIR_EJECUTOR", "real")
            .env("WEIR_USE_MOCK_BACKEND", "0")
            .env("WEIR_ALLOW_ANONYMOUS", "0")
            .env("WEIR_AUTH_TOKEN", TOKEN)
            .env_remove("WEIR_ALLOWED_EMAILS")
            .env_remove("WEIR_CLOUDFLARE_ACCESS_EMAIL")
            .env_remove("WEIR_EVIDENCE_DIR")
            .env("ORCHESTOR_CLAUDE_BIN", data.join("claude-no-disponible"))
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let stdout = proceso.0.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for linea in BufReader::new(stdout).lines().map_while(Result::ok) {
            if let Some(url) = linea.strip_prefix("[WEIR-SERVER] Escuchando en ") {
                let _ = tx.send(url.to_owned());
            }
        }
    });
    let url = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("El servidor no anunció su dirección");
    (proceso, url)
}

fn cliente() -> Client {
    Client::builder()
        .timeout(Duration::from_secs(10))
        .no_proxy()
        .build()
        .unwrap()
}

fn api(cliente: &Client, url: &str, accion: &str, datos: &Value) -> Value {
    let resp = cliente
        .post(format!("{url}/api/objetivos"))
        .bearer_auth(TOKEN)
        .json(&json!({"accion": accion, "datos": datos}))
        .send()
        .unwrap();
    let status = resp.status();
    let contenido: Value = resp.json().unwrap();
    assert!(status.is_success(), "{accion}: {status} {contenido}");
    contenido
}

fn entrada() -> NuevoObjetivo {
    let mut manifiesto: Value = serde_json::from_str(include_str!(
        "../../../evidence-mvp-real/E2E_MANIFEST_006.json"
    ))
    .unwrap();
    manifiesto["implementers"] = json!(["codex"]);
    manifiesto["assignments"] = json!([{
        "id":"principal","agent":"codex","write_scope":manifiesto["authorized_files"]
    }]);
    manifiesto["budget"]["max_repairs"] = json!(0);
    manifiesto["budget"]["expected_invocations"] = json!(3);
    manifiesto["budget"]["max_provider_invocations"] = json!(3);
    let mut alterno = manifiesto.clone();
    alterno["implementers"] = json!(["antigravity"]);
    alterno["assignments"][0]["agent"] = json!("antigravity");
    serde_json::from_value(json!({
        "solicitud_id": Uuid::new_v4(),
        "titulo": "Recuperación de servicio",
        "politica": {
            "modo":"autonomo_controlado","intentos_por_agente":3,"intentos_totales":6,
            "sustituciones":1,"estancamiento":3
        },
        "tareas": [
            {"id":"primera","criterio":"Pasar pruebas","variantes":[
                {"agente":"codex","manifiesto":manifiesto},
                {"agente":"antigravity","manifiesto":alterno}
            ]},
            {"id":"incierta","criterio":"Pasar pruebas","variantes":[
                {"agente":"codex","manifiesto":manifiesto}
            ]}
        ]
    }))
    .unwrap()
}

fn resultado_simulado(data: &Path, mision: &str, manifiesto: &Value) {
    let dir = data.join("objetivos-resultados");
    fs::create_dir_all(&dir).unwrap();
    let resultado = json!({
        "id":mision,"mode":"mission","supervisor_backend":"claude","implementers":["codex"],
        "project_id":manifiesto["project"]["id"], "project_name":"Prueba",
        "repo_path":"/tmp/proyecto","base_sha":manifiesto["project"]["base_commit"],
        "manifest":manifiesto,"max_repairs":0,"max_invocations":3,"invocation_timeout_ms":5000,
        "test_contract":fiber::contracts::default_test_contract(),
        "objective":manifiesto["objective"],"status":"FAILED",
        "created_at":"2026-11-20T00:00:00Z","started_at":"2026-11-20T00:00:00Z",
        "finished_at":"2026-11-20T00:00:01Z","runtime":{},"summary":{"reason":"TESTS_FAILED"},
        "receipts":[{
            "id":"r1","provider":"codex","role":"implementer","attempt":1,
            "executable":"codex","args":[],"cwd":"/tmp/proyecto",
            "started_at":"2026-11-20T00:00:00Z","finished_at":"2026-11-20T00:00:01Z",
            "duration_ms":1000,"timed_out":false,"cancelled":false,"termination":"CLEAN",
            "ok":false,"stdout_sha256":"","stderr_sha256":""
        }],
        "scope_reports":[],"candidates":[],"tests":[],"audits":[],"repairs":[],"events":[]
    });
    fs::write(dir.join(format!("{mision}.json")), resultado.to_string()).unwrap();
}

#[test]
fn servicio_reabre_resultado_y_cambia_de_agente_sin_duplicar_intentos() {
    let data = tempfile::tempdir().unwrap();
    let (servicio, url) = iniciar(data.path());
    let entrada = entrada().construir();
    let id = entrada.id.clone();

    // Create through the public endpoint and reconnect from a different client.
    {
        let cliente = cliente();
        let nuevo = json!({
            "solicitud_id":id,"titulo":entrada.titulo,"politica":entrada.politica,
            "tareas":entrada.tareas.iter().map(|t| &t.entrada).collect::<Vec<_>>()
        });
        assert_eq!(api(&cliente, &url, "crear", &nuevo)["id"], id);
    }
    // There is no HTTP client while the worker advances the deadline.
    let mut db = ObjetivosStore::abrir(data.path()).unwrap();
    db.cambiar(&id, "plazo_simulado", |o| {
        o.politica.vence_en = Some(chrono::Utc::now() + chrono::Duration::milliseconds(600));
        Ok(())
    })
    .unwrap();
    let limite = Instant::now() + Duration::from_secs(5);
    while !db.listar().unwrap()[0].vencido && Instant::now() < limite {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        db.listar().unwrap()[0].vencido,
        "El trabajador debe operar sin cliente"
    );
    drop(db);
    let desde_otro_cliente = api(&cliente(), &url, "listar", &json!({}));
    assert_eq!(desde_otro_cliente[0]["id"], id);
    assert_eq!(desde_otro_cliente[0]["vencido"], true);
    drop(servicio);

    // Reproduce a crash with one final result and one lost acknowledgement.
    // The worker is stopped while the test installs these synthetic records.
    let mut db = ObjetivosStore::abrir(data.path()).unwrap();
    let cerrada = Uuid::new_v4().to_string();
    let incierta = Uuid::new_v4().to_string();
    db.cambiar(&id, "reserva_simulada", |o| {
        for (i, mision) in [&cerrada, &incierta].into_iter().enumerate() {
            let t = &mut o.tareas[i];
            t.estado = EstadoTarea::Preparando;
            t.mision = Some(mision.clone());
            t.historial_misiones.push(mision.clone());
            t.uso_intentos.push(UsoIntento {
                mision: mision.clone(),
                agente: "codex".into(),
                reservadas: 3,
                reservadas_por_proveedor: [("claude".into(), 2), ("codex".into(), 1)].into(),
                uso_observado: None,
            });
            t.intentos = if i == 0 { 3 } else { 1 };
            t.intentos_agente = t.intentos;
        }
        o.invocaciones_reservadas = 12;
        o.politica.vence_en = None;
        o.vencido = false;
        Ok(())
    })
    .unwrap();
    drop(db);
    resultado_simulado(
        data.path(),
        &cerrada,
        &entrada.tareas[0].entrada.variantes[0].manifiesto,
    );

    for _ in 0..2 {
        let (_servicio, url) = iniciar(data.path());
        let cliente = cliente();
        let lista = api(&cliente, &url, "listar", &json!({}));
        let actual = &lista[0];
        assert_eq!(actual["invocaciones_reservadas"], 12);
        let tareas = actual["tareas"].as_array().unwrap();
        assert_eq!(tareas[0]["estado"], "PENDIENTE");
        assert_eq!(tareas[0]["variante"], 1);
        assert_eq!(tareas[0]["intentos"], 3);
        assert_eq!(tareas[0]["intentos_agente"], 0);
        assert_eq!(tareas[0]["historial_misiones"], json!([cerrada]));
        assert_eq!(tareas[0]["uso_intentos"][0]["reservadas"], 3);
        assert_eq!(
            tareas[0]["uso_intentos"][0]["reservadas_por_proveedor"]["claude"],
            2
        );
        assert_eq!(
            tareas[0]["uso_intentos"][0]["uso_observado"]["invocaciones_por_proveedor"]["codex"],
            1
        );
        assert_eq!(
            tareas[0]["uso_intentos"][0]["uso_observado"]["duracion_ms"],
            1000
        );
        assert_eq!(tareas[1]["estado"], "BLOQUEADA_RECUPERACION");
        assert_eq!(tareas[1]["intentos"], 1);
        assert_eq!(tareas[1]["historial_misiones"], json!([incierta]));
        let eventos = api(&cliente, &url, "eventos", &json!({"id":id}));
        assert_eq!(
            eventos
                .as_array()
                .unwrap()
                .iter()
                .filter(|evento| evento["tipo"] == "resultado_recuperado")
                .count(),
            1
        );
    }
}

#[test]
fn plantilla_crea_objetivo_nuevo_y_las_observaciones_quedan_en_el_original() {
    let data = tempfile::tempdir().unwrap();
    let (servicio, url) = iniciar(data.path());
    let cliente = cliente();
    let mut entrada = entrada();
    entrada.politica.vence_en = Some(chrono::Utc::now() + chrono::Duration::days(1));
    let id = entrada.solicitud_id.clone();
    api(
        &cliente,
        &url,
        "crear",
        &serde_json::to_value(entrada).unwrap(),
    );

    let host = api(&cliente, &url, "comprobar_plan_host", &json!({"id":id}));
    let claude = host["proveedores"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["proveedor"] == "claude")
        .unwrap();
    assert_eq!(claude["estado"], "no_instalado");

    api(
        &cliente,
        &url,
        "registrar_validacion_host",
        &json!({
            "id":id,
            "observacion":{"comprobacion":"recuperacion","aprobada":false,"notas":"Falta comprobar con proveedores"}
        }),
    );
    let plantilla = api(
        &cliente,
        &url,
        "guardar_plantilla",
        &json!({"id":id,"nombre":"Plan reutilizable"}),
    );
    drop(servicio);

    let (_servicio, url) = iniciar(data.path());
    let plantillas = api(&cliente, &url, "listar_plantillas", &json!({}));
    assert_eq!(plantillas, json!([plantilla]));
    let nueva = json!({"plantilla":plantilla["id"], "solicitud_id":Uuid::new_v4(), "titulo":"Otro objetivo"});
    let vista = api(&cliente, &url, "previsualizar_plantilla", &nueva);
    assert!(vista["politica"].get("vence_en").is_none());
    assert_eq!(
        api(&cliente, &url, "listar", &json!({}))
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let copia = api(&cliente, &url, "crear_desde_plantilla", &nueva);
    assert!(copia.get("observaciones_host").is_none());
    assert_eq!(copia["titulo"], "Otro objetivo");
    assert_eq!(copia["pausado"], true);
    assert_eq!(copia["invocaciones_reservadas"], 0);
    let lista = api(&cliente, &url, "listar", &json!({}));
    assert_eq!(lista[0]["observaciones_host"][0]["aprobada"], false);
    assert_eq!(lista[1]["id"], nueva["solicitud_id"]);
}
