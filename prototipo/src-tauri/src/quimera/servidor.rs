use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener};
use tauri::{AppHandle, Manager};

use super::config;

pub fn iniciar(app: AppHandle) {
    if !crate::llavero::habilitado() {
        return;
    }
    let destino = match config::destino(&app) {
        Ok(url) => url,
        Err(err) => {
            log::error!("Configuración del servidor: {err}");
            return;
        }
    };
    if !destino.usa_servidor_embebido() {
        log::info!("Servidor externo configurado; no se inicia el servidor local");
        return;
    }
    let escucha = match TcpListener::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8080)) {
        Ok(escucha) => escucha,
        Err(err) => {
            log::warn!("Puerto 8080 ocupado; servidor local no iniciado: {err}");
            return;
        }
    };
    let datos = match app.path().app_data_dir() {
        Ok(datos) => datos,
        Err(err) => {
            log::error!("Carpeta de datos no disponible: {err}");
            return;
        }
    };
    let servidor = match servidor_rs::Servidor::abrir(&datos.join("castor.db")) {
        Ok(servidor) => servidor,
        Err(err) => {
            log::error!("No se pudo abrir la base de Quimera: {err}");
            return;
        }
    };
    if let Err(err) = escucha.set_nonblocking(true) {
        log::error!("No se pudo preparar el puerto local: {err}");
        return;
    }
    app.manage(servidor.clone());
    tauri::async_runtime::spawn(async move {
        match tokio::net::TcpListener::from_std(escucha) {
            Ok(escucha) => {
                if let Err(err) = servidor_rs::servir(escucha, servidor).await {
                    log::error!("Servidor local detenido: {err}");
                }
            }
            Err(err) => log::error!("No se pudo iniciar el servidor local: {err}"),
        }
    });
}
