//! Puente de UI para pruebas (solo debug + CASTOR_UI_BRIDGE=1). Ver docs/tester-codex.md.
mod js;
mod servidor;
mod credencial;
#[cfg(test)]
mod tests;

use serde_json::json;
use servidor::atender;
use std::{net::{Ipv4Addr, TcpListener}, sync::{mpsc, Arc, Mutex}, time::Duration};
use tauri::Manager;

pub fn activa() -> bool {
    std::env::var("CASTOR_UI_BRIDGE").ok().as_deref() == Some("1")
}

pub fn iniciar(app: tauri::AppHandle, puerto_servidor: Option<u16>) {
    if !activa() { return; }
    let Ok(listener) = TcpListener::bind((Ipv4Addr::LOCALHOST,0)) else { return; };
    if listener.set_nonblocking(true).is_err() { return; }
    let Ok(window) = app.get_webview_window("main").ok_or(()) else { return; };
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    let token = uuid::Uuid::new_v4().simple().to_string();
    let path = match (crate::prueba_ui::datos(), std::env::var_os("CASTOR_DATA_DIR")) {
        (Some(path), _) => path.to_owned(),
        (None, Some(path)) => std::path::PathBuf::from(path),
        (None, None) => match app.path().app_data_dir() { Ok(path) => path, Err(_) => return },
    };
    let mut conexion = json!({"puerto":port,"token":token});
    if let Some(puerto) = puerto_servidor {
        conexion["puerto_servidor"] = json!(puerto);
    }
    let Ok(file) = credencial::guardar(&path, &conexion.to_string()) else { return; };
    let lock = Arc::new(Mutex::new(()));
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let thread_stop = stop.clone();
    let bridge_window=window.clone();
    std::thread::spawn(move || {
        while !thread_stop.load(std::sync::atomic::Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream,_)) => { let _=atender(stream,&token,&bridge_window,&lock); },
                Err(e) if e.kind()==std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(50)),
                Err(_) => break,
            }
        }
        let _=std::fs::remove_file(file);
    });
    let (close_tx, close_rx) = mpsc::channel::<()>();
    let close_stop=stop.clone();
    std::thread::spawn(move || { let _=close_rx.recv(); close_stop.store(true,std::sync::atomic::Ordering::Relaxed); });
    window.on_window_event(move |event| if matches!(event,tauri::WindowEvent::Destroyed) { let _=close_tx.send(()); });
}

