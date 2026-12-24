use movil_rs::{Futuro, Motor, Pedido, Puerta, Rechazo, Respuesta};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Falso(Mutex<Vec<Pedido>>, Mutex<Vec<Respuesta>>);
impl Motor for Falso {
    fn listar(&self) -> Futuro<Result<Value, String>> { Box::pin(async { Ok(json!([{ "id": "a" }])) }) }
    fn detalle(&self, id: String) -> Futuro<Result<Option<Value>, String>> {
        Box::pin(async move { match id.as_str() { "a" => Ok(Some(json!({ "id": id }))), "roto" => Err("/ruta/privada".into()), _ => Ok(None) } })
    }
    fn actuar(&self, p: Pedido) -> Futuro<Result<(), Rechazo>> {
        self.0.lock().unwrap().push(p.clone());
        Box::pin(async move { if p.accion == "pausar" { Ok(()) } else { Err(Rechazo::NoDisponible("Ya cambió.".into())) } })
    }
    fn responder(&self, r: Respuesta) -> Futuro<Result<(), Rechazo>> {
        self.1.lock().unwrap().push(r.clone());
        Box::pin(async move { if r.mision == "vigente" { Ok(()) } else { Err(Rechazo::NoDisponible("Ya cambió.".into())) } })
    }
}

struct Banco { _d: tempfile::TempDir, puerta: Puerta, motor: Arc<Falso>, url: String, http: reqwest::Client }

async fn banco() -> Banco {
    let d = tempfile::tempdir().unwrap();
    let motor = Arc::new(Falso::default());
    let puerta = Puerta::nueva(&d.path().join("t.json"), "Mac de prueba", motor.clone()).unwrap();
    let o = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", o.local_addr().unwrap());
    let r = puerta.router();
    tokio::spawn(async move { axum::serve(o, r).await.unwrap() });
    Banco { _d: d, puerta, motor, url, http: reqwest::Client::builder().no_proxy().build().unwrap() }
}

impl Banco {
    fn codigo(&self) -> String {
        let carga = self.puerta.crear_codigo_para("100.111.187.113".parse().unwrap());
        assert!(carga.len() <= 53, "no cabe en el QR local: {carga}");
        carga.strip_prefix("quimera:100.111.187.113:8790#").unwrap().into()
    }
    async fn vincular(&self) -> String {
        let codigo = self.codigo();
        let r: Value = self.http.post(format!("{}/v1/vincular", self.url)).json(&json!({ "codigo": codigo, "nombre": "iPhone" })).send().await.unwrap().json().await.unwrap();
        let s = self.puerta.estado().solicitud.unwrap();
        assert_eq!(r["comprobacion"], s.comprobacion);
        assert_eq!(r["equipo"], "Mac de prueba");
        r["token"].as_str().unwrap().into()
    }
    async fn pedir(&self, ruta: &str, token: &str) -> (u16, Value) {
        let r = self.http.get(format!("{}{ruta}", self.url)).bearer_auth(token).send().await.unwrap();
        assert_eq!(r.headers()["cache-control"], "no-store");
        (r.status().as_u16(), r.json().await.unwrap())
    }
    async fn actuar(&self, token: &str, cuerpo: Value) -> u16 { self.enviar("acciones", token, cuerpo).await }
    async fn enviar(&self, ruta: &str, token: &str, cuerpo: Value) -> u16 {
        self.http.post(format!("{}/v1/proyectos/a/{ruta}", self.url)).bearer_auth(token).json(&cuerpo).send().await.unwrap().status().as_u16()
    }
}

#[tokio::test]
async fn un_telefono_solo_entra_tras_aprobarlo_y_pierde_acceso_al_quitarlo() {
    let b = banco().await;
    assert_eq!(b.pedir("/v1/proyectos", &"0".repeat(64)).await.0, 401);
    let token = b.vincular().await;
    let (estado, cuerpo) = b.pedir("/v1/proyectos", &token).await;
    assert_eq!((estado, cuerpo["error"].as_str()), (403, Some("pendiente")));
    assert_eq!(b.actuar(&token, json!({ "accion": "pausar", "confirmado": true })).await, 403);
    let id = b.puerta.estado().solicitud.unwrap().id;
    b.puerta.aprobar(&id).unwrap();
    assert_eq!(b.pedir("/v1/proyectos", &token).await, (200, json!({ "equipo": "Mac de prueba", "proyectos": [{ "id": "a" }] })));
    b.puerta.quitar(&id).unwrap();
    assert_eq!(b.pedir("/v1/estado", &token).await.0, 401);
    assert!(b.motor.0.lock().unwrap().is_empty());
}

#[tokio::test]
async fn las_acciones_exigen_confirmacion_y_campos_conocidos() {
    let b = banco().await;
    let token = b.vincular().await;
    b.puerta.aprobar(&b.puerta.estado().solicitud.unwrap().id).unwrap();
    assert_eq!(b.actuar(&token, json!({ "accion": "pausar", "confirmado": false })).await, 400);
    assert_eq!(b.actuar(&token, json!({ "accion": "pausar", "confirmado": true, "ajuste": "x" })).await, 422);
    assert_eq!(b.actuar(&token, json!({ "accion": "x".repeat(5000), "confirmado": true })).await, 413);
    assert!(b.motor.0.lock().unwrap().is_empty());
    assert_eq!(b.actuar(&token, json!({ "accion": "pausar", "confirmado": true })).await, 202);
    assert_eq!(b.actuar(&token, json!({ "accion": "continuar", "fase": "f", "confirmado": true })).await, 409);
    assert_eq!(b.motor.0.lock().unwrap()[1], Pedido { proyecto: "a".into(), accion: "continuar".into(), fase: Some("f".into()), confirmado: true });
}

#[tokio::test]
async fn rechaza_paginas_web_y_no_filtra_errores_internos() {
    let b = banco().await;
    let codigo = b.codigo();
    let web = b.http.post(format!("{}/v1/vincular", b.url)).header("origin", "https://malo.test").json(&json!({ "codigo": codigo, "nombre": "x" })).send().await.unwrap();
    assert_eq!(web.status(), 403);
    assert!(b.puerta.estado().solicitud.is_none());
    let token = b.vincular().await;
    b.puerta.aprobar(&b.puerta.estado().solicitud.unwrap().id).unwrap();
    let (estado, cuerpo) = b.pedir("/v1/proyectos/roto", &token).await;
    assert_eq!(estado, 500);
    assert!(!cuerpo.to_string().contains("privada"));
    assert_eq!(b.pedir("/v1/proyectos/z", &token).await.0, 404);
}

#[tokio::test]
async fn el_telefono_puede_desvincularse_solo_a_si_mismo() {
    let b = banco().await;
    let uno = b.vincular().await;
    b.puerta.aprobar(&b.puerta.estado().solicitud.unwrap().id).unwrap();
    let otro = b.vincular().await;
    b.puerta.aprobar(&b.puerta.estado().solicitud.unwrap().id).unwrap();
    assert_eq!(b.http.delete(format!("{}/v1/vinculo", b.url)).bearer_auth(&uno).send().await.unwrap().status(), 200);
    assert_eq!(b.pedir("/v1/estado", &uno).await.0, 401);
    assert_eq!(b.pedir("/v1/estado", &otro).await.0, 200);
    assert_eq!(b.puerta.estado().telefonos.len(), 1);
}

#[tokio::test]
async fn una_respuesta_exige_permiso_confirmacion_y_un_texto_valido() {
    let b = banco().await;
    let token = b.vincular().await;
    let r = |texto: &str| json!({ "fase": "f", "mision": "vigente", "respuesta": texto, "confirmado": true });
    assert_eq!(b.enviar("respuestas", &token, r("La 2")).await, 403);
    b.puerta.aprobar(&b.puerta.estado().solicitud.unwrap().id).unwrap();
    let mut sin = r("La 2");
    sin["confirmado"] = json!(false);
    assert_eq!(b.enviar("respuestas", &token, sin).await, 400);
    let mut ajeno = r("La 2");
    ajeno["repo"] = json!("/otra/carpeta");
    assert_eq!(b.enviar("respuestas", &token, ajeno).await, 422);
    for malo in ["  \n ".to_owned(), "a".repeat(901), "a\0b".into()] { assert_eq!(b.enviar("respuestas", &token, r(&malo)).await, 400); }
    assert_eq!(b.enviar("respuestas", &token, r(&"a".repeat(9000))).await, 413);
    assert!(b.motor.1.lock().unwrap().is_empty());
    assert_eq!(b.enviar("respuestas", &token, r(&format!(" {} ", "🌋".repeat(900)))).await, 202);
    assert_eq!(b.motor.1.lock().unwrap()[0].respuesta, "🌋".repeat(900));
    assert_eq!(b.motor.1.lock().unwrap()[0].proyecto, "a");
    let mut vieja = r("La 2");
    vieja["mision"] = json!("anterior");
    assert_eq!(b.enviar("respuestas", &token, vieja).await, 409);
}
