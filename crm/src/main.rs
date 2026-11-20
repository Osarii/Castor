use castor_crm::{router, store::Store, Config};
use std::{net::SocketAddr, path::PathBuf};
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port: u16 = std::env::var("CRM_PORT").unwrap_or("4330".into()).parse()?;
    let host = std::env::var("CRM_HOST").unwrap_or("127.0.0.1".into());
    let origin = std::env::var("CRM_ORIGIN").unwrap_or(format!("http://127.0.0.1:{port}"));
    let uri: axum::http::Uri = origin.parse()?;
    if !matches!(uri.scheme_str(), Some("http" | "https"))
        || uri.authority().is_none()
        || uri.path_and_query().is_some_and(|p| p.as_str() != "/")
    {
        return Err("CRM_ORIGIN debe ser un origen HTTP(S) sin ruta".into());
    }
    let path = std::env::var("CRM_DATA_FILE")
        .map(PathBuf::from)
        .unwrap_or(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".data/reports.json"));
    let bootstrap = std::env::var("CRM_BOOTSTRAP_USER")
        .ok()
        .zip(std::env::var("CRM_BOOTSTRAP_PASSWORD").ok());
    let store = Store::open(path, bootstrap).map_err(std::io::Error::other)?;
    let ui = std::env::var("CRM_UI_DIR")
        .map(PathBuf::from)
        .unwrap_or(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui/dist"));
    if !ui.join("index.html").is_file() {
        return Err("Compile crm/ui con bun run build antes de iniciar".into());
    }
    let listener = tokio::net::TcpListener::bind(format!("{host}:{port}")).await?;
    println!("Castor CRM Rust listo en el puerto {port}");
    axum::serve(
        listener,
        router(store, Config { origin, ui }).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async {
        let _ = tokio::signal::ctrl_c().await;
    })
    .await?;
    Ok(())
}
