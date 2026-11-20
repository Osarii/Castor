use axum::{
    body::Body,
    http::{Request, StatusCode},
    Router,
};
use castor_crm::{router, store::Store, Config};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
const ORIGIN: &str = "http://127.0.0.1:4330";
fn app(path: &std::path::Path) -> Router {
    router(
        Store::open(
            path.into(),
            Some(("owner".into(), "a-strong-test-password".into())),
        )
        .unwrap(),
        Config {
            origin: ORIGIN.into(),
            ui: "ui/dist".into(),
        },
    )
}
async fn call(
    app: &Router,
    method: &str,
    path: &str,
    data: Value,
    cookie: &str,
) -> (u16, Value, String) {
    let req = Request::builder()
        .method(method)
        .uri(path)
        .header("Origin", ORIGIN)
        .header("Content-Type", "application/json")
        .header("Cookie", cookie)
        .body(if method == "GET" {
            Body::empty()
        } else {
            Body::from(data.to_string())
        })
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let code = res.status().as_u16();
    let cookie = res
        .headers()
        .get("set-cookie")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .to_owned();
    let value =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    (code, value, cookie)
}
async fn login(a: &Router, name: &str) -> String {
    let (s, _, c) = call(
        a,
        "POST",
        "/api/login",
        json!({"name":name,"password":"a-strong-test-password"}),
        "",
    )
    .await;
    assert_eq!(s, 200);
    c
}
fn report() -> Value {
    json!({"kind":"bug","title":"No abre","description":"Se cierra al iniciar","steps":"Abrir","expected":"Ventana abierta"})
}
#[tokio::test]
async fn report_tracking_privacy_triage_and_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("reports.json");
    let a = app(&path);
    let (s, r, _) = call(&a, "POST", "/api/reports", report(), "").await;
    assert_eq!(s, 200);
    let id = r["id"].as_str().unwrap();
    let t = r["tracking_token"].as_str().unwrap();
    let track = json!({"id":id,"token":t});
    assert_eq!(
        call(&a, "GET", "/api/admin/reports", json!({}), "").await.0,
        401
    );
    assert_eq!(
        call(
            &a,
            "POST",
            "/api/track",
            json!({"id":id,"token":"wrong"}),
            ""
        )
        .await
        .0,
        404
    );
    let cookie = login(&a, "owner").await;
    let (s, list, _) = call(&a, "GET", "/api/admin/reports", json!({}), &cookie).await;
    assert_eq!(s, 200);
    assert!(list["items"][0].get("tracking_hash").is_none());
    assert_eq!(
        call(
            &a,
            "PATCH",
            &format!("/api/admin/reports/{id}"),
            json!({"status":"resuelto","priority":"alta","notes":"PRIVATE"}),
            &cookie
        )
        .await
        .0,
        200
    );
    let (_, r, _) = call(&a, "POST", "/api/track", track.clone(), "").await;
    assert_eq!(r["status"], "resuelto");
    assert_eq!(r["history"].as_array().unwrap().len(), 2);
    assert!(!r.to_string().contains("PRIVATE"));
    assert!(r.get("email").is_none());
    drop(a);
    let a = app(&path);
    assert_eq!(
        call(&a, "POST", "/api/track", track, "").await.1["status"],
        "resuelto"
    );
    assert_eq!(call(&a, "GET", "/api/me", json!({}), &cookie).await.0, 401);
}
#[tokio::test]
async fn roles_revocation_mission_and_audit() {
    let d = tempfile::tempdir().unwrap();
    let a = app(&d.path().join("r.json"));
    let admin = login(&a, "owner").await;
    let (_, r, _) = call(&a, "POST", "/api/reports", report(), "").await;
    let id = r["id"].as_str().unwrap();
    let (_, u, _) = call(
        &a,
        "POST",
        "/api/admin/users",
        json!({"name":"reader","password":"a-strong-test-password","role":"viewer"}),
        &admin,
    )
    .await;
    let reader = login(&a, "reader").await;
    assert_eq!(
        call(&a, "GET", "/api/admin/reports", json!({}), &reader)
            .await
            .0,
        200
    );
    assert_eq!(
        call(
            &a,
            "POST",
            &format!("/api/admin/reports/{id}/mission"),
            json!({"objective":"Fix","criteria":"Regression"}),
            &reader
        )
        .await
        .0,
        403
    );
    assert_eq!(
        call(&a, "GET", "/api/admin/users", json!({}), &reader)
            .await
            .0,
        403
    );
    let (s, m, _) = call(
        &a,
        "POST",
        &format!("/api/admin/reports/{id}/mission"),
        json!({"objective":"Fix","criteria":"Regression"}),
        &admin,
    )
    .await;
    assert_eq!(s, 200);
    assert_eq!(m["requires_review"], true);
    assert!(m.get("manifiesto").is_none());
    assert_eq!(
        call(
            &a,
            "PATCH",
            &format!("/api/admin/users/{}", u["id"].as_str().unwrap()),
            json!({"active":false}),
            &admin
        )
        .await
        .0,
        200
    );
    assert_eq!(call(&a, "GET", "/api/me", json!({}), &reader).await.0, 401);
    let (_, log, _) = call(&a, "GET", "/api/admin/audit", json!({}), &admin).await;
    assert!(log.to_string().contains("prepare_mission"));
    assert!(!log.to_string().contains("password"));
}
#[tokio::test]
async fn global_search_filters_before_pagination_and_unicode() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("r.json");
    let mut store = Store::open(
        path.clone(),
        Some(("owner".into(), "a-strong-test-password".into())),
    )
    .unwrap();
    for n in 0..65 {
        store.data.reports.push(json!({"id":format!("id-{n}"),"kind":"bug","title":if n==0{"Único antiguo"}else{"Otro"},"description":"","steps":"","expected":"","version":"","platform":"","name":"","email":"","status":if n==0{"resuelto"}else{"nuevo"},"priority":"media","notes":"","created_at":format!("{n:04}"),"updated_at":""}));
    }
    store.save().unwrap();
    drop(store);
    let a = app(&path);
    let c = login(&a, "owner").await;
    let (_, r, _) = call(
        &a,
        "GET",
        "/api/admin/reports?page=1&q=%C3%BAnico&status=resuelto",
        json!({}),
        &c,
    )
    .await;
    assert_eq!(r["total"], 1);
    assert_eq!(r["items"][0]["id"], "id-0");
    assert_eq!(
        call(&a, "GET", "/api/admin/reports?page=2", json!({}), &c)
            .await
            .1["items"]
            .as_array()
            .unwrap()
            .len(),
        15
    );
    assert_eq!(
        call(&a, "GET", "/api/admin/reports?q=%é", json!({}), &c)
            .await
            .0,
        200
    );
}
#[tokio::test]
async fn attachments_validation_origin_rotation_and_limits() {
    use base64::Engine;
    let d = tempfile::tempdir().unwrap();
    let a = app(&d.path().join("r.json"));
    let mut r = report();
    r["attachments"] = json!([{"id":uuid::Uuid::new_v4().to_string(),"name":"error.log","mime":"text/plain","data":base64::engine::general_purpose::STANDARD.encode("safe log")}]);
    assert_eq!(call(&a, "POST", "/api/reports", r.clone(), "").await.0, 400);
    r["reviewed"] = json!(true);
    let (s, created, _) = call(&a, "POST", "/api/reports", r.clone(), "").await;
    assert_eq!(s, 200);
    let c = login(&a, "owner").await;
    let id = created["id"].as_str().unwrap();
    let file = r["attachments"][0]["id"].as_str().unwrap();
    assert_eq!(
        call(
            &a,
            "GET",
            &format!("/api/admin/reports/{id}/attachments/{file}"),
            json!({}),
            ""
        )
        .await
        .0,
        401
    );
    let (_, f, _) = call(
        &a,
        "GET",
        &format!("/api/admin/reports/{id}/attachments/{file}"),
        json!({}),
        &c,
    )
    .await;
    assert_eq!(f["data"], r["attachments"][0]["data"]);
    r["attachments"][0]["mime"] = json!("image/png");
    assert_eq!(call(&a, "POST", "/api/reports", r, "").await.0, 415);
    let (_, rotated, _) = call(
        &a,
        "POST",
        &format!("/api/admin/reports/{id}/tracking"),
        json!({}),
        &c,
    )
    .await;
    assert_eq!(
        call(
            &a,
            "POST",
            "/api/track",
            json!({"id":id,"token":created["tracking_token"]}),
            ""
        )
        .await
        .0,
        404
    );
    assert_eq!(
        call(
            &a,
            "POST",
            "/api/track",
            json!({"id":id,"token":rotated["tracking_token"]}),
            ""
        )
        .await
        .0,
        200
    );
    let req = Request::builder()
        .method("POST")
        .uri("/api/reports")
        .header("Origin", "https://evil.example")
        .header("Content-Type", "application/json")
        .body(Body::from("{}"))
        .unwrap();
    assert_eq!(
        a.clone().oneshot(req).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );
    for _ in 0..10 {
        call(&a, "POST", "/api/reports", report(), "").await;
    }
    assert_eq!(call(&a, "POST", "/api/reports", report(), "").await.0, 429);
}
#[test]
fn migration_corruption_locking_and_backup() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("r.json");
    std::fs::write(&p, r#"{"version":1,"reports":[]}"#).unwrap();
    let s = Store::open(
        p.clone(),
        Some(("owner".into(), "a-strong-test-password".into())),
    )
    .unwrap();
    assert_eq!(s.data.version, 2);
    assert!(p.with_extension("v1.backup.json").exists());
    assert!(Store::open(p.clone(), None).is_err());
    drop(s);
    std::fs::write(&p, "broken").unwrap();
    assert!(Store::open(p.clone(), None).is_err());
    assert_eq!(std::fs::read_to_string(p).unwrap(), "broken");
}

#[test]
fn migration_preserves_existing_report_and_private_notes() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("reports.json");
    let old = json!({"version":1,"reports":[{"id":"old-report","kind":"bug","title":"Histórico","description":"Descripción original","steps":"Paso 1","expected":"Sin error","version":"1.0","platform":"macOS","name":"Ana","email":"ana@example.test","status":"en_revision","priority":"alta","notes":"Nota privada","created_at":"2026-11-01","updated_at":"2026-11-02"}]});
    std::fs::write(&p, old.to_string()).unwrap();
    let store = Store::open(
        p.clone(),
        Some(("owner".into(), "a-strong-test-password".into())),
    )
    .unwrap();
    assert_eq!(
        store.data.reports,
        old["reports"].as_array().unwrap().clone()
    );
    let backup: Value =
        serde_json::from_slice(&std::fs::read(p.with_extension("v1.backup.json")).unwrap())
            .unwrap();
    assert_eq!(backup, old);
    drop(store);
    let reopened = Store::open(p, None).unwrap();
    assert_eq!(reopened.data.reports[0]["notes"], "Nota privada");
}
