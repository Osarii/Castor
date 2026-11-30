//! Vistas hijas nativas, sin capturas ni procesos externos.
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tauri::{LogicalPosition, LogicalSize, Manager, Webview};

#[derive(Default)]
struct Session {
    owner: String,
    tabs: Vec<Webview>,
    active: usize,
}

#[derive(Clone, Default)]
pub struct InternetState(Arc<Mutex<Session>>);

impl InternetState {
    pub fn close(&self) {
        let tabs = {
            let mut session = self.0.lock().unwrap_or_else(|e| e.into_inner());
            std::mem::take(&mut *session).tabs
        };
        for tab in tabs {
            let _ = tab.close();
        }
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
    let owner = data["session"].as_str().ok_or("Sesión requerida")?;
    uuid::Uuid::parse_str(owner).map_err(|_| "Sesión inválida")?;
    let mut session = state.0.lock().map_err(|e| e.to_string())?;
    if action == "close" {
        if session.owner == owner {
            for tab in session.tabs.drain(..) {
                let _ = tab.close();
            }
            *session = Session::default();
        }
        return Ok(Value::Null);
    }
    if session.owner != owner {
        if action != "open" {
            return Err("Sesión de navegador cerrada".into());
        }
        for tab in session.tabs.drain(..) {
            let _ = tab.close();
        }
        *session = Session {
            owner: owner.into(),
            ..Default::default()
        };
    }
    let result = match action.as_str() {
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
                tab.hide().map_err(|e| e.to_string())?;
                if let Some(old) = session.tabs.get(session.active) {
                    old.hide().map_err(|e| e.to_string())?;
                }
                session.tabs.push(tab);
                session.active = session.tabs.len() - 1;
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
                session.tabs[index].close().map_err(|e| e.to_string())?;
                session.tabs.remove(index);
                if index < session.active {
                    session.active -= 1;
                }
                session.active = session.active.min(session.tabs.len().saturating_sub(1));
            } else {
                session.tabs[session.active]
                    .hide()
                    .map_err(|e| e.to_string())?;
                session.active = index;
            }
            Ok(())
        }
        "layout" => {
            if let Some(tab) = session.tabs.get(session.active) {
                if data["visible"] == true {
                    let number = |key: &str| {
                        data[key]
                            .as_f64()
                            .filter(|n| n.is_finite() && *n >= 0. && *n <= 20000.)
                            .ok_or("Tamaño de vista inválido")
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
                    tab.set_bounds(tauri::Rect {
                        position: LogicalPosition::new(x, y).into(),
                        size: LogicalSize::new(width, height).into(),
                    })
                    .map_err(|e| e.to_string())?;
                    tab.show()
                } else {
                    tab.hide()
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
            match action.as_str() {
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
