use super::{git, lectura, rutas};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Serialize;
use std::{fs, io::Read, path::{Component, Path}};

const LIMITE: u64 = 8 * 1024 * 1024;

#[derive(Serialize)]
pub struct Vista {
    bytes: u64,
    tipo: String,
    src: Option<String>,
}

fn mime(ruta: &Path) -> Option<&'static str> {
    match ruta.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "webp" => Some("image/webp"),
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "svg" => Some("image/svg+xml"),
        _ => None,
    }
}

fn version(root: &Path, relativa: &str, referencia: &str) -> Result<Option<Vista>, String> {
    let ruta = Path::new(relativa);
    if ruta.as_os_str().is_empty() || !ruta.components().all(|c| matches!(c, Component::Normal(_))) || rutas::secreto(ruta) {
        return Err("Ruta protegida o fuera del proyecto.".into());
    }
    let tipo = mime(ruta);
    let (tamano, bytes) = if referencia == "local" {
        let fisica = root.join(ruta);
        match fs::symlink_metadata(&fisica) {
            Ok(_) => {},
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.to_string()),
        }
        let fisica = rutas::resolver(root, relativa, false)?;
        if !fs::symlink_metadata(&fisica).map_err(|_| "Archivo no disponible")?.is_file() {
            return Err("La ruta no corresponde a un archivo regular.".into());
        }
        let mut file = lectura::abrir(root, relativa, false)?;
        let meta = file.metadata().map_err(|e| e.to_string())?;
        if !meta.is_file() { return Err("La ruta no corresponde a un archivo regular.".into()); }
        let tamano = meta.len();
        let bytes = if tipo.is_some() && tamano <= LIMITE {
            let mut bytes = Vec::new();
            file.by_ref().take(LIMITE + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
            (bytes.len() as u64 <= LIMITE).then_some(bytes)
        } else { None };
        (tamano, bytes)
    } else {
        let objeto = match referencia {
            "indice" => format!(":{relativa}"),
            "HEAD" => format!("HEAD:{relativa}"),
            sha if fiber_rs::safe_git::es_sha_git(sha) => format!("{sha}:{relativa}"),
            _ => return Err("Versión de Git inválida.".into()),
        };
        let Ok(clase) = git::ejecutar(root, &["cat-file", "-t", &objeto]) else { return Ok(None); };
        if clase.trim() != "blob" { return Ok(None); }
        let tamano: u64 = git::ejecutar(root, &["cat-file", "-s", &objeto])?.trim().parse().map_err(|_| "Tamaño inválido.")?;
        let bytes = if tipo.is_some() && tamano <= LIMITE { Some(git::binario(root, &objeto, LIMITE)?) } else { None };
        (tamano, bytes)
    };
    let src = tipo.zip(bytes).and_then(|(tipo, bytes)| {
        if tipo == "image/svg+xml" && std::str::from_utf8(&bytes).ok().is_none_or(super::clave_privada) { return None; }
        Some(format!("data:{tipo};base64,{}", STANDARD.encode(bytes)))
    });
    let tipo = tipo.or_else(|| ruta.extension().and_then(|ext| ext.to_str())).unwrap_or("Binario").to_string();
    Ok(Some(Vista { bytes: tamano, tipo, src }))
}

#[derive(Serialize)]
pub struct Comparacion {
    versiones: [Option<Vista>; 2],
    en_carpeta: bool,
}

#[tauri::command]
pub async fn inspector_imagen(repo: String, ruta: String, antes: Option<String>, despues: Option<String>) -> Result<Comparacion, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = rutas::raiz(&repo)?;
        git::validar(&root)?;
        let leer = |referencia: Option<String>| referencia.map(|r| version(&root, &ruta, &r)).transpose().map(Option::flatten);
        let versiones = [leer(antes)?, leer(despues)?];
        let en_carpeta = rutas::resolver(&root, &ruta, false).is_ok_and(|ruta| ruta.is_file());
        Ok(Comparacion { versiones, en_carpeta })
    }).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatos_y_rutas_del_inspector() {
        assert_eq!(mime(Path::new("arte.WEBP")), Some("image/webp"));
        assert_eq!(mime(Path::new("programa.exe")), None);
        for ruta in ["../fuera.png", ".git/config", "/otra/ruta.png"] {
            assert!(version(Path::new("/"), ruta, "local").is_err());
        }
    }
}
