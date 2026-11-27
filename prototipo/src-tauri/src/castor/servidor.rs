use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener};
use tauri::{AppHandle, Manager};

use super::{config, token};

pub fn iniciar(app: AppHandle) {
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
    match (servidor.tiene_cuentas(), token::leer()) {
        (Ok(false), Ok(token_actual)) => {
            let nuevo = token_actual.unwrap_or_else(|| {
                format!(
                    "{}{}",
                    uuid::Uuid::new_v4().simple(),
                    uuid::Uuid::new_v4().simple()
                )
            });
            if let Err(err) = token::guardar(&nuevo) {
                log::error!("No se pudo guardar el token local: {err}");
                return;
            }
            if let Err(err) = servidor.crear_cuenta("fde", &nuevo) {
                log::error!("No se pudo crear la cuenta local: {err}");
                return;
            }
        }
        (Ok(true), Ok(Some(_))) => {}
        (Ok(true), Ok(None)) => {
            log::error!("Falta el token de una cuenta local existente");
            return;
        }
        (Err(err), _) | (_, Err(err)) => {
            log::error!("No se pudo iniciar la cuenta local: {err}");
            return;
        }
    }
    if let Err(err) = escucha.set_nonblocking(true) {
        log::error!("No se pudo preparar el puerto local: {err}");
        return;
    }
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
