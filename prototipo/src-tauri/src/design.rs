//! Privileged bridge for the existing Lodge engine. Inspected pages never receive IPC.
use crate::browser_lifecycle::ManagedBrowser;
use quimera_browser_core::{
    basic_page::load_static_page,
    network::{NetworkClient, NetworkLimits},
};
use quimera_design_mode::{
    browser::NavigationControl,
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
    preview_id: String,
    generation: String,
    cancel: CancellationToken,
    page: Option<Arc<Snapshot>>,
    pending_capture: Option<Arc<Snapshot>>,
    dynamic: bool,
    browser: Option<Arc<Mutex<ManagedBrowser>>>,
    navigation: Option<Arc<NavigationControl>>,
    server: Arc<Mutex<Option<DevServer>>>,
    agent: Arc<Mutex<Option<super::design_agent::AgentRun>>>,
}

impl Session {
    fn close_owned(&mut self, preview_id: &str) -> Option<Arc<Mutex<ManagedBrowser>>> {
        if self.preview_id != preview_id { return None; }
        self.close_preview()
    }
    fn close_preview(&mut self) -> Option<Arc<Mutex<ManagedBrowser>>> {
        self.cancel.cancel();
        if let Some(navigation) = &self.navigation {
            navigation.cancel();
        }
        self.page = None;
        self.pending_capture = None;
        self.generation = uuid::Uuid::new_v4().to_string();
        // Preview lifetime is independent of agent missions and the dev server.
        self.browser.take()
    }
}
#[derive(Default, Clone)]
pub struct DesignState(Arc<Mutex<HashMap<String, Session>>>);

impl DesignState {
    pub fn close(&self) {
        let sessions = std::mem::take(&mut *self.0.lock().unwrap_or_else(|e| e.into_inner()));
        for session in sessions.values() {
            session.cancel.cancel();
            if let Some(navigation) = &session.navigation {
                navigation.cancel();
            }
        }
        drop(sessions);
    }

    pub fn expire(&self) {
        let mut expired = Vec::new();
        if let Ok(mut sessions) = self.0.try_lock() {
            let ids: Vec<_> = sessions
                .iter()
                .filter_map(|(id, s)| {
                    let browser = s.browser.as_ref()?;
                    if Arc::strong_count(browser) != 1 {
                        return None;
                    }
                    let idle = browser.try_lock().ok()?.expired(std::time::Instant::now());
                    let agent = s.agent.try_lock().ok()?;
                    let running = match agent.as_ref() {
                        Some(run) => run.result.try_lock().ok()?["status"] == "running",
                        None => false,
                    };
                    (idle && !running).then(|| id.clone())
                })
                .collect();
            for id in ids {
                if let Some(session) = sessions.get_mut(&id)
                    && let Some(browser) = session.close_preview()
                {
                    expired.push(browser);
                }
            }
        }
        drop(expired);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_clones_share_captures_and_close_cancels_navigation() {
        let page: Snapshot = serde_json::from_value(json!({
            "session_id":"test", "url":"http://localhost", "title":"Prueba",
            "width":1000, "height":700, "elements":[], "paint":[], "capabilities":[],
            "screenshot":"captura"
        }))
        .unwrap();
        let state = DesignState::default();
        let session = Session {
            root: PathBuf::from("/tmp"),
            preview_id: "owner".into(),
            generation: "test".into(),
            cancel: CancellationToken::new(),
            page: Some(Arc::new(page)),
            pending_capture: None,
            dynamic: false,
            browser: None,
            navigation: None,
            server: Arc::default(),
            agent: Arc::default(),
        };
        let copy = session.clone();
        assert!(Arc::ptr_eq(
            session.page.as_ref().unwrap(),
            copy.page.as_ref().unwrap()
        ));
        let mut preview = session.clone();
        preview.close_owned("old-owner");
        assert!(preview.page.is_some());
        preview.close_preview();
        assert!(preview.page.is_none());
        assert!(Arc::ptr_eq(&preview.agent, &session.agent));
        assert!(Arc::ptr_eq(&preview.server, &session.server));
        assert_eq!(preview.dynamic, session.dynamic);
        state.0.lock().unwrap().insert("test".into(), session);
        state.close();
        assert!(state.0.lock().unwrap().is_empty());
        assert!(copy.cancel.is_cancelled());
        assert_eq!(copy.page.unwrap().screenshot.as_deref(), Some("captura"));
    }
}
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
    if action == "poll"
        && !state
            .0
            .lock()
            .map_err(|e| e.to_string())?
            .contains_key(&project)
    {
        return Ok(Value::Null);
    }
    if action == "close" {
        let preview_id = data["preview_id"].as_str().ok_or("Vista previa requerida")?;
        let browser = {
            let mut sessions = state.0.lock().map_err(|e| e.to_string())?;
            sessions.get_mut(&project).and_then(|s| s.close_owned(preview_id))
        };
        tauri::async_runtime::spawn_blocking(move || drop(browser))
            .await
            .map_err(|e| e.to_string())?;
        return Ok(json!({"closed":true}));
    }
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("design-mode");
    std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    if action == "open" {
        let preview_id = data["preview_id"].as_str().filter(|id| !id.is_empty() && id.len() <= 200)
            .ok_or("Vista previa requerida")?.to_owned();
        let root = source::project_root(&PathBuf::from(
            data["repo"].as_str().ok_or("Repositorio requerido")?,
        ))?;
        let landing_path = source::landing_path(&root)?;
        {
            let mut sessions = state.0.lock().map_err(|e| e.to_string())?;
            if let Some(existing) = sessions.get_mut(&project)
                && existing.root == root
                && existing.dynamic == (data["engine"] == "cdp")
                && (!existing.dynamic || existing.browser.is_some())
            {
                existing.preview_id = preview_id.clone();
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
                    json!({"ready":true,"page":existing.page.as_deref(),"server_running":running,"agent":agent,"landing_path":landing_path,"reused":true}),
                );
            }
        }
        if let Some(existing) = state.0.lock().map_err(|e| e.to_string())?.get(&project)
            && (existing.root != root || existing.dynamic != (data["engine"] == "cdp"))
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
                tauri::async_runtime::spawn_blocking(move || ManagedBrowser::launch(&dir, false))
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
        if let Some(mut old) = sessions.remove(&project) {
            old.cancel.cancel();
            if old.root == root && old.dynamic == dynamic {
                old.browser = browser;
                old.preview_id = preview_id;
                old.navigation = navigation;
                old.cancel = CancellationToken::new();
                let old = sessions.entry(project).or_insert(old);
                let running = old.server.lock().map_err(|e| e.to_string())?.as_mut()
                    .map(DevServer::running).transpose()?.unwrap_or(false);
                let agent = old.agent.lock().map_err(|e| e.to_string())?.as_ref()
                    .map(|r| r.status()).unwrap_or(json!({"status":"idle"}));
                return Ok(
                    json!({"ready":true,"engine":if dynamic{"cdp"}else{"lodge-static"},"javascript":dynamic,"landing_path":landing_path,"server_running":running,"agent":agent}),
                );
            }
        }
        sessions.insert(
            project,
            Session {
                root,
                preview_id,
                generation: uuid::Uuid::new_v4().to_string(),
                cancel: CancellationToken::new(),
                page: None,
                pending_capture: None,
                dynamic,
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
            if s.dynamic && s.browser.is_none() {
                return Err(
                    "Vuelve a abrir el proyecto: la vista previa se cerró por inactividad".into(),
                );
            }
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
                browser
                    .lock()
                    .map_err(|e| e.to_string())?
                    .get(true)
                    .navigate(&url)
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
            s.page = Some(Arc::new(snap.clone()));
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
        if action == "poll" && session.browser.is_none() {
            return Ok(json!({"preview_closed":true}));
        }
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
            let b = b.get(operation != "poll");
            match operation.as_str() {
                "inspect" => b.inspect(args["point"].clone()),
                "tabs" => b.tabs(),
                "protection_status" | "protection_enabled" | "protection_rules"
                | "protection_reset" => {
                    match operation.as_str() {
                        "protection_enabled" => {
                            let enabled = args["enabled"]
                                .as_bool()
                                .ok_or("Estado de protección requerido")?;
                            b.protections.set_enabled(enabled);
                        }
                        "protection_rules" => {
                            let rules = args["rules"].as_str().ok_or("Filtros requeridos")?;
                            b.protections.set_rules(rules.to_owned())?;
                        }
                        "protection_reset" => b.protections.reset_counts(),
                        _ => {}
                    }
                    serde_json::to_value(b.protections.status()).map_err(|e| e.to_string())
                }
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
        drop(session.page);
        drop(session.pending_capture);
        if action == "inspect" {
            let mut value = result;
            let mut e: quimera_design_mode::inspection::Element =
                serde_json::from_value(value["element"].clone()).map_err(|e| e.to_string())?;
            let page = Arc::make_mut(s.page.as_mut().ok_or("Carga una página primero")?);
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
            s.pending_capture = Some(Arc::new(snap.clone()));
            return serde_json::to_value(snap).map_err(|e| e.to_string());
        }
        s.generation = uuid::Uuid::new_v4().to_string();
        snap.session_id = s.generation.clone();
        s.page = Some(Arc::new(snap.clone()));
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
                    (*page).clone(),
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
                            .get(true)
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
                    .iter()
                    .find(|e| u64::from(e.node) == node)
                    .cloned()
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
pub async fn export_design_capture(app: tauri::AppHandle, png: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        use base64::Engine;
        if png.len() > 48 * 1024 * 1024 {
            return Err("La captura supera el límite de 36 MiB".into());
        }
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(png)
            .map_err(|_| "Captura PNG inválida")?;
        let directory = app.path().download_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
        let path = directory.join(format!("quimera-capture-{}.png", uuid::Uuid::new_v4()));
        crate::capture_export::write_png(&path, &bytes)?;
        Ok(path.to_string_lossy().into_owned())
    })
    .await
    .map_err(|e| e.to_string())?
}
