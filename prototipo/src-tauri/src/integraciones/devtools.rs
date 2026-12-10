//! Conectores locales para el flujo de desarrollo: GitHub CLI y Postman CLI.
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

fn consultar_comando(programa: &str, args: &[&str], limite: Duration) -> (bool, bool) {
    let mut cmd = Command::new(programa);
    crate::asistente_proceso::ocultar_ventana(&mut cmd);
    let Ok(mut hijo) = cmd
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return (false, false);
    };
    let vence = Instant::now() + limite;
    loop {
        match hijo.try_wait() {
            Ok(Some(estado)) => return (true, estado.success()),
            Ok(None) if Instant::now() < vence => thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = hijo.kill();
                let _ = hijo.wait();
                return (true, false);
            }
        }
    }
}

fn carpeta_proyecto(repo: &str) -> Result<PathBuf, String> {
    let ruta = Path::new(repo)
        .canonicalize()
        .map_err(|_| "Abre un proyecto local para usar esta herramienta.".to_string())?;
    if !ruta.is_dir() {
        return Err("La ruta del proyecto no es una carpeta válida.".into());
    }
    Ok(ruta)
}

#[tauri::command]
pub async fn devtools_estado() -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let (github_disponible, github_conectado) =
            consultar_comando("gh", &["auth", "status"], Duration::from_secs(3));
        let (postman_disponible, _) =
            consultar_comando("postman", &["--version"], Duration::from_secs(3));
        Ok(serde_json::json!({
            "github": {"disponible": github_disponible, "conectado": github_conectado},
            "postman": {"disponible": postman_disponible}
        }))
    })
    .await
    .map_err(|_| "No se pudo consultar el estado de las herramientas.".to_string())?
}

#[tauri::command]
pub async fn devtools_github_repos() -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let mut cmd = Command::new("gh");
        crate::asistente_proceso::ocultar_ventana(&mut cmd);
        let salida = cmd
            .args([
                "repo",
                "list",
                "--json",
                "nameWithOwner,description,url,isPrivate",
                "--limit",
                "30",
            ])
            .stdin(Stdio::null())
            .output()
            .map_err(|_| "GitHub CLI no está instalado en este equipo.".to_string())?;
        if !salida.status.success() {
            return Err("Inicia sesión con GitHub CLI (`gh auth login`) y vuelve a cargar.".into());
        }
        serde_json::from_slice(&salida.stdout)
            .map_err(|_| "GitHub devolvió una lista de repositorios que no se pudo leer.".into())
    })
    .await
    .map_err(|_| "No se pudo consultar GitHub.".to_string())?
}

#[tauri::command]
pub async fn devtools_github_prs(repo: String) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let carpeta = carpeta_proyecto(&repo)?;
        let mut cmd = Command::new("gh");
        crate::asistente_proceso::ocultar_ventana(&mut cmd);
        let salida = cmd.args(["pr", "list", "--json", "number,title,state,url,updatedAt,author", "--limit", "20"])
            .current_dir(carpeta).stdin(Stdio::null()).output().map_err(|_| "GitHub CLI no está instalado en este equipo.".to_string())?;
        if !salida.status.success() { return Err("No se pudieron consultar los pull requests. Revisa la sesión de GitHub y el repositorio de este proyecto.".into()); }
        serde_json::from_slice(&salida.stdout).map_err(|_| "GitHub devolvió pull requests que no se pudieron leer.".into())
    }).await.map_err(|_| "No se pudieron consultar los pull requests.".to_string())?
}

#[tauri::command]
pub async fn devtools_postman_ejecutar(
    repo: String,
    coleccion: String,
    confirmado: bool,
) -> Result<String, String> {
    if !confirmado {
        return Err("Confirma la ejecución de la colección.".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let carpeta = carpeta_proyecto(&repo)?;
        let archivo = Path::new(&coleccion).canonicalize().map_err(|_| "Selecciona una colección local válida.".to_string())?;
        if !archivo.starts_with(&carpeta) || !archivo.is_file() || !matches!(archivo.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase().as_str(), "json" | "yaml" | "yml") {
            return Err("Elige una colección JSON o YAML dentro del proyecto activo.".into());
        }
        let mut cmd = Command::new("postman");
        crate::asistente_proceso::ocultar_ventana(&mut cmd);
        let salida = cmd.args(["collection", "run"])
            .arg(&archivo).args(["--timeout", "300000", "--timeout-request", "30000", "--timeout-script", "10000", "--no-insecure-file-read", "--no-report-events", "--reporters", "cli"])
            .current_dir(&carpeta).stdin(Stdio::null()).output()
            .map_err(|_| "Postman CLI no está instalado en este equipo.".to_string())?;
        if salida.status.success() { Ok("La colección terminó correctamente.".into()) }
        else { Err("La colección terminó con errores. Revisa su salida en Postman CLI para ver el detalle.".into()) }
    }).await.map_err(|_| "No se pudo ejecutar la colección.".to_string())?
}
