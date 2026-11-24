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
