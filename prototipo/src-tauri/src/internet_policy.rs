//! Política exclusiva de Internet. No modifica el motor de diseño.
use tauri::{
    Manager, Url, WebviewUrl,
    webview::{NewWindowResponse, PermissionResponse, WebviewBuilder},
};

pub fn url(value: &str) -> Result<Url, String> {
    let url = Url::parse(value).map_err(|_| "Dirección inválida")?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.host_str().is_some_and(|host| {
            host == "tauri.localhost"
                || host == "ipc.localhost"
                || host.ends_with(".tauri.localhost")
        })
    {
        return Err("Solo se admiten direcciones HTTP/HTTPS sin credenciales.".into());
    }
    Ok(url)
}

pub fn builder(app: tauri::AppHandle, label: &str, target: Url) -> WebviewBuilder<tauri::Wry> {
    let opener = label.to_owned();
    let builder = WebviewBuilder::new(label, WebviewUrl::External(target))
        .incognito(true)
        .disable_drag_drop_handler();
    #[cfg(target_os = "macos")]
    let builder = builder.initialization_script_for_all_frames(include_str!("internet_fullscreen.js"));
    #[cfg(not(target_os = "macos"))]
    let builder = builder.initialization_script_for_all_frames("document.addEventListener('visibilitychange',()=>{if(document.hidden){if(document.fullscreenElement)document.exitFullscreen().catch(()=>{});document.querySelectorAll('video').forEach(v=>{if(v.webkitDisplayingFullscreen)v.webkitExitFullscreen?.()});}});");
    builder
        .on_navigation(|target| url(target.as_str()).is_ok())
        .on_new_window(move |target, _| {
            // Los enlaces con target=_blank permanecen en la vista aislada actual.
            if url(target.as_str()).is_ok() {
                if let Some(view) = app.get_webview(&opener) {
                    let _ = view.navigate(target);
                }
            }
            NewWindowResponse::Deny
        })
        .on_download(|_, _| false)
        .on_permission_request(|_, _| PermissionResponse::Deny)
        .on_web_resource_request(|_, response| {
            // El protocolo de recursos de Quimera tampoco sirve archivos a esta vista.
            *response.status_mut() = tauri::http::StatusCode::FORBIDDEN;
            *response.body_mut() = std::borrow::Cow::Borrowed(&[]);
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_web_addresses_without_credentials_or_app_protocols() {
        for valid in ["https://example.org/a?q=b", "http://localhost:8080/"] {
            assert!(url(valid).is_ok());
        }
        for invalid in [
            "file:///etc/passwd",
            "javascript:alert(1)",
            "data:text/html,a",
            "tauri://localhost/",
            "https://tauri.localhost/",
            "http://ipc.localhost/",
            "https://a:b@example.org/",
            "about:blank",
        ] {
            assert!(url(invalid).is_err(), "{invalid}");
        }
    }
    #[test]
    fn capabilities_are_exclusive_to_the_main_webview() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../capabilities/default.json")).unwrap();
        assert!(config.get("windows").is_none());
        assert!(config.get("remote").is_none());
        assert_eq!(config["webviews"], serde_json::json!(["main"]));
    }
}
