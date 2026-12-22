//! Privileged bridge for the existing Lodge engine. Inspected pages never receive IPC.
use crate::browser_lifecycle::ManagedBrowser;
use quimera_browser_core::{
    basic_page::load_static_page,
    network::{NetworkClient, NetworkLimits},
};
use quimera_design_mode::{
    browser::NavigationControl,
    development::DevServer,
    static_server::StaticServer,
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
mod sesion;
mod nativa;
pub use nativa::avisos_nativos;
pub(crate) mod guardado;
mod operaciones;
use sesion::{Motor, NATIVA, Session};
pub use sesion::DesignState;

enum CdpResult {
    Value(Value),
    Snapshot(Snapshot),
    /// Muestra de un cambio: la página es la misma, solo cambia su imagen.
    Edit(Value, Snapshot),
    Empty,
}

/// Las mismas operaciones, con los mismos resultados, sobre la vista propia.
fn operar_nativa(v: &mut nativa::VistaNativa, operacion: &str, args: &Value, selector: Option<&str>) -> Result<CdpResult, String> {
    let id = || args["id"].as_str().ok_or("Pestaña requerida");
    Ok(match operacion {
        "inspect" => CdpResult::Value(v.inspect(&args["point"])?),
        "edit_preview" => { let (valor, snap) = v.preview_edit(&args["edit"])?; CdpResult::Edit(valor, snap) }
        "mark" => CdpResult::Value(v.marcar(&args["mark"])?),
        "still" => CdpResult::Value(v.quieta()?),
        "tabs" => CdpResult::Value(v.tabs()),
        "poll" => v.poll()?.map_or(CdpResult::Empty, CdpResult::Snapshot),
        "element_capture" => CdpResult::Snapshot(v.capture_element(selector.ok_or("Elemento requerido")?)?),
        "tab_new" => CdpResult::Snapshot(v.new_tab(args["url"].as_str().ok_or("URL requerida")?)?),
        "tab_switch" => CdpResult::Snapshot(v.switch_tab(id()?)?),
        "tab_close" => CdpResult::Snapshot(v.close_tab(id()?)?),
        "history_back" => CdpResult::Snapshot(v.go(-1)?),
        "history_forward" => CdpResult::Snapshot(v.go(1)?),
        "refresh" if args["photo"] == true => CdpResult::Snapshot(v.foto()?),
        "refresh" | "viewport" => CdpResult::Snapshot(v.vista()?),
        _ => return Err("El navegador de Quimera no necesita esta operación".into()),
    })
}

fn mismo_fotograma(prev: &Snapshot, next: &Snapshot) -> bool {
    prev.url == next.url
        && prev.title == next.title
        && prev.width == next.width
        && prev.height == next.height
        && prev.scroll_x == next.scroll_x
        && prev.scroll_y == next.scroll_y
        && prev.screenshot == next.screenshot
}

#[tauri::command]
pub async fn design_mode(
    app: tauri::AppHandle,
    window: tauri::Webview,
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
    if action == "preview_probe" {
        if !state.0.lock().map_err(|e| e.to_string())?.contains_key(&project) {
            return Ok(json!(false));
        }
        let url = reqwest::Url::parse(data["url"].as_str().ok_or("Dirección requerida")?)
            .map_err(|_| "Dirección inválida")?;
        if !matches!(url.scheme(), "http" | "https")
            || !matches!(url.host_str(), Some("127.0.0.1" | "[::1]" | "localhost"))
            || !url.username().is_empty() || url.password().is_some()
        {
            return Err("Se requiere una dirección HTTP local".into());
        }
        let client = reqwest::Client::builder()
            .no_proxy()
            .resolve_to_addrs("localhost", &["[::1]:0".parse().unwrap(), "127.0.0.1:0".parse().unwrap()])
            .redirect(reqwest::redirect::Policy::none())
            .timeout(std::time::Duration::from_millis(1200))
            .build().map_err(|e| e.to_string())?;
        return Ok(json!(client.head(url).send().await.is_ok()));
    }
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
    if action == "open" {
        let _opening = state.reserve_open(&project)?;
        let preview_id = data["preview_id"].as_str().filter(|id| !id.is_empty() && id.len() <= 200)
            .ok_or("Vista previa requerida")?.to_owned();
        let root = source::project_root(&PathBuf::from(
            data["repo"].as_str().ok_or("Repositorio requerido")?,
        ))?;
        crate::paquete_app::fuera_de_paquete(&root)?;
        crate::paquete_app::fuera_de_paquete(&directory)?;
        let landing_path = source::landing_path(&root)?;
        let (dev_command, dev_backend) = fiber_rs::arranque_proyecto::comandos_diseno(&root);
        // Lo que Diseño sabe iniciar cuenta aunque la detección general no lo reconozca.
        let dev_command = dev_command.or_else(|| quimera_design_mode::development::command(&root));
        let is_static = dev_command.is_none() && landing_path.is_some();
        {
            let mut sessions = state.0.lock().map_err(|e| e.to_string())?;
            if let Some(existing) = sessions.get_mut(&project)
                && existing.root == root
                && existing.dynamic == (data["engine"] == "cdp")
                && (!existing.dynamic || existing.browser.is_some())
            {
                existing.preview_id = preview_id.clone();
                let static_url = existing.static_url(is_static, landing_path.as_deref())?;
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
                    json!({"ready":true,"page":existing.page.as_deref(),"server_running":running,"agent":agent,"landing_path":landing_path,"reused":true,"static_url":static_url,"dev_command":dev_command,"dev_backend":dev_backend,"native":NATIVA && data["engine"] == "cdp"}),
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
        let static_server = if is_static { Some(StaticServer::start(&root)?) } else { None };
        let static_url = static_server.as_ref().map(|s| format!("{}{}", s.url, landing_path.as_deref().unwrap_or("/")));
        let marco = nativa::Marco::default();
        let browser = if data["engine"] == "cdp" && NATIVA {
            Some(Arc::new(Mutex::new(Motor::Nativa(nativa::VistaNativa::nueva(window.window(), marco.clone())))))
        } else if data["engine"] == "cdp" {
            fiber_rs::datos_locales::crear_directorio(&directory).map_err(|e| e.to_string())?;
            let dir = directory.clone();
            Some(Arc::new(Mutex::new(
                tauri::async_runtime::spawn_blocking(move || ManagedBrowser::launch(&dir).map(Motor::Cdp))
                    .await
                    .map_err(|e| e.to_string())??,
            )))
        } else {
            None
        };
        let navigation = browser
            .as_ref()
            .map(|b| b.lock().map(|b| b.navegacion()))
            .transpose()
            .map_err(|e| e.to_string())?;
        let dynamic = browser.is_some();
        let mut sessions = state.0.lock().map_err(|e| e.to_string())?;
        if let Some(mut old) = sessions.remove(&project) {
            old.cancel.cancel();
            old.static_server.lock().map_err(|e| e.to_string())?.take();
            if old.root == root && old.dynamic == dynamic {
                old.browser = browser;
                old.marco = marco;
                *old.static_server.lock().map_err(|e| e.to_string())? = static_server;
                old.preview_id = preview_id;
                old.navigation = navigation;
                old.cancel = CancellationToken::new();
                let old = sessions.entry(project).or_insert(old);
                let running = old.server.lock().map_err(|e| e.to_string())?.as_mut()
                    .map(DevServer::running).transpose()?.unwrap_or(false);
                let agent = old.agent.lock().map_err(|e| e.to_string())?.as_ref()
                    .map(|r| r.status()).unwrap_or(json!({"status":"idle"}));
                return Ok(
                    json!({"ready":true,"engine":if dynamic{"cdp"}else{"lodge-static"},"javascript":dynamic,"landing_path":landing_path,"server_running":running,"agent":agent,"static_url":static_url,"dev_command":dev_command,"dev_backend":dev_backend,"native":NATIVA && data["engine"] == "cdp"}),
                );
            }
        }
        sessions.insert(
            project,
            Session {
                root,
                marco,
                preview_id,
                generation: uuid::Uuid::new_v4().to_string(),
                cancel: CancellationToken::new(),
                page: None,
                pending_capture: None,
                dynamic,
                browser,
                navigation,
                server: Arc::new(Mutex::new(None)),
                static_server: Arc::new(Mutex::new(static_server)),
                agent: Arc::new(Mutex::new(None)),
            },
        );
        return Ok(
            json!({"ready":true,"engine":if dynamic{"cdp"}else{"lodge-static"},"javascript":dynamic,"landing_path":landing_path,"static_url":static_url,"dev_command":dev_command,"dev_backend":dev_backend,"native":NATIVA && data["engine"] == "cdp"}),
        );
    }
    // Va sin turno: un menú tiene que poder ocultar la página aunque esté cargando.
    if action == "layout" {
        let marco = state.0.lock().map_err(|e| e.to_string())?.get(&project).map(|s| s.marco.clone());
        if let Some(marco) = marco {
            tauri::async_runtime::spawn_blocking(move || marco.colocar(&data)).await.map_err(|e| e.to_string())??;
        }
        return Ok(Value::Null);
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
                match &mut *browser.lock().map_err(|e| e.to_string())? {
                    Motor::Cdp(b) => b.get(true).navigate(&url),
                    Motor::Nativa(v) => v.navigate(&url),
                }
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
        let snap = Arc::new(snap);
        {
            let mut sessions = state.0.lock().map_err(|e| e.to_string())?;
            let s = sessions.get_mut(&project).ok_or("Sesión cerrada")?;
            if s.generation != generation || cancel.is_cancelled() {
                return Err("Navegación reemplazada".into());
            }
            s.page = Some(Arc::clone(&snap));
        }
        app.emit(
            "browser:navigated",
            json!({"project_id":project,"session_id":generation}),
        )
        .map_err(|e| e.to_string())?;
        return serde_json::to_value(snap.as_ref()).map_err(|e| e.to_string());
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
        "edit_preview",
        "refresh",
        "input",
        "scroll",
        "scroll_end",
        "mark",
        "still",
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
        let result = tauri::async_runtime::spawn_blocking(move || -> Result<CdpResult, String> {
            let mut b = browser.lock().map_err(|e| e.to_string())?;
            let b = match &mut *b {
                Motor::Cdp(b) => b.get(operation != "poll"),
                Motor::Nativa(v) => return operar_nativa(v, &operation, &args, element_selector.as_deref()),
            };
            match operation.as_str() {
                "inspect" => b.inspect(args["point"].clone()).map(CdpResult::Value),
                "edit_preview" => b
                    .preview_edit(args["edit"].clone())
                    .map(|(value, snap)| CdpResult::Edit(value, snap)),
                "tabs" => b.tabs().map(CdpResult::Value),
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
                    serde_json::to_value(b.protections.status())
                        .map(CdpResult::Value)
                        .map_err(|e| e.to_string())
                }
                "viewport" => {
                    if let Some(ratio) = args["scale"].as_f64() {
                        b.set_scale(ratio);
                    }
                    b
                    .resize(
                        args["width"]
                            .as_u64()
                            .and_then(|v| u32::try_from(v).ok())
                            .ok_or("Ancho inválido")?,
                        args["height"]
                            .as_u64()
                            .and_then(|v| u32::try_from(v).ok())
                            .ok_or("Alto inválido")?,
                    )
                    .map(CdpResult::Snapshot)
                }
                "element_capture" => b
                    .capture_element(element_selector.as_deref().ok_or("Elemento requerido")?)
                    .map(CdpResult::Snapshot),
                "tab_new" => b
                    .new_tab(args["url"].as_str().ok_or("URL requerida")?)
                    .map(CdpResult::Snapshot),
                "tab_switch" => b
                    .switch_tab(args["id"].as_str().ok_or("Pestaña requerida")?)
                    .map(CdpResult::Snapshot),
                "tab_close" => b
                    .close_tab(args["id"].as_str().ok_or("Pestaña requerida")?)
                    .map(CdpResult::Snapshot),
                "history_back" => b.go(-1).map(CdpResult::Snapshot),
                "history_forward" => b.go(1).map(CdpResult::Snapshot),
                "poll" => Ok(match b.poll()? {
                    Some(snap) => CdpResult::Snapshot(snap),
                    None => CdpResult::Empty,
                }),
                "scroll" => b.scroll(&args).map(|image| CdpResult::Value(json!({"image":image}))),
                "scroll_end" => b.capture().map(|snap| CdpResult::Edit(Value::Null, snap)),
                "input" => b
                    .input(args["kind"].as_str().unwrap_or(""), args.clone())
                    .map(CdpResult::Snapshot),
                _ => b.capture().map(CdpResult::Snapshot),
            }
        })
        .await
        .map_err(|e| e.to_string())??;
        let result = match result {
            CdpResult::Empty => return Ok(Value::Null),
            CdpResult::Value(value) if matches!(action.as_str(), "tabs" | "scroll" | "mark" | "still") || action.starts_with("protection_") => {
                return Ok(value);
            }
            other => other,
        };
        let mut sessions = state.0.lock().map_err(|e| e.to_string())?;
        let s = sessions.get_mut(&project).ok_or("Sesión cerrada")?;
        if s.generation != session.generation {
            return Err("Sesión reemplazada".into());
        }
        drop(session.page);
        drop(session.pending_capture);
        match result {
            CdpResult::Value(mut value) => {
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
            CdpResult::Edit(value, mut snap) => {
                // Se conserva la selección: quien edita sigue sobre el mismo elemento.
                let previa = s.page.as_deref().ok_or("Carga una página primero")?;
                snap.session_id = s.generation.clone();
                snap.elements = previa.elements.clone();
                let snap = Arc::new(snap);
                s.page = Some(Arc::clone(&snap));
                return Ok(json!({"result":value,"page":snap.as_ref()}));
            }
            CdpResult::Snapshot(mut snap) => {
                if action == "element_capture" {
                    snap.session_id = uuid::Uuid::new_v4().to_string();
                    let snap = Arc::new(snap);
                    s.pending_capture = Some(Arc::clone(&snap));
                    return serde_json::to_value(snap.as_ref()).map_err(|e| e.to_string());
                }
                if action == "poll"
                    && s.page.as_deref().is_some_and(|prev| mismo_fotograma(prev, &snap))
                {
                    return Ok(Value::Null);
                }
                if action != "poll" {
                    s.generation = uuid::Uuid::new_v4().to_string();
                }
                snap.session_id = s.generation.clone();
                let snap = Arc::new(snap);
                s.page = Some(Arc::clone(&snap));
                return serde_json::to_value(snap.as_ref()).map_err(|e| e.to_string());
            }
            CdpResult::Empty => return Ok(Value::Null),
        }
    }
    // Una página de proyecto a la vez: las otras se cierran y vuelven a iniciar al entrar a ellas.
    if action == "server_start" {
        let otras: Vec<_> = state.0.lock().map_err(|e| e.to_string())?.iter()
            .filter(|(id, _)| **id != project).map(|(_, s)| s.server.clone()).collect();
        tauri::async_runtime::spawn_blocking(move || {
            for servidor in otras { drop(servidor.lock().unwrap_or_else(|e| e.into_inner()).take()); }
        }).await.map_err(|e| e.to_string())?;
    }
    let app_handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        operaciones::ejecutar(app_handle, directory, project, session, action, data)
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
        fiber_rs::datos_locales::crear_directorio(&directory).map_err(|e| e.to_string())?;
        let path = directory.join(format!("quimera-capture-{}.png", uuid::Uuid::new_v4()));
        crate::capture_export::write_png(&path, &bytes)?;
        Ok(path.to_string_lossy().into_owned())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot_prueba(screenshot: &str, scroll_y: f32) -> Snapshot {
        serde_json::from_value(json!({
            "session_id": "s1",
            "url": "http://localhost:3000",
            "title": "Prueba",
            "width": 1280.0,
            "height": 720.0,
            "elements": [],
            "paint": [],
            "capabilities": [],
            "screenshot": screenshot,
            "scroll_x": 0.0,
            "scroll_y": scroll_y
        }))
        .unwrap()
    }

    #[test]
    fn mismo_fotograma_detecta_cambios_y_omisiones() {
        let a = snapshot_prueba("AAA", 0.0);
        let mut b = snapshot_prueba("AAA", 0.0);
        b.session_id = "s2".into();
        assert!(mismo_fotograma(&a, &b));

        let c = snapshot_prueba("BBB", 0.0);
        assert!(!mismo_fotograma(&a, &c));

        let d = snapshot_prueba("AAA", 120.0);
        assert!(!mismo_fotograma(&a, &d));
    }
}
