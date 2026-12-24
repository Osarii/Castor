//! Capturas de una fase para el teléfono: de solo lectura y con un tamaño acotado.

use std::io::Cursor;
use std::path::Path;

use base64::{engine::general_purpose::STANDARD, Engine};
use fiber_rs::resumen_movil::{CapturaMovil, CapturaRegistrada};
use image::{imageops::FilterType, ImageFormat, ImageReader};
use quimera_design_mode::{captures::Capture, store::Store};

/// Ancho de la pantalla del iPhone más grande, en píxeles.
const MAX_ANCHO: u32 = 1290;
const MAX_ALTO: u32 = 2796;
/// Una imagen mayor no se abre: descomprimirla ocuparía cientos de megas.
const MAX_LADO: u32 = 12_000;

fn leer(datos: &Path, registrada: &CapturaRegistrada, cual: CapturaMovil) -> Result<Option<Capture>, String> {
    // Abrir el almacén lo crearía: mirar una fase no escribe nada en la Mac.
    let ruta = datos.join("design-mode").join("annotations.sqlite");
    if !ruta.is_file() { return Ok(None); }
    let almacen = Store::open(&ruta)?;
    let Some(captura) = almacen.capture(&registrada.proyecto, &registrada.id)? else { return Ok(None) };
    if cual != CapturaMovil::Movil { return Ok(Some(captura)); }
    let Some(id) = captura.original.capabilities.iter().find_map(|c| c.strip_prefix("captura-movil:")) else { return Ok(None) };
    almacen.capture(&registrada.proyecto, id)
}

/// Indica si la captura existe y tiene imagen, para no ofrecer en el teléfono una que no se puede abrir.
pub(crate) fn existe(datos: &Path, registrada: &CapturaRegistrada, cual: CapturaMovil) -> bool {
    leer(datos, registrada, cual).ok().flatten().is_some_and(|c| c.original.screenshot.is_some())
}

pub(crate) fn imagen(datos: &Path, registrada: &CapturaRegistrada, cual: CapturaMovil) -> Result<Option<Vec<u8>>, String> {
    let Some(texto) = leer(datos, registrada, cual)?.and_then(|c| c.original.screenshot) else { return Ok(None) };
    let base64 = texto.split_once("base64,").map_or(texto.as_str(), |(_, b)| b);
    reducir(STANDARD.decode(base64).map_err(|e| e.to_string())?).map(Some)
}

fn reducir(png: Vec<u8>) -> Result<Vec<u8>, String> {
    let lector = || ImageReader::with_format(Cursor::new(&png), ImageFormat::Png);
    let (ancho, alto) = lector().into_dimensions().map_err(|e| e.to_string())?;
    if ancho > MAX_LADO || alto > MAX_LADO { return Err("La captura es demasiado grande".into()); }
    if ancho <= MAX_ANCHO && alto <= MAX_ALTO { return Ok(png); }
    let chica = lector().decode().map_err(|e| e.to_string())?.resize(MAX_ANCHO, MAX_ALTO, FilterType::Triangle);
    let mut salida = Cursor::new(Vec::new());
    chica.write_to(&mut salida, ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(salida.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(ancho: u32, alto: u32) -> Vec<u8> {
        let mut s = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(ancho, alto).write_to(&mut s, ImageFormat::Png).unwrap();
        s.into_inner()
    }
    fn guardar(almacen: &Store, bytes: &[u8], capacidades: Vec<String>) -> String {
        let vista = serde_json::from_value(serde_json::json!({
            "session_id": "s", "url": "/", "title": "", "width": 100, "height": 100, "scroll_x": 0, "scroll_y": 0, "revision": 0,
            "elements": [], "paint": [], "screenshot": STANDARD.encode(bytes), "region": null, "capabilities": capacidades
        })).unwrap();
        almacen.save_capture("p", vista, vec![], String::new()).unwrap().id
    }

    #[test]
    fn entrega_la_captura_pedida_y_no_crea_un_almacen_al_mirar() {
        let d = std::env::temp_dir().join(format!("captura-movil-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&d).unwrap();
        let pedir = |id: &str, proyecto: &str| CapturaRegistrada { proyecto: proyecto.into(), id: id.into() };
        assert!(imagen(&d, &pedir("x", "p"), CapturaMovil::Antes).unwrap().is_none());
        assert!(!d.join("design-mode").exists());

        let almacen = Store::open(&d.join("design-mode/annotations.sqlite")).unwrap();
        let chica = png(40, 80);
        let movil = guardar(&almacen, &chica, vec![]);
        let grande = guardar(&almacen, &png(2600, 1000), vec![format!("captura-movil:{movil}")]);
        let bytes = imagen(&d, &pedir(&grande, "p"), CapturaMovil::Despues).unwrap().unwrap();
        assert_eq!(image::load_from_memory(&bytes).unwrap().width(), MAX_ANCHO);
        assert_eq!(imagen(&d, &pedir(&grande, "p"), CapturaMovil::Movil).unwrap().unwrap(), chica);
        assert!(existe(&d, &pedir(&grande, "p"), CapturaMovil::Movil));
        assert!(!existe(&d, &pedir(&movil, "p"), CapturaMovil::Movil));
        assert!(imagen(&d, &pedir(&grande, "otro"), CapturaMovil::Despues).unwrap().is_none());
        std::fs::remove_dir_all(d).unwrap();
    }
}
