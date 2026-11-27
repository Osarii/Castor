//! Privileged bridge for the existing Lodge engine. Inspected pages never receive IPC.
use castor_browser_core::{
    basic_page::load_static_page,
    network::{NetworkClient, NetworkLimits},
};
use castor_design_mode::{
    browser::{Browser, NavigationControl},
    development::DevServer,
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
    pending_capture: Option<Snapshot>,
    browser: Option<Arc<Mutex<Browser>>>,
    navigation: Option<Arc<NavigationControl>>,
    server: Arc<Mutex<Option<DevServer>>>,
    agent: Arc<Mutex<Option<super::design_agent::AgentRun>>>,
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
        return Err("Acceso exclusivo de la ventana de Quimera".into());
    }
    let project = data["project_id"]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 200)
        .ok_or("Proyecto requerido")?
        .to_owned();
    let state = state.inner().clone();
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("design-mode");
    std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    if action == "open" {
        let root = source::project_root(&PathBuf::from(
            data["repo"].as_str().ok_or("Repositorio requerido")?,
        ))?;
        let landing_path = source::landing_path(&root)?;
        {
            let sessions = state.0.lock().map_err(|e| e.to_string())?;
            if let Some(existing) = sessions.get(&project)
                && existing.root == root
                && existing.browser.is_some() == (data["engine"] == "cdp")
            {
                let mut server = existing.server.lock().map_err(|e| e.to_string())?;
                let running = match server.as_mut() {
                    Some(server) => server.running()?,
                    None => false,
                };
                let agent = existing
                    .agent
                    .lock()
                    .map_err(|e| e.to_string())?
                    .as_ref()
                    .map(|r| r.status())
                    .unwrap_or(json!({"status":"idle"}));
                return Ok(
                    json!({"ready":true,"page":existing.page,"server_running":running,"agent":agent,"landing_path":landing_path,"reused":true}),
                );
            }
        }
        if let Some(existing) = state.0.lock().map_err(|e| e.to_string())?.get(&project)
            && existing
                .agent
                .lock()
                .map_err(|e| e.to_string())?
                .as_ref()
                .is_some_and(|run| run.status()["status"] == "running")
        {
            return Err(
                "Cancela o termina la misión antes de cambiar el repositorio o el motor".into(),
            );
        }
        let browser = if data["engine"] == "cdp" {
            let dir = directory.clone();
            Some(Arc::new(Mutex::new(
                tauri::async_runtime::spawn_blocking(move || Browser::launch(&dir))
                    .await
                    .map_err(|e| e.to_string())??,
            )))
        } else {
            None
        };
        let navigation = browser
            .as_ref()
            .map(|b| b.lock().map(|b| b.navigation.clone()))
            .transpose()
            .map_err(|e| e.to_string())?;
        let dynamic = browser.is_some();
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
                pending_capture: None,
                browser,
                navigation,
                server: Arc::new(Mutex::new(None)),
                agent: Arc::new(Mutex::new(None)),
            },
        );
        return Ok(
            json!({"ready":true,"engine":if dynamic{"cdp"}else{"lodge-static"},"javascript":dynamic,"landing_path":landing_path}),
        );
    }
    if action == "cancel" {
        if let Some(s) = state.0.lock().map_err(|e| e.to_string())?.get_mut(&project) {
            s.cancel.cancel();
            s.page = None;
            s.pending_capture = None;
            s.generation = uuid::Uuid::new_v4().to_string();
            if let Some(navigation) = &s.navigation {
                navigation.cancel();
            }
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
        let browser = state
            .0
            .lock()
            .map_err(|e| e.to_string())?
            .get(&project)
            .and_then(|s| s.browser.clone());
        let snap = if let Some(browser) = browser {
            let mut snap = tauri::async_runtime::spawn_blocking(move || {
                browser.lock().map_err(|e| e.to_string())?.navigate(&url)
            })
            .await
            .map_err(|e| e.to_string())??;
            snap.session_id = generation.clone();
            snap
        } else {
            let client = NetworkClient::new(NetworkLimits::default()).map_err(|e| e.to_string())?;
            let page = load_static_page(&client, &url, &LocalProject, &cancel, width)
                .await
                .map_err(|e| e.to_string())?;
            snapshot(&page, width, generation.clone())
        };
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
    if [
        "inspect",
        "refresh",
        "input",
        "poll",
        "tabs",
        "tab_new",
        "element_capture",
        "viewport",
        "tab_switch",
        "tab_close",
        "history_back",
        "history_forward",
        "protection_status",
        "protection_enabled",
        "protection_rules",
        "protection_reset",
    ]
    .contains(&action.as_str())
    {
        let browser = session
            .browser
            .clone()
            .ok_or("Esta operación requiere el adaptador CDP")?;
        let operation = action.clone();
        let element_selector = if action == "element_capture" {
            Some(
                session
                    .page
                    .as_ref()
                    .ok_or("Carga una página primero")?
                    .elements
                    .iter()
                    .find(|e| data["node"].as_u64() == Some(u64::from(e.node)))
                    .ok_or("Selecciona un elemento de esta página")?
                    .selector
                    .clone(),
            )
        } else {
            None
        };
        let args = data.clone();
        let result = tauri::async_runtime::spawn_blocking(move || {
            let mut b = browser.lock().map_err(|e| e.to_string())?;
            match operation.as_str() {
                "inspect" => b.inspect(args["point"].clone()),
                "tabs" => b.tabs(),
                "protection_status" | "protection_enabled" | "protection_rules" | "protection_reset" => {
                    match operation.as_str() {
                        "protection_enabled" => {
                            let enabled = args["enabled"].as_bool().ok_or("Estado de protección requerido")?;
                            b.protections.set_enabled(enabled);
                        }
                        "protection_rules" => {
                            let rules = args["rules"].as_str().ok_or("Filtros requeridos")?;
                            b.protections.set_rules(rules.to_owned())?;
                        }
                        "protection_reset" => b.protections.reset_counts(),
                        _ => {},
                    }
                    serde_json::to_value(b.protections.status()).map_err(|e| e.to_string())
                },
                "viewport" => serde_json::to_value(
                    b.resize(
                        args["width"]
                            .as_u64()
                            .and_then(|v| u32::try_from(v).ok())
                            .ok_or("Ancho inválido")?,
                        args["height"]
                            .as_u64()
                            .and_then(|v| u32::try_from(v).ok())
                            .ok_or("Alto inválido")?,
                    )?,
                )
                .map_err(|e| e.to_string()),
                "element_capture" => serde_json::to_value(
                    b.capture_element(element_selector.as_deref().ok_or("Elemento requerido")?)?,
                )
                .map_err(|e| e.to_string()),
                "tab_new" => {
                    serde_json::to_value(b.new_tab(args["url"].as_str().ok_or("URL requerida")?)?)
                        .map_err(|e| e.to_string())
                }
                "tab_switch" => serde_json::to_value(
                    b.switch_tab(args["id"].as_str().ok_or("Pestaña requerida")?)?,
                )
                .map_err(|e| e.to_string()),
                "tab_close" => serde_json::to_value(
                    b.close_tab(args["id"].as_str().ok_or("Pestaña requerida")?)?,
                )
                .map_err(|e| e.to_string()),
                "history_back" => serde_json::to_value(b.go(-1)?).map_err(|e| e.to_string()),
                "history_forward" => serde_json::to_value(b.go(1)?).map_err(|e| e.to_string()),
                "poll" => serde_json::to_value(b.poll()?).map_err(|e| e.to_string()),
                "input" => serde_json::to_value(
                    b.input(args["kind"].as_str().unwrap_or(""), args.clone())?,
                )
                .map_err(|e| e.to_string()),
                _ => serde_json::to_value(b.capture()?).map_err(|e| e.to_string()),
            }
        })
        .await
        .map_err(|e| e.to_string())??;
        if action == "tabs" || action.starts_with("protection_") {
            return Ok(result);
        }
        if action == "poll" && result.is_null() {
            return Ok(Value::Null);
        }
        let mut sessions = state.0.lock().map_err(|e| e.to_string())?;
        let s = sessions.get_mut(&project).ok_or("Sesión cerrada")?;
        if s.generation != session.generation {
            return Err("Sesión reemplazada".into());
        }
        if action == "inspect" {
            let mut value = result;
            let mut e: castor_design_mode::inspection::Element =
                serde_json::from_value(value["element"].clone()).map_err(|e| e.to_string())?;
            let page = s.page.as_mut().ok_or("Carga una página primero")?;
            e.node = page
                .elements
                .iter()
                .find(|old| old.selector == e.selector)
                .map(|old| old.node)
                .unwrap_or_else(|| {
                    page.elements
                        .iter()
                        .map(|e| e.node)
                        .max()
                        .unwrap_or(0)
                        .saturating_add(1)
                });
            page.elements.retain(|old| old.node != e.node);
            page.elements.push(e.clone());
            if page.elements.len() > 500 {
                page.elements.remove(0);
            }
            value["element"] = serde_json::to_value(e).map_err(|e| e.to_string())?;
            return Ok(value);
        }
        let mut snap: Snapshot = serde_json::from_value(result).map_err(|e| e.to_string())?;
        if action == "element_capture" {
            snap.session_id = uuid::Uuid::new_v4().to_string();
            s.pending_capture = Some(snap.clone());
            return serde_json::to_value(snap).map_err(|e| e.to_string());
        }
        s.generation = uuid::Uuid::new_v4().to_string();
        snap.session_id = s.generation.clone();
        s.page = Some(snap.clone());
        return serde_json::to_value(snap).map_err(|e| e.to_string());
    }
    let app_handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
        let store = Store::open(&directory.join("annotations.sqlite"))?;
        let id = data["id"].as_str().unwrap_or("");
        let comment = data["comment"].as_str().unwrap_or("");
        match action.as_str() {
            "files" => {
                serde_json::to_value(source::explore(&session.root)?).map_err(|e| e.to_string())
            }
            "read_file" => Ok(json!(source::read_source(
                &session.root,
                data["path"].as_str().ok_or("Archivo requerido")?
            )?)),
            "prepare_context" => {
                let annotations: Vec<String> =
                    serde_json::from_value(data["annotation_ids"].clone())
                        .map_err(|e| e.to_string())?;
                let captures: Vec<String> = serde_json::from_value(data["capture_ids"].clone())
                    .map_err(|e| e.to_string())?;
                store.prepare_context(&project, &session.root, &annotations, &captures)
            }
            "agent_start" => {
                if data["confirmed"] != true {
                    return Err("Confirma el consumo de cuota para ejecutar Fiber".into());
                }
                let mut active = session.agent.lock().map_err(|e| e.to_string())?;
                if active
                    .as_ref()
                    .is_some_and(|r| r.status()["status"] == "running")
                {
                    return Err("Ya hay una misión en curso".into());
                }
                let manifest =
                    serde_json::from_value(data["manifest"].clone()).map_err(|e| e.to_string())?;
                let annotations = serde_json::from_value(data["annotation_ids"].clone())
                    .map_err(|e| e.to_string())?;
                let run = super::design_agent::start(
                    app_handle,
                    &project,
                    &session.root,
                    directory,
                    manifest,
                    annotations,
                    data["before_capture_id"].as_str().map(str::to_owned),
                )?;
                let value = run.status();
                *active = Some(run);
                Ok(value)
            }
            "agent_status" => Ok(session
                .agent
                .lock()
                .map_err(|e| e.to_string())?
                .as_ref()
                .map(|r| r.status())
                .unwrap_or(json!({"status":"idle"}))),
            "agent_cancel" => {
                if let Some(r) = session.agent.lock().map_err(|e| e.to_string())?.as_ref() {
                    r.stop();
                }
                Ok(json!(true))
            }
            "server_start" => {
                let mut server = session.server.lock().map_err(|e| e.to_string())?;
                if let Some(process) = server.as_mut()
                    && process.running()?
                {
                    return Err("El servidor ya está iniciado".into());
                }
                server.take();
                let log = directory.join(format!("dev-{}.log", uuid::Uuid::new_v4()));
                *server = Some(DevServer::start(&session.root, &log)?);
                Ok(json!({"started":true,"log":log}))
            }
            "server_status" => {
                let mut server = session.server.lock().map_err(|e| e.to_string())?;
                let running = match server.as_mut() {
                    Some(process) => process.running()?,
                    None => false,
                };
                Ok(json!({"running":running}))
            }
            "server_stop" => {
                let mut server = session.server.lock().map_err(|e| e.to_string())?;
                if let Some(mut process) = server.take() {
                    process.stop()?;
                }
                Ok(json!(true))
            }
            "captures" => {
                serde_json::to_value(store.captures(&project)?).map_err(|e| e.to_string())
            }
            "capture_save" => {
                let page = session
                    .pending_capture
                    .clone()
                    .filter(|p| data["session_id"].as_str() == Some(p.session_id.as_str()))
                    .or_else(|| session.page.clone())
                    .ok_or("Carga una página primero")?;
                if data["session_id"].as_str() != Some(page.session_id.as_str()) {
                    return Err("Captura de otra navegación".into());
                }
                let drawings =
                    serde_json::from_value(data["drawings"].clone()).map_err(|e| e.to_string())?;
                serde_json::to_value(store.save_capture(
                    &project,
                    page,
                    drawings,
                    comment.into(),
                )?)
                .map_err(|e| e.to_string())
            }
            "capture_delete" => {
                store.delete_capture(&project, id)?;
                Ok(json!(true))
            }
            "operations" => {
                serde_json::to_value(store.operations(&project)?).map_err(|e| e.to_string())
            }
            "operation_begin" => {
                let paths: Vec<String> =
                    serde_json::from_value(data["paths"].clone()).map_err(|e| e.to_string())?;
                let annotations: Vec<String> =
                    serde_json::from_value(data["annotation_ids"].clone())
                        .map_err(|e| e.to_string())?;
                serde_json::to_value(store.begin_operation(
                    &project,
                    &session.root,
                    &paths,
                    annotations,
                )?)
                .map_err(|e| e.to_string())
            }
            "operation_capture_after" => {
                let operation = store
                    .operations(&project)?
                    .into_iter()
                    .find(|o| o.id == id)
                    .ok_or("Operación no encontrada")?;
                if operation.root != session.root {
                    return Err("Operación de otro repositorio".into());
                }
                let annotations = store.list(&project)?;
                let mut checks = Vec::new();
                for a in annotations
                    .iter()
                    .filter(|a| operation.annotation_ids.contains(&a.id))
                {
                    let result = if let Some(browser) = &session.browser {
                        browser
                            .lock()
                            .map_err(|e| e.to_string())?
                            .inspect(json!({"selector":a.element.selector}))
                    } else {
                        session
                            .page
                            .as_ref()
                            .and_then(|p| {
                                p.elements.iter().find(|e| e.selector == a.element.selector)
                            })
                            .map(|e| json!({"element":e}))
                            .ok_or("Elemento no encontrado".into())
                    };
                    checks.push(match result {
                        Ok(value) => {
                            json!({"selector":a.element.selector,"exists":true,"observed":value})
                        }
                        Err(error) => {
                            json!({"selector":a.element.selector,"exists":false,"error":error})
                        }
                    });
                }
                serde_json::to_value(store.record_visual(
                    &project,
                    id,
                    data["capture_id"].as_str().ok_or("Captura requerida")?,
                    json!(checks),
                )?)
                .map_err(|e| e.to_string())
            }
            "operation_finish" => serde_json::to_value(store.finish_operation(
                &project,
                id,
                data["verification"].clone(),
            )?)
            .map_err(|e| e.to_string()),
            "operation_diff" => Ok(json!(store.operation_diff(&project, id)?)),
            "operation_revert" => {
                serde_json::to_value(store.revert_operation(&project, id, &session.root)?)
                    .map_err(|e| e.to_string())
            }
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

/// Save PNG bytes in Downloads; caller cannot choose an arbitrary path.
#[tauri::command]
pub fn export_design_capture(app: tauri::AppHandle, png: String) -> Result<String, String> {
    use base64::Engine;
    if png.len() > 48 * 1024 * 1024 {
        return Err("La captura supera el límite de 36 MiB".into());
    }
    let bytes = base64::engine::general_purpose::STANDARD.decode(png)
        .map_err(|_| "Captura PNG inválida")?;
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("La captura no es un PNG".into());
    }
    let directory = app.path().download_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    let path = directory.join(format!("quimera-capture-{}.png", uuid::Uuid::new_v4()));
    crate::capture_export::write_png(&path, &bytes)?;
    Ok(path.to_string_lossy().into_owned())
}
