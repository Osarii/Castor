use std::{fs, path::Path, time::{SystemTime, UNIX_EPOCH}};
#[cfg(target_os = "macos")]
use std::{process::Command, thread, time::Duration};
use base64::Engine;
use serde_json::{json, Value};
use super::*;

pub(super) fn capturar(data: &Path, args: &Value) -> Result<Value, String> {
    if std::env::var("CASTOR_MCP_PERMITIR_CAPTURA").as_deref() != Ok("1") {
        return Err(
            "Capturas deshabilitadas. Para permitirlas, configure CASTOR_MCP_PERMITIR_CAPTURA=1"
                .into(),
        );
    }
    let objetivo = args.get("objetivo").ok_or("Falta objetivo")?;
    validar_objetivo(objetivo)?;
    let espera = args.get("espera_ms").and_then(Value::as_u64).unwrap_or(0);
    if espera > 10_000 {
        return Err("espera_ms debe estar entre 0 y 10000".into());
    }
    let etiqueta = args
        .get("etiqueta")
        .and_then(Value::as_str)
        .unwrap_or("captura");
    if etiqueta.is_empty()
        || etiqueta.len() > 40
        || !etiqueta
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
    {
        return Err("etiqueta solo admite [a-z0-9_-] y hasta 40 caracteres".into());
    }
    let dir = data.join("capturas-mcp");
    fs::create_dir_all(&dir).map_err(|e| format!("No se pudo crear carpeta de capturas: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = dir.join(format!("{etiqueta}-{stamp}.png"));
    match objetivo.get("tipo").and_then(Value::as_str) {
        Some("ventana") => {
            #[cfg(target_os = "macos")]
            {
                let app = string(objetivo, "app")?;
                let activation = Command::new("/usr/bin/osascript")
                    .args(["-e", &format!("tell application \"System Events\" to set frontmost of first process whose name is {} to true", serde_json::to_string(&app).unwrap_or_default())])
                    .output()
                    .map_err(|e| format!("No se pudo activar la ventana de '{app}': {e}"))?;
                if !activation.status.success() {
                    return Err(format!("No se pudo traer '{app}' al frente. Comprueba el permiso de Accesibilidad en Ajustes del Sistema > Privacidad y seguridad > Accesibilidad: {}", String::from_utf8_lossy(&activation.stderr)));
                }
                thread::sleep(Duration::from_millis(150));
                let script = format!("var APP={};ObjC.import('CoreGraphics'); var ws=ObjC.deepUnwrap(ObjC.castRefToObject($.CGWindowListCopyWindowInfo(1,0))); var a=ws.filter(x=>x.kCGWindowOwnerName===APP && x.kCGWindowIsOnscreen && x.kCGWindowLayer===0).map(x=>({{id:x.kCGWindowNumber,area:(x.kCGWindowBounds.Width||0)*(x.kCGWindowBounds.Height||0)}})).sort((a,b)=>b.area-a.area); JSON.stringify(a[0]||null)", serde_json::to_string(&app).unwrap_or_default());
                let output = Command::new("/usr/bin/osascript")
                    .args(["-l", "JavaScript", "-e", &script])
                    .output()
                    .map_err(|e| format!("No se pudo enumerar ventanas de macOS: {e}"))?;
                if !output.status.success() {
                    return Err(format!("No se pudo enumerar ventanas. Comprueba el permiso de Grabación de pantalla en Ajustes del Sistema > Privacidad y seguridad > Grabación de pantalla: {}", String::from_utf8_lossy(&output.stderr)));
                }
                let window: Value = serde_json::from_slice(&output.stdout)
                    .map_err(|e| format!("No se pudo interpretar la ventana: {e}"))?;
                let id = window.get("id").and_then(Value::as_u64).ok_or_else(|| {
                    format!("La app '{app}' no está abierta o no tiene una ventana visible")
                })?;
                thread::sleep(Duration::from_millis(espera));
                let output = Command::new("/usr/sbin/screencapture")
                    .args([
                        "-l",
                        &id.to_string(),
                        "-o",
                        "-x",
                        path.to_str().ok_or("Ruta PNG inválida")?,
                    ])
                    .output()
                    .map_err(|e| format!("No se pudo ejecutar screencapture: {e}"))?;
                if !output.status.success() {
                    return Err(format!("No se pudo capturar la ventana. Comprueba el permiso de Grabación de pantalla en Ajustes del Sistema > Privacidad y seguridad > Grabación de pantalla: {}", String::from_utf8_lossy(&output.stderr)));
                }
            }
            #[cfg(not(target_os = "macos"))]
            {
                return Err("La captura de ventana solo está disponible en macOS".into());
            }
        }
        _ => return Err("objetivo.tipo debe ser 'ventana'".into()),
    }
    let bytes = fs::read(&path).map_err(|e| format!("No se pudo leer PNG de captura: {e}"))?;
    if bytes.len() < 24 || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        let _ = fs::remove_file(&path);
        return Err("No se produjo una captura PNG válida".into());
    }
    let bytes_len = bytes.len();
    let image = (bytes_len <= 5 * 1024 * 1024).then(|| json!({"type":"image","mimeType":"image/png","data":base64::engine::general_purpose::STANDARD.encode(&bytes)}));
    let ancho = u32::from_be_bytes(bytes[16..20].try_into().unwrap()) as u64;
    let alto = u32::from_be_bytes(bytes[20..24].try_into().unwrap()) as u64;
    let content = image.into_iter().chain(std::iter::once(json!({"type":"text","text":format!("{} × {} px; {} bytes; {}", ancho, alto, bytes_len, if bytes_len > 5*1024*1024 { format!("PNG supera 5 MiB; guardado en {}", path.display()) } else { format!("Guardado en {}", path.display()) })}))).collect::<Vec<_>>();
    let _ = recortar_capturas(&dir);
    Ok(json!({"_mcp_content":content}))
}

// Sin una barrera de red por origen, capturar URLs permite acceder a servicios ajenos.
fn validar_objetivo(objetivo: &Value) -> Result<(), String> {
    match objetivo.get("tipo").and_then(Value::as_str) {
        Some("ventana") if string(objetivo, "app")? == "Quimera" => Ok(()),
        Some("ventana") => Err("Solo se permite capturar la ventana de Quimera".into()),
        Some("url") => Err("Captura por URL deshabilitada: falta aislamiento de red por origen".into()),
        _ => Err("objetivo.tipo debe ser 'ventana'".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_admite_la_ventana_de_quimera() {
        assert!(validar_objetivo(&json!({"tipo":"ventana", "app":"Quimera"})).is_ok());
        for app in ["Terminal", "Safari", "1Password", "quimera", "Quimera\"", ""] {
            assert!(validar_objetivo(&json!({"tipo":"ventana", "app":app})).is_err());
        }
        assert!(validar_objetivo(&json!({"tipo":"ventana"})).is_err());
    }
}

pub(super) fn recortar_capturas(dir: &Path) -> Result<(), String> {
    let mut files = fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "png"))
        .collect::<Vec<_>>();
    files.sort_by_key(|e| e.metadata().and_then(|m| m.modified()).ok());
    for e in files.into_iter().rev().skip(50) {
        fs::remove_file(e.path()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

// Se conserva la regresión del cierre de procesos, sin incluirla en producción.
#[cfg(all(test, unix))]
#[path = "../../../../navegador/process_group.rs"]
mod process_group;

#[cfg(all(test, unix))]
mod pruebas_procesos {
    use super::*;
    use std::{process::{Command, Stdio}, thread, time::Duration};

    fn esperar_captura(child: &mut process_group::ProcessGroup, path: &Path, timeout: Duration)
        -> Result<Option<std::process::ExitStatus>, String>
    {
        let inicio = std::time::Instant::now();
        loop {
            if child.exited().map_err(|e| e.to_string())? {
                return child.close().map_err(|e| e.to_string());
            }
            if fs::metadata(path).is_ok_and(|m| m.len() > 8) {
                child.close().map_err(|e| e.to_string())?;
                return Ok(None);
            }
            if inicio.elapsed() >= timeout {
                return Err("La captura excedió el límite de 30 segundos".into());
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    #[test]
    fn captura_falsa_cierra_en_exito_error_y_timeout() {
        for mode in ["png", "error", "timeout"] {
            let path = std::env::temp_dir().join(format!("quimera-captura-{}", uuid::Uuid::new_v4()));
            let mut cmd = Command::new("/bin/sh");
            cmd.args(["-c", match mode {
                "png" => "sleep 60 & printf '123456789' > \"$1\"; wait",
                "error" => "sleep 60 & exit 7",
                _ => "sleep 60 & wait",
            }, "captura", path.to_str().unwrap()]).stdout(Stdio::null()).stderr(Stdio::null());
            let mut child = process_group::ProcessGroup::spawn(&mut cmd).unwrap();
            let result = esperar_captura(&mut child, &path, Duration::from_millis(200));
            match mode {
                "png" => assert!(result.unwrap().is_none()),
                "error" => assert_eq!(result.unwrap().unwrap().code(), Some(7)),
                _ => assert!(result.unwrap_err().contains("límite")),
            }
            drop(child);
            let _ = fs::remove_file(path);
        }
    }
}

