#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[path = "processes.rs"]
mod processes;

use processes::{Health, ManagedProcesses};
use std::{
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

const API: &str = "http://127.0.0.1:4327";

fn health_status() -> Health {
    processes::read_health(
        API,
        "http://127.0.0.1:8080",
        "http://192.168.1.145:11434/api/tags",
        "http://192.168.1.145:11435/v1/rerank",
    )
}

fn main() {
    let managed = Arc::new(Mutex::new(None::<ManagedProcesses>));
    let state = managed.clone();
    tauri::Builder::default()
        .setup(move |app| {
            let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
            let processes = ManagedProcesses::start(&root).map_err(std::io::Error::other)?;
            *state.lock().unwrap() = Some(processes);
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(API.parse().unwrap()))
                .title("Weir · Mission Control")
                .inner_size(1440.0, 940.0)
                .min_inner_size(980.0, 680.0)
                .build()?;
            let app_handle = app.handle().clone();
            thread::spawn(move || loop {
                thread::sleep(Duration::from_secs(5));
                let status = health_status();
                if let Some(window) = app_handle.get_webview_window("main") {
                    let json = serde_json::to_string(&status).unwrap_or_else(|_| "{}".into());
                    let script = format!(r#"window.__WEIR_HEALTH__={json};(()=>{{let b=document.getElementById('weir-status');if(!b){{b=document.createElement('aside');b.id='weir-status';b.style='position:fixed;z-index:2147483647;right:16px;top:12px;padding:10px 14px;background:#17241f;color:#fff;border:1px solid #52645b;border-radius:10px;font:12px/1.5 system-ui;box-shadow:0 4px 24px #0004';document.body.appendChild(b)}}const h=window.__WEIR_HEALTH__;const s=(n,v)=>n+': '+(v?'Disponible':'Sin respuesta');b.textContent=[s('Fiber · API',h.api),s('Castor',h.castor),(!h.ollama&&!h.reranker?'PC apagada o inaccesible':s('Ollama',h.ollama)+' · '+s('Reranker',h.reranker))].join('   |   ')}})();"#);
                    let _ = window.eval(&script);
                } else { break; }
            });
            let _ = window;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("No se pudo iniciar Weir")
        .run(move |_app, event| {
            if let tauri::RunEvent::Exit = event {
                if let Some(mut children) = managed.lock().unwrap().take() { children.shutdown(); }
            }
        });
}
