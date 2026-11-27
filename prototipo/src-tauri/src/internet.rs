//! Internet uses an isolated browser profile, with no project files or agent actions.
use crate::browser_lifecycle::ManagedBrowser;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tauri::Manager;

#[derive(Clone, Default)]
pub struct InternetState(Arc<Mutex<Option<(String, ManagedBrowser)>>>);

impl InternetState {
    pub fn close(&self) {
        let old = self.0.lock().unwrap_or_else(|e| e.into_inner()).take();
        drop(old);
    }

    pub fn expire(&self) {
        let old = if let Ok(mut slot) = self.0.try_lock() {
            if slot
                .as_ref()
                .is_some_and(|(_, b)| b.expired(std::time::Instant::now()))
            {
                slot.take()
            } else {
                None
            }
        } else {
            None
        };
        drop(old);
    }
}

#[tauri::command]
pub async fn internet_browser(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    state: tauri::State<'_, InternetState>,
    action: String,
    data: Value,
) -> Result<Value, String> {
    if window.label() != "main" {
        return Err("Acceso exclusivo de Quimera".into());
    }
    let root = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("internet-browser");
    let owner = data["session"]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 100)
        .ok_or("Sesión requerida")?
        .to_owned();
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut slot = state.0.lock().map_err(|e| e.to_string())?;
        if action == "close" {
            if slot.as_ref().is_some_and(|(id, _)| id == &owner) {
                *slot = None;
            }
            return Ok(json!(null));
        }
        if action == "poll" && slot.is_none() {
            return Ok(Value::Null);
        }
        if (action == "open" && !slot.as_ref().is_some_and(|(id, _)| id == &owner))
            || (action == "navigate" && slot.is_none())
        {
            std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
            // Release the previous session even if the replacement fails to launch.
            *slot = None;
            *slot = Some((owner.clone(), ManagedBrowser::launch(&root, true)?));
        }
        let (id, browser) = slot.as_mut().ok_or("Abre primero el navegador")?;
        if id != &owner {
            return Err("Sesión de navegador cerrada".into());
        }
        let browser = browser.get(action != "poll");
        let target = || data["url"].as_str().ok_or("Dirección requerida");
        match action.as_str() {
            "open" => Ok(json!({"ready":true})),
            "navigate" => {
                serde_json::to_value(browser.navigate(target()?)?).map_err(|e| e.to_string())
            }
            "tabs" => browser.tabs(),
            "tab_new" => {
                serde_json::to_value(browser.new_tab(target()?)?).map_err(|e| e.to_string())
            }
            "tab_switch" => serde_json::to_value(
                browser.switch_tab(data["id"].as_str().ok_or("Pestaña requerida")?)?,
            )
            .map_err(|e| e.to_string()),
            "tab_close" => serde_json::to_value(
                browser.close_tab(data["id"].as_str().ok_or("Pestaña requerida")?)?,
            )
            .map_err(|e| e.to_string()),
            "history_back" => serde_json::to_value(browser.go(-1)?).map_err(|e| e.to_string()),
            "history_forward" => serde_json::to_value(browser.go(1)?).map_err(|e| e.to_string()),
            "input" => serde_json::to_value(browser.input(
                data["kind"].as_str().ok_or("Entrada requerida")?,
                data.clone(),
            )?)
            .map_err(|e| e.to_string()),
            "poll" => serde_json::to_value(browser.poll()?).map_err(|e| e.to_string()),
            _ => Err("Acción de navegación desconocida".into()),
        }
    })
    .await
    .map_err(|e| e.to_string())?
}
