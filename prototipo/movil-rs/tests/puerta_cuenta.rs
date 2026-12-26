use axum::routing::get;
use axum::{Json, Router};
use movil_rs::{Consulta, Futuro, Motor, Pedido, Puerta, Rechazo, Respuesta, SesionCuenta};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct MotorVacio;
impl Motor for MotorVacio {
    fn listar(&self) -> Futuro<Result<Value, String>> { Box::pin(async { Ok(json!([])) }) }
    fn detalle(&self, _: String) -> Futuro<Result<Option<Value>, String>> { Box::pin(async { Ok(None) }) }
    fn fase(&self, _: String, _: String) -> Futuro<Result<Option<Value>, String>> { Box::pin(async { Ok(None) }) }
    fn captura(&self, _: String, _: String, _: String) -> Futuro<Result<Option<Vec<u8>>, String>> { Box::pin(async { Ok(None) }) }
    fn actuar(&self, _: Pedido) -> Futuro<Result<(), Rechazo>> { Box::pin(async { Ok(()) }) }
    fn cuotas(&self) -> Futuro<Result<Value, String>> { Box::pin(async { Ok(json!([])) }) }
    fn preguntar(&self, _: Consulta) -> Futuro<Result<String, Rechazo>> { Box::pin(async { Ok("ok".into()) }) }
    fn responder(&self, _: Respuesta) -> Futuro<Result<(), Rechazo>> { Box::pin(async { Ok(()) }) }
}

async fn supabase_falso(respuesta: axum::http::StatusCode, cuerpo: Value) -> String {
    let app = Router::new().route("/auth/v1/user", get(move || {
        let c = cuerpo.clone();
        async move { (respuesta, Json(c)) }
    }));
    let o = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", o.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(o, app).await.unwrap() });
    url
}

async fn abrir(supa_url: &str) -> (tempfile::TempDir, Puerta, String, reqwest::Client) {
    let d = tempfile::tempdir().unwrap();
    let puerta = Puerta::nueva(&d.path().join("telefonos.json"), "Mac de prueba", Arc::new(MotorVacio)).unwrap();
    puerta.configurar_cuenta(Some(SesionCuenta {
        usuario_id: "user-1".into(),
        supabase_url: supa_url.into(),
        supabase_anon_key: "anon-falsa".into(),
    }));
    let o = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", o.local_addr().unwrap());
    let r = puerta.router();
    tokio::spawn(async move { axum::serve(o, r).await.unwrap() });
    let http = reqwest::Client::builder().no_proxy().build().unwrap();
    (d, puerta, url, http)
}

fn usuario_github(id: &str) -> Value {
    json!({ "id": id, "identities": [{ "provider": "github" }] })
}

#[tokio::test]
async fn mismo_usuario_con_github_vincula_directo_y_no_guarda_el_token() {
    let supa = supabase_falso(axum::http::StatusCode::OK, usuario_github("user-1")).await;
    let (d, puerta, url, http) = abrir(&supa).await;
    let avisos = Arc::new(Mutex::new(Vec::new()));
    let avisos_cb = avisos.clone();
    puerta.al_vincular_github(Arc::new(move |nombre| avisos_cb.lock().unwrap().push(nombre)));

    let token_supa = "secreto-supabase-muy-largo-12345";
    let resp = http.post(format!("{url}/v1/vincular-cuenta"))
        .json(&json!({ "token": token_supa, "nombre": "iPhone de Jared" }))
        .send().await.unwrap();
    assert_eq!(resp.status(), 200);
    let texto = resp.text().await.unwrap();
    assert!(!texto.contains(token_supa));
    let cuerpo: Value = serde_json::from_str(&texto).unwrap();
    let token_puerta = cuerpo["token"].as_str().unwrap();
    assert_eq!(token_puerta.len(), 64);

    let estado = http.get(format!("{url}/v1/estado")).bearer_auth(token_puerta).send().await.unwrap();
    assert_eq!(estado.status(), 200);

    let telefonos = puerta.estado().telefonos;
    assert_eq!(telefonos.len(), 1);
    assert_eq!(telefonos[0].origen.as_deref(), Some("github"));
    assert_eq!(*avisos.lock().unwrap(), vec!["iPhone de Jared".to_owned()]);

    let disco = std::fs::read_to_string(d.path().join("telefonos.json")).unwrap();
    assert!(!disco.contains(token_supa));
    assert!(!disco.contains(token_puerta));
}

#[tokio::test]
async fn rechaza_otro_usuario_sin_github_y_token_vencido() {
    let supa_otro = supabase_falso(axum::http::StatusCode::OK, usuario_github("user-2")).await;
    let (_d, _p, url, http) = abrir(&supa_otro).await;
    let r = http.post(format!("{url}/v1/vincular-cuenta")).json(&json!({ "token": "t", "nombre": "iPhone" })).send().await.unwrap();
    assert_eq!(r.status(), 403);

    let supa_sin = supabase_falso(axum::http::StatusCode::OK, json!({ "id": "user-1", "identities": [{ "provider": "email" }] })).await;
    let (_d2, _p2, url2, http2) = abrir(&supa_sin).await;
    let r2 = http2.post(format!("{url2}/v1/vincular-cuenta")).json(&json!({ "token": "t", "nombre": "iPhone" })).send().await.unwrap();
    assert_eq!(r2.status(), 403);

    let supa_venc = supabase_falso(axum::http::StatusCode::UNAUTHORIZED, json!({ "msg": "expired" })).await;
    let (_d3, _p3, url3, http3) = abrir(&supa_venc).await;
    let r3 = http3.post(format!("{url3}/v1/vincular-cuenta")).json(&json!({ "token": "t", "nombre": "iPhone" })).send().await.unwrap();
    assert_eq!(r3.status(), 401);
}

#[tokio::test]
async fn supabase_caido_sin_sesion_y_acceso_apagado_niegan_acceso() {
    let (_d, puerta, url, http) = abrir("http://127.0.0.1:9").await;
    let r = http.post(format!("{url}/v1/vincular-cuenta")).json(&json!({ "token": "t", "nombre": "iPhone" })).send().await.unwrap();
    assert_eq!(r.status(), 503);

    assert!(puerta.necesita_puerta());
    puerta.configurar_acceso_github(false).unwrap();
    assert!(!puerta.necesita_puerta());
    let r2 = http.post(format!("{url}/v1/vincular-cuenta")).json(&json!({ "token": "t", "nombre": "iPhone" })).send().await.unwrap();
    assert_eq!(r2.status(), 503);

    puerta.configurar_acceso_github(true).unwrap();
    puerta.configurar_cuenta(None);
    assert!(!puerta.necesita_puerta());
    let r3 = http.post(format!("{url}/v1/vincular-cuenta")).json(&json!({ "token": "t", "nombre": "iPhone" })).send().await.unwrap();
    assert_eq!(r3.status(), 503);
}

#[tokio::test]
async fn limite_de_intentos_y_tope_de_telefonos_y_json_viejo() {
    let supa = supabase_falso(axum::http::StatusCode::OK, usuario_github("user-1")).await;
    let (d, puerta, url, http) = abrir(&supa).await;

    for i in 0..5 {
        let r = http.post(format!("{url}/v1/vincular-cuenta")).json(&json!({ "token": "t", "nombre": format!("iPhone {i}") })).send().await.unwrap();
        assert_eq!(r.status(), 200);
    }
    let r6 = http.post(format!("{url}/v1/vincular-cuenta")).json(&json!({ "token": "t", "nombre": "iPhone 6" })).send().await.unwrap();
    assert_eq!(r6.status(), 429);

    // Tope de 10 teléfonos con archivo telefonos.json viejo (sin campo origen).
    let viejos: Vec<Value> = (0..10).map(|i| json!({
        "id": format!("id-{i}"),
        "nombre": format!("Viejo {i}"),
        "huella": "0".repeat(64),
        "vinculado_en": 1,
        "visto_en": 1
    })).collect();
    let ruta_vieja = d.path().join("viejos.json");
    std::fs::write(&ruta_vieja, serde_json::to_vec(&viejos).unwrap()).unwrap();
    let puerta_llena = Puerta::nueva(&ruta_vieja, "Mac", Arc::new(MotorVacio)).unwrap();
    puerta_llena.configurar_cuenta(Some(SesionCuenta {
        usuario_id: "user-1".into(),
        supabase_url: supa,
        supabase_anon_key: "anon".into(),
    }));
    let o = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url_llena = format!("http://{}", o.local_addr().unwrap());
    let router = puerta_llena.router();
    tokio::spawn(async move { axum::serve(o, router).await.unwrap() });
    let r11 = http.post(format!("{url_llena}/v1/vincular-cuenta")).json(&json!({ "token": "t", "nombre": "Once" })).send().await.unwrap();
    assert_eq!(r11.status(), 409);
    assert_eq!(puerta_llena.estado().telefonos.len(), 10);
    assert!(puerta.estado().telefonos.iter().all(|t| t.origen.as_deref() == Some("github")));
}

#[tokio::test]
async fn interruptor_sobrevive_a_reinicio() {
    let d = tempfile::tempdir().unwrap();
    let ruta = d.path().join("telefonos.json");
    let puerta = Puerta::nueva(&ruta, "Mac", Arc::new(MotorVacio)).unwrap();
    assert!(puerta.estado().acceso_github);
    puerta.configurar_acceso_github(false).unwrap();
    drop(puerta);

    let reabierta = Puerta::nueva(&ruta, "Mac", Arc::new(MotorVacio)).unwrap();
    assert!(!reabierta.estado().acceso_github);
}

#[tokio::test]
async fn archivo_danado_deja_acceso_apagado() {
    let d = tempfile::tempdir().unwrap();
    let ruta = d.path().join("telefonos.json");
    std::fs::write(d.path().join("acceso_github.json"), b"{no es json").unwrap();
    let puerta = Puerta::nueva(&ruta, "Mac", Arc::new(MotorVacio)).unwrap();
    assert!(!puerta.estado().acceso_github);
}

#[tokio::test]
async fn sesion_cerrada_durante_consulta_niega_acceso() {
    let (tx_inicio, rx_inicio) = tokio::sync::oneshot::channel::<()>();
    let (tx_seguir, rx_seguir) = tokio::sync::oneshot::channel::<()>();
    let inicio = Arc::new(Mutex::new(Some(tx_inicio)));
    let seguir = Arc::new(tokio::sync::Mutex::new(Some(rx_seguir)));

    let app = Router::new().route("/auth/v1/user", get(move || {
        let inicio = inicio.clone();
        let seguir = seguir.clone();
        async move {
            if let Some(tx) = inicio.lock().unwrap().take() { let _ = tx.send(()); }
            if let Some(rx) = seguir.lock().await.take() { let _ = rx.await; }
            (axum::http::StatusCode::OK, Json(usuario_github("user-1")))
        }
    }));
    let o = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let supa = format!("http://{}", o.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(o, app).await.unwrap() });

    let (_d, puerta, url, http) = abrir(&supa).await;
    let peticion = tokio::spawn({
        let http = http.clone();
        let url = url.clone();
        async move {
            http.post(format!("{url}/v1/vincular-cuenta"))
                .json(&json!({ "token": "t", "nombre": "iPhone" }))
                .send().await.unwrap()
        }
    });

    rx_inicio.await.unwrap();
    puerta.configurar_cuenta(None);
    let _ = tx_seguir.send(());

    let r = peticion.await.unwrap();
    assert_eq!(r.status(), 503);
    assert!(puerta.estado().telefonos.is_empty());
}

#[tokio::test]
async fn supabase_5xx_da_503() {
    let supa = supabase_falso(axum::http::StatusCode::INTERNAL_SERVER_ERROR, json!({ "error": "boom" })).await;
    let (_d, _p, url, http) = abrir(&supa).await;
    let r = http.post(format!("{url}/v1/vincular-cuenta"))
        .json(&json!({ "token": "t", "nombre": "iPhone" }))
        .send().await.unwrap();
    assert_eq!(r.status(), 503);
}
