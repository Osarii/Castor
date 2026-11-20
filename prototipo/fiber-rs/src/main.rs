//! Binario local de Fiber en Rust (`fiber-rs`).
//! Escucha exclusivamente en loopback (`127.0.0.1`) y nunca imprime códigos ni claves.

use std::path::PathBuf;
use std::sync::Arc;
use std::thread;

use fiber_rs::api::{atender_conexion, crear_estado_api, enlazar_loopback};
use fiber_rs::runner::EjecutorFailClosed;
use fiber_rs::security::{
    evaluar_bypass_operador, generar_codigo_operador, validar_codigo_operador,
    LOCAL_OPERATOR_BYPASS_ENV,
};

fn main() {
    let puerto: u16 = std::env::var("ORCHESTOR_API_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4327);

    let data_dir = std::env::var("ORCHESTOR_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(".data"));

    let bypass = match evaluar_bypass_operador(
        std::env::var(LOCAL_OPERATOR_BYPASS_ENV).ok().as_deref(),
        "127.0.0.1",
    ) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("error de configuración: {e}");
            std::process::exit(1);
        }
    };

    let codigo = match std::env::var("ORCHESTOR_OPERATOR_CODE") {
        Ok(c) if !c.trim().is_empty() => match validar_codigo_operador(&c) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("error de configuración: {e}");
                std::process::exit(1);
            }
        },
        _ => generar_codigo_operador(),
    };

    let (addr, listener) = match enlazar_loopback(puerto) {
        Ok(res) => res,
        Err(e) => {
            eprintln!("error al iniciar servidor: {e}");
            std::process::exit(1);
        }
    };

    let estado = match crear_estado_api(
        addr.port(),
        data_dir,
        codigo,
        bypass,
        Arc::new(EjecutorFailClosed),
    ) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("error al inicializar estado: {e}");
            std::process::exit(1);
        }
    };

    println!(
        "[fiber-rs] Escuchando en http://{} (código operador: {})",
        addr,
        if bypass { "DESACTIVADO" } else { "ACTIVO" }
    );

    for stream in listener.incoming().flatten() {
        let st = estado.clone();
        thread::spawn(move || atender_conexion(stream, st));
    }
}
