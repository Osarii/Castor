use crate::browser_lifecycle::ManagedBrowser;
use quimera_design_mode::{static_server::StaticServer, store::Store};
use std::path::Path;

pub(crate) fn comprobar_vista(url: &str) -> Result<(), String> {
    comprobar_http(url, 400)
}

pub(crate) fn comprobar_endpoint(url: &str) -> Result<(), String> {
    comprobar_http(url, 300)
}

fn comprobar_http(url: &str, limite: u16) -> Result<(), String> {
    let resultado = std::process::Command::new("/usr/bin/curl")
        .args(["-q", "--noproxy", "*", "--globoff", "--silent", "--show-error", "--fail",
            "--output", "/dev/null", "--write-out", "%{http_code}", "--max-time", "3", url])
        .output().map_err(|e| e.to_string())?;
    let estado = String::from_utf8_lossy(&resultado.stdout);
    if resultado.status.success() && estado.parse::<u16>().is_ok_and(|n| (200..limite).contains(&n)) {
        return Ok(());
    }
    let detalle = fiber_rs::runner::diagnostic_text(&String::from_utf8_lossy(&resultado.stderr), 500);
    Err(if detalle.is_empty() { format!("El servidor respondió HTTP {estado}.") } else { detalle })
}

pub(crate) fn capturar(
    directorio: &Path, repo: &Path, proyecto: &str, ruta: &str, origen: Option<&str>, momento: &str,
) -> Result<String, String> {
    fiber_rs::datos_locales::crear_directorio(directorio).map_err(|e| e.to_string())?;
    let servidor = if origen.is_none() { Some(StaticServer::start(repo)?) } else { None };
    let base = origen.or_else(|| servidor.as_ref().map(|s| s.url.as_str())).ok_or("Falta la URL local")?;
    let url = format!("{base}{}", fiber_rs::planificacion_fases::codificar_ruta_url(ruta));
    let estado = std::process::Command::new("/usr/bin/curl")
        .args(["-q", "--noproxy", "*", "--globoff", "--silent", "--fail", "--head", "--max-time", "3", &url])
        .output().map_err(|e| e.to_string())?;
    if !estado.status.success() {
        return Err(format!("La ruta {ruta} no respondió correctamente. Revisa la ruta declarada y el servidor de la fase."));
    }
    let mut navegador = ManagedBrowser::launch(directorio).map_err(|e| {
        format!("{} No se pudo abrir el navegador de Diseño. Revisa su instalación. {e}", fiber_rs::arranque_proyecto::PREFIJO_ENTORNO)
    })?;
    let mut captura = navegador.get(true).navigate(&url)?;
    if captura.screenshot.is_none() {
        return Err(format!("Diseño no obtuvo una imagen de {ruta}. Comprueba que la vista renderice sin errores."));
    }
    captura.elements = elementos_visuales(navegador.get(true));
    captura.url = ruta.to_owned();
    let store = Store::open(&directorio.join("annotations.sqlite"))?;
    if momento == "despues" {
        let mut movil = navegador.get(true).resize(390, 844)?;
        movil.elements = elementos_visuales(navegador.get(true));
        movil.url = ruta.to_owned();
        let id = store.save_capture(proyecto, movil, vec![], format!("Fase móvil · {ruta}"))?.id;
        captura.capabilities.push(format!("captura-movil:{id}"));
    }
    Ok(store.save_capture(proyecto, captura, vec![], format!("Fase {momento} · {ruta}"))?.id)
}

fn elementos_visuales(browser: &mut quimera_design_mode::browser::Browser) -> Vec<quimera_design_mode::inspection::Element> {
    ["body", "header", "main", "h1", "form", "button", "[role=alert]", "[data-quimera-error]", "vite-error-overlay"]
        .into_iter().filter_map(|selector| browser.select(serde_json::json!({"selector":selector})).ok())
        .filter(|e| e.rect.width > 0.0 && e.rect.height > 0.0
            && e.computed.get("opacity").is_none_or(|v| v != "0"))
        .collect()
}

pub(crate) fn leer_captura_auditoria(
    directorio: &Path, proyecto: &str, id: &str,
) -> Result<fiber_rs::evidencia_fase::CapturaAuditoria, String> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let store = Store::open(&directorio.join("annotations.sqlite"))?;
    let capturas = store.captures(proyecto)?;
    let captura = &capturas.iter().find(|c| c.id == id)
        .ok_or("No se encontró la captura registrada para la auditoría.")?.original;
    let movil = captura.capabilities.iter().find_map(|c| c.strip_prefix("captura-movil:"))
        .and_then(|id| capturas.iter().find(|c| c.id == id)).map(|c| &c.original);
    let leer_png = |vista: &quimera_design_mode::inspection::Snapshot| {
        STANDARD.decode(vista.screenshot.as_ref().ok_or("La captura registrada no contiene una imagen.")?)
            .map_err(|e| e.to_string())
    };
    let png = leer_png(captura)?;
    let png_movil = movil.map(leer_png).transpose()?;
    let rasgos = serde_json::json!({
        "escritorio": rasgos_captura(captura, &png),
        "movil": movil.zip(png_movil.as_ref()).map(|(c, bytes)| rasgos_captura(c, bytes)),
    });
    let defecto = [Some(captura), movil].into_iter().flatten().find_map(defecto_visible);
    Ok(fiber_rs::evidencia_fase::CapturaAuditoria { png, png_movil, rasgos, defecto })
}

fn defecto_visible(captura: &quimera_design_mode::inspection::Snapshot) -> Option<String> {
    for e in &captura.elements {
        if e.tag == "vite-error-overlay" || e.attributes.get("role").is_some_and(|v| v == "alert")
            && crate::cierre_proyecto::indicio_error(&e.text)
        {
            return Some(format!("La interfaz muestra un error en {}. {}", e.selector, e.text));
        }
    }
    let formulario = captura.elements.iter().any(|e| e.tag == "form");
    let hay_css = captura.elements.iter().any(|e| {
        e.details.pointer("/styles/rules").and_then(serde_json::Value::as_array).is_some_and(|r| !r.is_empty())
        || e.details.pointer("/styles/inline").and_then(serde_json::Value::as_object).is_some_and(|r| !r.is_empty())
    });
    let cuerpo_predeterminado = captura.elements.iter().find(|e| e.tag == "body").is_some_and(|e| {
        e.computed.get("margin").is_some_and(|m| m == "8px")
            && e.computed.get("font-family").is_some_and(|f| f.contains("Times New Roman"))
    });
    (formulario && cuerpo_predeterminado && !hay_css).then(|| {
        "La captura muestra un formulario con controles y composición predeterminados del navegador. Aplica la identidad y jerarquía de la guía web.".into()
    })
}

fn rasgos_captura(vista: &quimera_design_mode::inspection::Snapshot, png: &[u8]) -> serde_json::Value {
    let colores = tauri::image::Image::from_bytes(png).ok().map(|img| {
        let mut histograma = std::collections::BTreeMap::new();
        for px in img.rgba().chunks_exact(4).step_by(29) {
            let rgb = (px[0] & 0xf0, px[1] & 0xf0, px[2] & 0xf0);
            *histograma.entry(rgb).or_insert(0usize) += 1;
        }
        let mut colores: Vec<_> = histograma.into_iter().collect();
        colores.sort_unstable_by_key(|&(_, n)| std::cmp::Reverse(n));
        colores.into_iter().take(6).map(|((r, g, b), n)| {
            serde_json::json!({"rgb_aproximado":format!("#{r:02x}{g:02x}{b:02x}"), "muestras":n})
        }).collect::<Vec<_>>()
    });
    serde_json::json!({
        "ancho": vista.width, "alto": vista.height, "colores": colores,
        "elementos": vista.elements.iter().map(|e| serde_json::json!({
            "selector": e.selector, "dimensiones": e.rect, "estilos": e.computed,
            "texto_visible": e.text.chars().take(120).collect::<String>(),
        })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requiere loopback y el navegador CDP de Diseño"]
    fn html_temporal_guarda_un_par_de_imagenes() {
        let dir = std::env::temp_dir().join(format!("captura-fase-{}", uuid::Uuid::new_v4()));
        let repo = dir.join("repo");
        let datos = dir.join("diseno");
        fiber_rs::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let par = ["antes", "despues"].map(|momento| {
            std::fs::write(repo.join("index.html"), format!("<h1>{momento}</h1>")).unwrap();
            capturar(&datos, &repo, "temporal", "/", None, momento)
        });
        let imagenes = par.iter().all(Result::is_ok).then(|| Store::open(&datos.join("annotations.sqlite"))
            .and_then(|s| s.captures("temporal")).unwrap());
        std::fs::remove_dir_all(dir).unwrap();
        assert!(par.iter().all(Result::is_ok), "{par:?}");
        let imagenes = imagenes.unwrap();
        assert_eq!(imagenes.len(), 2);
        assert_ne!(imagenes[0].original.screenshot, imagenes[1].original.screenshot);
    }
}
