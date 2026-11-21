//! Privileged bridge for the existing Lodge engine. Inspected pages never receive IPC.
use castor_browser_core::{
    basic_page::load_static_page,
    network::{NetworkClient, NetworkLimits},
};
use castor_design_mode::{
    inspection::{Snapshot, snapshot},
    policy::LocalProject,
    source,
    store::Store,
};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::{Emitter, Manager};
use tokio_util::sync::CancellationToken;
#[derive(Clone)]
struct Session {
    root: PathBuf,
    generation: String,
    cancel: CancellationToken,
    page: Option<Snapshot>,
}
#[derive(Default, Clone)]
pub struct DesignState(Arc<Mutex<HashMap<String, Session>>>);
#[tauri::command]
pub async fn design_mode(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    state: tauri::State<'_, DesignState>,
    action: String,
    data: Value,
) -> Result<Value, String> {
    if window.label() != "main" {
        return Err("Acceso exclusivo de la ventana de Castor".into());
    }
    let project = data["project_id"]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 200)
        .ok_or("Proyecto requerido")?
        .to_owned();
    let state = state.inner().clone();
    if action == "open" {
        let root = source::project_root(&PathBuf::from(
            data["repo"].as_str().ok_or("Repositorio requerido")?,
        ))?;
        let mut sessions = state.0.lock().map_err(|e| e.to_string())?;
        if let Some(old) = sessions.remove(&project) {
            old.cancel.cancel();
        }
        sessions.insert(
            project,
            Session {
                root,
                generation: uuid::Uuid::new_v4().to_string(),
                cancel: CancellationToken::new(),
                page: None,
            },
        );
        return Ok(json!({"ready":true,"engine":"lodge-static","javascript":false}));
    }
    if action == "cancel" {
        if let Some(s) = state.0.lock().map_err(|e| e.to_string())?.get(&project) {
            s.cancel.cancel();
        }
        return Ok(json!({"cancelled":true}));
    }
    if action == "navigate" {
        let url = data["url"].as_str().ok_or("URL requerida")?.to_owned();
        let width = data["width"].as_f64().unwrap_or(1000.) as f32;
        if !width.is_finite() || !(320. ..=2560.).contains(&width) {
            return Err("Ancho inválido".into());
        }
        let (generation, cancel) = {
            let mut sessions = state.0.lock().map_err(|e| e.to_string())?;
            let s = sessions
                .get_mut(&project)
                .ok_or("Abre el proyecto primero")?;
            s.cancel.cancel();
            s.cancel = CancellationToken::new();
            s.generation = uuid::Uuid::new_v4().to_string();
            (s.generation.clone(), s.cancel.clone())
        };
        let client = NetworkClient::new(NetworkLimits::default()).map_err(|e| e.to_string())?;
        let page = load_static_page(&client, &url, &LocalProject, &cancel, width)
            .await
            .map_err(|e| e.to_string())?;
        let snap = snapshot(&page, width, generation.clone());
        {
            let mut sessions = state.0.lock().map_err(|e| e.to_string())?;
            let s = sessions.get_mut(&project).ok_or("Sesión cerrada")?;
            if s.generation != generation || cancel.is_cancelled() {
                return Err("Navegación reemplazada".into());
            }
            s.page = Some(snap.clone());
        }
        app.emit(
            "browser:navigated",
            json!({"project_id":project,"session_id":generation}),
        )
        .map_err(|e| e.to_string())?;
        return serde_json::to_value(snap).map_err(|e| e.to_string());
    }
    let session = state
        .0
        .lock()
        .map_err(|e| e.to_string())?
        .get(&project)
        .cloned()
        .ok_or("Abre el proyecto primero")?;
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("design-mode");
    tauri::async_runtime::spawn_blocking(move || {
        std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
        let store = Store::open(&directory.join("annotations.sqlite"))?;
        let id = data["id"].as_str().unwrap_or("");
        let comment = data["comment"].as_str().unwrap_or("");
        match action.as_str() {
            "annotations" => serde_json::to_value(store.list(&project)?).map_err(|e| e.to_string()),
            "delete" => {
                store.delete(&project, id)?;
                Ok(json!(true))
            }
            "update" => serde_json::to_value(store.update(&project, id, comment)?)
                .map_err(|e| e.to_string()),
            "annotate" | "locate" => {
                let page = session.page.ok_or("Carga una página primero")?;
                if data["session_id"].as_str() != Some(&page.session_id) {
                    return Err("La selección pertenece a otra navegación".into());
                }
                let node = data["node"].as_u64().ok_or("Nodo requerido")?;
                let e = page
                    .elements
                    .into_iter()
                    .find(|e| u64::from(e.node) == node)
                    .ok_or("Elemento no encontrado")?;
                if action == "locate" {
                    return serde_json::to_value(source::locate(&session.root, &e)?)
                        .map_err(|e| e.to_string());
                }
                serde_json::to_value(store.create(
                    &project,
                    &page.session_id,
                    &page.url,
                    e,
                    comment,
                )?)
                .map_err(|e| e.to_string())
            }
            _ => Err("Operación de Design Mode desconocida".into()),
        }
    })
    .await
    .map_err(|e| e.to_string())?
}
