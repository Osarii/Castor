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
        || url.host_str().is_some_and(host_local)
    {
        return Err("Solo se admiten direcciones HTTP/HTTPS sin credenciales.".into());
    }
    Ok(url)
}

fn host_local(host: &str) -> bool {
    let host = host.trim_end_matches('.');
    if host == "localhost" || host.ends_with(".localhost") { return true; }
    match host.trim_start_matches('[').trim_end_matches(']').parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(ip)) => ipv4_local(ip),
        Ok(std::net::IpAddr::V6(ip)) => ip.is_loopback() || ip.is_unspecified()
            || (ip.segments()[0] & 0xfe00) == 0xfc00
            || (ip.segments()[0] & 0xffc0) == 0xfe80
            || ip.to_ipv4_mapped().is_some_and(ipv4_local),
        Err(_) => false,
    }
}

fn ipv4_local(ip: std::net::Ipv4Addr) -> bool {
    ip.is_loopback() || ip.is_private() || ip.is_link_local() || ip.is_unspecified()
        || ip.is_broadcast() || ip.is_multicast() || (ip.octets()[0] == 100 && (64..=127).contains(&ip.octets()[1]))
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
        for valid in ["https://example.org/a?q=b", "https://8.8.8.8/"] {
            assert!(url(valid).is_ok());
        }
        for invalid in [
            "http://localhost:8080/", "http://localhost./", "http://a.ipc.localhost/",
            "http://127.1/", "http://10.1.2.3/", "http://172.16.0.1/", "http://192.168.0.1/",
            "http://169.254.169.254/", "http://[::1]/", "http://[::ffff:127.0.0.1]/",
            "http://[fc00::1]/", "http://[fe80::1]/",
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
