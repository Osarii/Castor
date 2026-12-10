use reqwest::Method;
use serde::Serialize;
use serde_json::{Value, json};
use tauri::AppHandle;

use super::{
    cliente::{self, ErrorServicio},
    token,
};

fn ruta_sesion(id: &str, sufijo: &str) -> Result<String, ErrorServicio> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
        return Err(ErrorServicio {
            tipo: "servidor",
            mensaje: "ID de sesión inválido".into(),
        });
    }
    Ok(format!("/sesiones/{id}{sufijo}"))
}

async fn listar(app: &AppHandle, ruta: &str, campo: &str) -> Result<Value, ErrorServicio> {
    if !crate::llavero::habilitado() && !crate::prueba_ui::activa() {
        return Ok(json!({ (campo): [] }));
    }
    cliente::pedir(app, Method::GET, ruta, None, true).await
}

#[tauri::command]
pub async fn listar_dispositivos(app: AppHandle) -> Result<Value, ErrorServicio> {
    listar(&app, "/dispositivos", "dispositivos").await
}

#[tauri::command]
pub async fn listar_proyectos(app: AppHandle) -> Result<Value, ErrorServicio> {
    listar(&app, "/proyectos", "proyectos").await
}

#[tauri::command]
pub async fn crear_proyecto(
    app: AppHandle,
    nombre: String,
    repo: Option<String>,
    base_commit: Option<String>,
) -> Result<Value, ErrorServicio> {
    let (disp_id, _, _) = identidad_dispositivo();
    let mut cuerpo = json!({ "nombre": nombre, "dispositivo_id": disp_id });
    if let Some(repo) = repo {
        cuerpo["repo"] = json!(repo);
    }
    if let Some(base_commit) = base_commit {
        cuerpo["base_commit"] = json!(base_commit);
    }
    cliente::pedir(&app, Method::POST, "/proyectos", Some(cuerpo), true).await
}

#[tauri::command]
pub async fn eliminar_proyecto(app: AppHandle, id: String) -> Result<Value, ErrorServicio> {
    let id: String = id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
    cliente::pedir(&app, Method::DELETE, &format!("/proyectos/{id}"), None, true).await
}

#[tauri::command]
pub async fn propuesta_pendiente(app: AppHandle) -> Result<Value, ErrorServicio> {
    let listado = listar(&app, "/sesiones?estado=pendiente", "sesiones").await?;
    let id = listado["sesiones"]
        .as_array()
        .and_then(|sesiones| {
            sesiones
                .iter()
                .filter(|s| s["estado"] == "pendiente")
                .max_by_key(|s| s["creada"].as_str().unwrap_or(""))
        })
        .and_then(|s| s["id"].as_str());
    match id {
        Some(id) => cliente::pedir(&app, Method::GET, &ruta_sesion(id, "")?, None, true).await,
        None => Ok(Value::Null),
    }
}

#[tauri::command]
pub async fn listar_reuniones(app: AppHandle) -> Result<Value, ErrorServicio> {
    listar(&app, "/sesiones", "sesiones").await
}

#[tauri::command]
pub async fn obtener_transcripcion(app: AppHandle, id: String) -> Result<Value, ErrorServicio> {
    cliente::pedir(&app, Method::GET, &ruta_sesion(&id, "")?, None, true).await
}

#[tauri::command]
pub async fn buscar_casos(app: AppHandle, consulta: String) -> Result<Value, ErrorServicio> {
    if !crate::llavero::habilitado() && !crate::prueba_ui::activa() {
        return Ok(json!({ "hay_caso": false, "casos": [] }));
    }
    cliente::pedir(
        &app,
        Method::POST,
        "/search",
        Some(json!({ "texto": consulta, "k": 10 })),
        true,
    )
    .await
}

#[tauri::command]
pub fn guardar_token(app: AppHandle, token: String) -> Result<(), String> {
    super::token::guardar(app, token)
}

#[tauri::command]
pub fn borrar_token() -> Result<(), String> {
    token::borrar()
}

#[derive(Serialize)]
pub struct Conexion {
    conectado: bool,
    hay_token: bool,
}

#[tauri::command]
pub async fn estado_conexion(app: AppHandle) -> Result<Conexion, ErrorServicio> {
    let hay_token = token::leer_async(&app).await
        .map_err(|e| ErrorServicio {
            tipo: "servidor",
            mensaje: e,
        })?
        .is_some();
    let conectado = cliente::pedir(&app, Method::GET, "/health", None, false)
        .await
        .is_ok();
    Ok(Conexion {
        conectado,
        hay_token,
    })
}

#[tauri::command]
pub async fn aceptar_sesion(app: AppHandle, id: String) -> Result<Value, ErrorServicio> {
    cliente::pedir(
        &app,
        Method::POST,
        &ruta_sesion(&id, "/aceptar")?,
        None,
        true,
    )
    .await
}

/// Identidad del equipo: (id, nombre, sistema). La usan el latido y la asignación de proyectos.
fn identidad_dispositivo() -> (String, String, &'static str) {
    let sistema = if cfg!(target_os = "windows") {
            "windows"
        } else {
            "mac"
        };
        let nombre = std::env::var(if cfg!(target_os = "windows") {
            "COMPUTERNAME"
        } else {
            "HOSTNAME"
        })
        .unwrap_or_else(|_| "Equipo Quimera".into());
    let id = format!("{sistema}-{}", nombre.to_lowercase());
    (id, nombre, sistema)
}

pub(super) fn iniciar_latido(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let (id, nombre, sistema) = identidad_dispositivo();
        let mut primer_intento = true;
        loop {
            let mut espera = if primer_intento { 2 } else { 60 };
            if let Some(token) = token::cacheado() {
                let res = cliente::pedir_con_token(
                    &app,
                    Method::POST,
                    "/dispositivos/latido",
                    Some(json!({ "id": id, "nombre": nombre, "sistema": sistema })),
                    Some(&token),
                )
                .await;
                espera = if primer_intento && res.is_err() { 2 } else { 60 };
                primer_intento = false;
            }
            tokio::time::sleep(std::time::Duration::from_secs(espera)).await;
        }
    });
}
