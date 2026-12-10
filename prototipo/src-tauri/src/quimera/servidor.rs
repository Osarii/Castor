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
    if let Err(err) = servir(&app, escucha, servidor) {
        log::error!("No se pudo preparar el puerto local: {err}");
    }
}

fn servir(
    app: &AppHandle,
    escucha: TcpListener,
    servidor: servidor_rs::Servidor,
) -> std::io::Result<()> {
    escucha.set_nonblocking(true)?;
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
    Ok(())
}

#[cfg(debug_assertions)]
pub fn iniciar_prueba(app: &AppHandle, datos: &std::path::Path) -> Result<u16, std::io::Error> {
    use std::io::Error;

    let preferido = puerto_prueba(std::env::var("CASTOR_PRUEBA_PUERTO").ok().as_deref())?;
    let escucha = enlazar_prueba(preferido, |puerto| {
        TcpListener::bind((Ipv4Addr::LOCALHOST, puerto))
    })?;
    let puerto = escucha.local_addr()?.port();
    let ruta = datos.join("castor.db");
    for nombre in [
        "castor.db",
        "castor.db-wal",
        "castor.db-shm",
        "castor.db-journal",
    ] {
        validar_archivo(&datos.join(nombre))?;
    }
    let servidor = servidor_rs::Servidor::abrir(&ruta).map_err(Error::other)?;
    let llavero = super::token::LlaveroMemoria::default();
    super::token::preparar_prueba(&ruta, &llavero).map_err(Error::other)?;
    app.manage(llavero);
    app.manage(PuertoPrueba(puerto));
    servir(app, escucha, servidor)?;
    Ok(puerto)
}

#[cfg(debug_assertions)]
pub(super) struct PuertoPrueba(pub(super) u16);

#[cfg(debug_assertions)]
fn validar_archivo(ruta: &std::path::Path) -> std::io::Result<()> {
    use std::io::{Error, ErrorKind};

    let meta = match std::fs::symlink_metadata(ruta) {
        Ok(meta) => meta,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    if !meta.is_file() {
        return Err(Error::other(
            "La base de prueba y sus archivos auxiliares deben ser archivos regulares",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.nlink() != 1 {
            return Err(Error::other(
                "La base de prueba y sus archivos auxiliares deben ser copias independientes",
            ));
        }
    }
    Ok(())
}

#[cfg(debug_assertions)]
fn puerto_prueba(valor: Option<&str>) -> std::io::Result<u16> {
    match valor {
        None => Ok(8080),
        Some(valor) => valor.parse().map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "CASTOR_PRUEBA_PUERTO debe ser un puerto entre 0 y 65535",
            )
        }),
    }
}

#[cfg(debug_assertions)]
fn enlazar_prueba<T>(
    preferido: u16,
    enlazar: impl Fn(u16) -> std::io::Result<T>,
) -> std::io::Result<T> {
    match enlazar(preferido) {
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => enlazar(0),
        resultado => resultado,
    }
}

#[cfg(all(test, debug_assertions))]
mod pruebas {
    use super::*;

    #[test]
    fn usa_el_puerto_configurado_y_pide_uno_libre_si_esta_ocupado() {
        use std::io::ErrorKind;

        assert_eq!(puerto_prueba(None).unwrap(), 8080);
        assert_eq!(puerto_prueba(Some("7080")).unwrap(), 7080);
        assert!(puerto_prueba(Some("65536")).is_err());
        assert_eq!(enlazar_prueba(7080, Ok).unwrap(), 7080);
        let alternativa = enlazar_prueba(7080, |puerto| match puerto {
            7080 => Err(ErrorKind::AddrInUse.into()),
            0 => Ok(54321),
            _ => panic!("Puerto inesperado: {puerto}"),
        });
        assert_eq!(alternativa.unwrap(), 54321);
        let fallo = enlazar_prueba(7080, |puerto| {
            assert_eq!(puerto, 7080);
            Err::<(), _>(ErrorKind::PermissionDenied.into())
        });
        assert_eq!(fallo.unwrap_err().kind(), ErrorKind::PermissionDenied);
    }

    #[cfg(unix)]
    #[test]
    fn rechaza_enlaces_de_la_base_y_sus_archivos_auxiliares() {
        let base = std::env::temp_dir().join(format!("quimera-db-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&base).unwrap();
        let original = base.join("original");
        std::fs::write(&original, "").unwrap();
        let db = base.join("castor.db");
        assert!(validar_archivo(&db).is_ok());
        std::os::unix::fs::symlink(&original, &db).unwrap();
        assert!(validar_archivo(&db).is_err());
        let wal = base.join("castor.db-wal");
        std::fs::hard_link(&original, &wal).unwrap();
        assert!(validar_archivo(&wal).is_err());
        std::fs::remove_dir_all(base).unwrap();
    }
}
