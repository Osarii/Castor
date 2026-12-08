//! Vistas hijas nativas, sin capturas ni procesos externos.
use serde_json::{Value, json};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU64, Ordering},
};
use tauri::{LogicalPosition, LogicalSize, Manager, Webview};

#[derive(Default)]
struct Session {
    owner: String,
    sequence: u64,
    tabs: Vec<Webview>,
    active: usize,
    shown: bool,
}

#[derive(Clone, Default)]
pub struct InternetState(Arc<Mutex<Session>>, Arc<AtomicU64>);

impl InternetState {
    pub fn close(&self) {
        self.invalidate();
        let tabs = {
            let mut session = self.0.lock().unwrap_or_else(|e| e.into_inner());
            std::mem::take(&mut *session).tabs
        };
        for tab in tabs {
            hide(&tab);
            let _ = tab.close();
        }
    }

    pub fn invalidate(&self) -> u64 {
        self.1.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn close_invalidated(&self, generation: u64) {
        let tabs = {
            let mut session = self.0.lock().unwrap_or_else(|e| e.into_inner());
            if self.1.load(Ordering::SeqCst) == generation {
                std::mem::take(&mut *session).tabs
            } else {
                Vec::new()
            }
        };
        for tab in tabs {
            hide(&tab);
            let _ = tab.close();
        }
    }

    pub fn hide_if_minimized(&self, window: &tauri::Window) {
        let mut session = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if window.is_minimized().unwrap_or(true) || !window.is_visible().unwrap_or(false) {
            hide_all(&mut session);
        }
    }
}

fn hide_all(session: &mut Session) {
    for tab in &session.tabs {
        hide(tab);
    }
    session.shown = false;
}

fn hide(tab: &Webview) {
    // En macOS sale del modo dentro del panel antes de ocultar la vista hija.
    let _ = tab.eval("if(document.fullscreenElement)document.exitFullscreen().catch(()=>{});document.querySelectorAll('video').forEach(v=>{if(v.webkitDisplayingFullscreen)v.webkitExitFullscreen?.()});");
    if let Err(error) = tab.hide() {
        log::warn!("No se pudo ocultar la vista de Internet: {error}");
        let _ = tab.close();
    }
}

fn snapshot(session: &Session) -> Value {
    let tabs: Vec<_> = session
        .tabs
        .iter()
        .enumerate()
        .map(|(i, tab)| {
            let url = tab.url().map(|u| u.to_string()).unwrap_or_default();
            json!({"id":tab.label(), "title":url, "url":url, "active":i == session.active})
        })
        .collect();
    json!({"url": tabs.get(session.active).map(|t| &t["url"]), "tabs":tabs})
}

fn bounds(data: &Value) -> Result<tauri::Rect, String> {
    let number = |key: &str| {
        data[key]
            .as_f64()
            .filter(|n| n.is_finite() && *n >= 0. && *n <= 20000.)
            .ok_or_else(|| "Tamaño de vista inválido".to_string())
    };
    let (x, y, width, height) = (
        number("x")?,
        number("y")?,
        number("width")?,
        number("height")?,
    );
    if width < 1. || height < 1. {
        return Err("Tamaño de vista inválido".into());
    }
    Ok(tauri::Rect {
        position: LogicalPosition::new(x, y).into(),
        size: LogicalSize::new(width, height).into(),
    })
}

#[tauri::command]
pub async fn internet_browser(
    window: tauri::Webview,
    state: tauri::State<'_, InternetState>,
    action: String,
    data: Value,
) -> Result<Value, String> {
    if window.label() != "main" {
        return Err("Acceso exclusivo de Quimera".into());
    }
    navegador(window, state, action, data).await
}

#[tauri::command]
pub async fn escritorio_navegador(
    window: tauri::Webview,
    state: tauri::State<'_, InternetState>,
    action: String,
    data: Value,
) -> Result<Value, String> {
    if window.label() != "navegador" {
        return Err("Acceso exclusivo de la ventana Navegador".into());
    }
    navegador(window, state, action, data).await
}

async fn navegador(
    window: tauri::Webview,
    state: tauri::State<'_, InternetState>,
    action: String,
    data: Value,
) -> Result<Value, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        if action == "reset" {
            state.close();
            // También recoge vistas cuya creación falló antes de registrarlas en Session.
            for (label, tab) in window.app_handle().webviews() {
                if label.starts_with("internet-") {
                    hide(&tab);
                    let _ = tab.close();
                }
            }
            return Ok(json!(state.1.load(Ordering::SeqCst)));
        }
        let owner = data["session"].as_str().ok_or("Sesión requerida")?;
        uuid::Uuid::parse_str(owner).map_err(|_| "Sesión inválida")?;
        let mut session = state.0.lock().map_err(|e| e.to_string())?;
        if data["generation"].as_u64() != Some(state.1.load(Ordering::SeqCst)) {
            return Err("Interfaz de navegador recargada".into());
        }
        if action == "open" && owner != session.owner {
            claim(
                &mut session,
                data["sequence"]
                    .as_u64()
                    .ok_or("Orden de sesión requerido")?,
            )?;
        } else if owner != session.owner && action != "close" {
            return Err("Sesión de navegador cerrada".into());
        }
        let result = operate(&window, &mut session, &action, &data, owner);
        if result.is_err() || data["generation"].as_u64() != Some(state.1.load(Ordering::SeqCst)) {
            hide_all(&mut session);
        }
        result
    })
    .await
    .map_err(|e| e.to_string())?
}

fn claim(session: &mut Session, sequence: u64) -> Result<(), String> {
    if sequence <= session.sequence {
        return Err("Sesión de navegador sustituida".into());
    }
    session.sequence = sequence;
    Ok(())
}

fn operate(
    window: &Webview,
    session: &mut Session,
    action: &str,
    data: &Value,
    owner: &str,
) -> Result<Value, String> {
    if action == "close" {
        if session.owner == owner {
            for tab in session.tabs.drain(..) {
                hide(&tab);
                let _ = tab.close();
            }
            *session = Session {
                sequence: session.sequence,
                ..Default::default()
            };
        }
        return Ok(Value::Null);
    }
    if session.owner != owner {
        if action != "open" {
            return Err("Sesión de navegador cerrada".into());
        }
        for tab in session.tabs.drain(..) {
            hide(&tab);
            let _ = tab.close();
        }
        *session = Session {
            owner: owner.into(),
            sequence: session.sequence,
            ..Default::default()
        };
    }
    let result = match action {
        "open" | "poll" => return Ok(snapshot(&session)),
        "navigate" | "tab_new" => {
            let url =
                crate::internet_policy::url(data["url"].as_str().ok_or("Dirección requerida")?)?;
            if action == "tab_new" || session.tabs.is_empty() {
                if session.tabs.len() >= 12 {
                    return Err("Cierra una pestaña antes de abrir otra (máximo 12).".into());
                }
                let label = format!("internet-{}", uuid::Uuid::new_v4());
                let view =
                    crate::internet_policy::builder(window.app_handle().clone(), &label, url);
                // add_child espera al hilo de interfaz: este comando debe seguir siendo async.
                let tab = window
                    .window()
                    .add_child(
                        view,
                        LogicalPosition::new(-10000., -10000.),
                        LogicalSize::new(1., 1.),
                    )
                    .map_err(|e| e.to_string())?;
                if let Err(error) = tab.hide() {
                    let _ = tab.close();
                    return Err(error.to_string());
                }
                if let Some(old) = session.tabs.get(session.active) {
                    hide(old);
                }
                session.tabs.push(tab);
                session.active = session.tabs.len() - 1;
                session.shown = false;
                Ok(())
            } else {
                session.tabs[session.active].navigate(url)
            }
        }
        "tab_switch" | "tab_close" => {
            let index = session
                .tabs
                .iter()
                .position(|t| Some(t.label()) == data["id"].as_str())
                .ok_or("Pestaña cerrada")?;
            if action == "tab_close" {
                let was_active = index == session.active;
                hide(&session.tabs[index]);
                session.tabs[index].close().map_err(|e| e.to_string())?;
                session.tabs.remove(index);
                if was_active {
                    session.shown = false;
                }
                if index < session.active {
                    session.active -= 1;
                }
                session.active = session.active.min(session.tabs.len().saturating_sub(1));
            } else {
                hide(&session.tabs[session.active]);
                session.active = index;
                session.shown = false;
            }
            Ok(())
        }
        "layout" => {
            if let Some(tab) = session.tabs.get(session.active) {
                if data["visible"] == true
                    && (session.shown
                        || (window.window().is_visible().unwrap_or(false)
                            && !window.window().is_minimized().unwrap_or(true)))
                {
                    tab.set_bounds(bounds(data)?).map_err(|e| e.to_string())?;
                    if !session.shown {
                        tab.show().map_err(|e| e.to_string())?;
                        session.shown = true;
                    }
                    Ok(())
                } else {
                    if session.shown {
                        hide_all(session);
                    }
                    Ok(())
                }
            } else {
                Ok(())
            }
        }
        "history_back" | "history_forward" | "reload" | "focus" => {
            let tab = session
                .tabs
                .get(session.active)
                .ok_or("Abre primero una página")?;
            match action {
                "history_back" => tab.eval("history.back()"),
                "history_forward" => tab.eval("history.forward()"),
                "reload" => tab.reload(),
                _ => tab.set_focus(),
            }
        }
        _ => return Err("Acción de navegación desconocida".into()),
    };
    result.map_err(|e| e.to_string())?;
    if action == "layout" {
        return Ok(Value::Null);
    }
    Ok(snapshot(&session))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_bounds_before_showing() {
        let valid = json!({"x": 1.5, "y": 10, "width": 800, "height": 450});
        assert!(bounds(&valid).is_ok());
        for (key, value) in [
            ("x", json!(-1)),
            ("y", json!(20001)),
            ("width", json!(0)),
            ("height", Value::Null),
            ("width", json!("800")),
        ] {
            let mut invalid = valid.clone();
            invalid[key] = value;
            assert!(bounds(&invalid).is_err(), "{invalid}");
        }
    }

    #[test]
    fn delayed_cleanup_cannot_destroy_a_new_session() {
        let state = InternetState::default();
        let old = state.invalidate();
        state.close();
        state.0.lock().unwrap().owner = "nueva".into();
        state.close_invalidated(old);
        assert_eq!(state.0.lock().unwrap().owner, "nueva");
        let current = state.invalidate();
        state.close_invalidated(current);
        assert!(state.0.lock().unwrap().owner.is_empty());
    }

    #[test]
    fn old_open_cannot_replace_a_newer_or_closed_panel() {
        let mut session = Session::default();
        claim(&mut session, 2).unwrap();
        assert!(claim(&mut session, 1).is_err());
        assert!(claim(&mut session, 2).is_err());
        assert!(claim(&mut session, 3).is_ok());
    }
}
