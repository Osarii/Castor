use serde_json::{Value, json};
use servidor_rs::{Servidor, servir};

async fn iniciar() -> (String, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let servidor = Servidor::abrir(&dir.path().join("castor.db")).unwrap();
    let token = "token-de-prueba".to_string();
    servidor.crear_cuenta("cuenta", &token).unwrap();
    let escucha = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", escucha.local_addr().unwrap());
    tokio::spawn(async move {
        servir(escucha, servidor).await.unwrap();
    });
    (url, token, dir)
}

#[tokio::test]
async fn sesion_aceptada_crea_proyecto() {
    let (url, token, _dir) = iniciar().await;
    let cliente = reqwest::Client::new();
    let sesion: Value = serde_json::from_str(include_str!("sesion.json")).unwrap();
    let respuesta = cliente
        .post(format!("{url}/sesiones"))
        .bearer_auth(&token)
        .json(&sesion)
        .send()
        .await
        .unwrap();
    assert_eq!(respuesta.status(), 201);
    assert_eq!(respuesta.json::<Value>().await.unwrap()["hallazgos"], 7);
    let id = sesion["id"].as_str().unwrap();
    let respuesta = cliente
        .post(format!("{url}/sesiones/{id}/aceptar"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(respuesta.status(), 200);
    let listado: Value = cliente
        .get(format!("{url}/proyectos"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(listado["proyectos"][0]["nombre"], "Panadería La Espiga");
    assert_eq!(listado["proyectos"][0]["sesion_id"], id);
}

#[tokio::test]
async fn proyecto_directo_persiste_y_exige_cuenta() {
    let (url, token, _dir) = iniciar().await;
    let cliente = reqwest::Client::new();
    let cuerpo = json!({"nombre":"Panadería D'Ávila","repo":"/codigo","base_commit":"abc123"});
    let respuesta = cliente
        .post(format!("{url}/proyectos"))
        .bearer_auth(&token)
        .json(&cuerpo)
        .send()
        .await
        .unwrap();
    assert_eq!(respuesta.status(), 201);
    let creado: Value = respuesta.json().await.unwrap();
    assert_eq!(creado["nombre"], cuerpo["nombre"]);
    assert_eq!(creado["repo"], "/codigo");
    let id = creado["id"].as_str().unwrap();
    let obtenido: Value = cliente
        .get(format!("{url}/proyectos/{id}"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(obtenido, creado);
    assert_eq!(
        cliente
            .get(format!("{url}/proyectos/{id}"))
            .send()
            .await
            .unwrap()
            .status(),
        401
    );
    let borrar = |token: Option<&str>| {
        let r = cliente.delete(format!("{url}/proyectos/{id}"));
        match token { Some(t) => r.bearer_auth(t), None => r }
    };
    assert_eq!(borrar(None).send().await.unwrap().status(), 401);
    assert_eq!(borrar(Some(&token)).send().await.unwrap().status(), 200);
    assert_eq!(cliente.get(format!("{url}/proyectos/{id}")).bearer_auth(&token).send().await.unwrap().status(), 404);
    assert_eq!(borrar(Some(&token)).send().await.unwrap().status(), 404);
}

#[tokio::test]
async fn api_nativa_rechaza_origen_de_navegador() {
    let (url, token, _dir) = iniciar().await;
    let cliente = reqwest::Client::new();
    let origen = "https://otro.example";
    let preflight = cliente
        .request(reqwest::Method::OPTIONS, format!("{url}/proyectos"))
        .header("Origin", origen)
        .header("Access-Control-Request-Method", "POST")
        .send()
        .await
        .unwrap();
    assert_eq!(preflight.status(), 403);
    assert!(!preflight.headers().contains_key("Access-Control-Allow-Origin"));

    let respuesta = cliente
        .post(format!("{url}/proyectos"))
        .header("Origin", origen)
        .bearer_auth(&token)
        .json(&json!({"nombre":"Proyecto de prueba"}))
        .send()
        .await
        .unwrap();
    assert_eq!(respuesta.status(), 403);
}

#[tokio::test]
async fn buscar_casos_responde_200_y_encuentra_sesiones_guardadas() {
    let (url, token, _dir) = iniciar().await;
    let cliente = reqwest::Client::new();

    // Sin datos: devuelve 200 con hay_caso = false y lista vacía (nunca 404).
    let vacio: Value = cliente
        .post(format!("{url}/search"))
        .bearer_auth(&token)
        .json(&json!({ "texto": "panadería", "k": 10 }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(vacio["hay_caso"], false);
    assert_eq!(vacio["casos"].as_array().unwrap().len(), 0);

    // Con una sesión guardada: encuentra coincidencias con el contrato esperado.
    let sesion: Value = serde_json::from_str(include_str!("sesion.json")).unwrap();
    let alta = cliente
        .post(format!("{url}/sesiones"))
        .bearer_auth(&token)
        .json(&sesion)
        .send()
        .await
        .unwrap();
    assert_eq!(alta.status(), 201);

    let respuesta = cliente
        .post(format!("{url}/search"))
        .bearer_auth(&token)
        .json(&json!({ "texto": "Panadería", "k": 5 }))
        .send()
        .await
        .unwrap();
    assert_eq!(respuesta.status(), 200);
    let cuerpo: Value = respuesta.json().await.unwrap();
    assert_eq!(cuerpo["hay_caso"], true);
    let casos = cuerpo["casos"].as_array().unwrap();
    assert!(!casos.is_empty());
    assert!(casos[0]["fingerprint"].as_str().is_some_and(|s| !s.is_empty()));
    assert!(casos[0]["similitud"].as_f64().is_some_and(|s| s > 0.0));
}

#[tokio::test]
async fn listar_sesiones_usa_resumen_precalculado_y_filtra_por_estado() {
    let (url, token, dir) = iniciar().await;
    let cliente = reqwest::Client::new();
    let sesion: Value = serde_json::from_str(include_str!("sesion.json")).unwrap();
    let id = sesion["id"].as_str().unwrap();

    let alta = cliente
        .post(format!("{url}/sesiones"))
        .bearer_auth(&token)
        .json(&sesion)
        .send()
        .await
        .unwrap();
    assert_eq!(alta.status(), 201);

    // Verifica WAL, índices y que listar_sesiones no depende de documento_json.
    {
        let db = rusqlite::Connection::open(dir.path().join("castor.db")).unwrap();
        let modo: String = db
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .unwrap();
        assert_eq!(modo.to_lowercase(), "wal");
        let idx_count: i64 = db
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='index' AND name IN ('idx_sesiones_usuario_estado_recibida','idx_sesiones_usuario_recibida','idx_proyectos_usuario_creado')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(idx_count, 3);
        // Corrompemos documento_json para comprobar que GET /sesiones no lo lee ni parsea.
        db.execute("UPDATE sesiones SET documento_json='NO_JSON' WHERE id=?1", [id])
            .unwrap();
    }

    let pendientes: Value = cliente
        .get(format!("{url}/sesiones?estado=pendiente"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(pendientes["sesiones"].as_array().unwrap().len(), 1);
    assert_eq!(pendientes["sesiones"][0]["id"], id);
    assert_eq!(pendientes["sesiones"][0]["estado"], "pendiente");
    assert_eq!(pendientes["sesiones"][0]["hallazgos"], 7);

    let aceptadas: Value = cliente
        .get(format!("{url}/sesiones?estado=aceptada"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(aceptadas["sesiones"].as_array().unwrap().len(), 0);
}
