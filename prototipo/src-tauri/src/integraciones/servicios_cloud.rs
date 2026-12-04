//! Contexto de lectura para servicios de desarrollo guardados en el llavero.
use crate::integraciones::comun::{self, Credencial};
use reqwest::{header::HeaderValue, Client, RequestBuilder, StatusCode};
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Duration;

const SERVICIOS: [&str; 9] = [
    "gitlab",
    "linear",
    "supabase",
    "netlify",
    "sentry",
    "vercel",
    "cloudflare",
    "render",
    "terraform",
];

#[derive(Clone, Serialize)]
pub struct EstadoServicio {
    servicio: &'static str,
    conectado: bool,
}

#[tauri::command]
pub fn devtools_servicios_estado() -> Vec<EstadoServicio> {
    SERVICIOS
        .map(|servicio| EstadoServicio {
            servicio,
            conectado: comun::leer(servicio).ok().flatten().is_some(),
        })
        .to_vec()
}

fn validar_token(token: &str) -> Result<(), String> {
    if !(8..=4096).contains(&token.len()) || token.bytes().any(|b| b.is_ascii_control()) {
        return Err("El token no tiene un formato válido.".into());
    }
    Ok(())
}

fn autorizar(cliente: &Client, servicio: &str, token: &str) -> Result<RequestBuilder, String> {
    let valor = HeaderValue::from_str(token).map_err(|_| "El token no tiene un formato válido.")?;
    let req = match servicio {
        "gitlab" => cliente.get("https://gitlab.com/api/v4/projects?membership=true&simple=true&per_page=10&order_by=last_activity_at")
            .header("PRIVATE-TOKEN", valor),
        "linear" => cliente.post("https://api.linear.app/graphql")
            .header("Authorization", valor)
            .json(&json!({"query":"query QuimeraContext { viewer { name } teams { nodes { id name } } issues(first: 10) { nodes { identifier title url } } }"})),
        "supabase" => cliente.get("https://api.supabase.com/v1/projects")
            .bearer_auth(token),
        "netlify" => cliente.get("https://api.netlify.com/api/v1/sites?per_page=10")
            .bearer_auth(token),
        "sentry" => cliente.get("https://sentry.io/api/0/organizations/?per_page=10")
            .bearer_auth(token),
        "vercel" => cliente.get("https://api.vercel.com/v9/projects?limit=10")
            .bearer_auth(token),
        "cloudflare" => cliente.get("https://api.cloudflare.com/client/v4/accounts?per_page=10")
            .bearer_auth(token),
        "render" => cliente.get("https://api.render.com/v1/services?limit=10")
            .header("Accept", "application/json")
            .bearer_auth(token),
        "terraform" => cliente.get("https://app.terraform.io/api/v2/organizations?page%5Bnumber%5D=1&page%5Bsize%5D=10")
            .header("Content-Type", "application/vnd.api+json")
            .bearer_auth(token),
        _ => return Err("Servicio de desarrollo desconocido.".into()),
    };
    Ok(req)
}

fn cliente() -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "No se pudo preparar la conexión segura.".into())
}

fn extraer_lista(valor: &Value, ruta: &[&str]) -> Vec<Value> {
    let mut actual = valor;
    for parte in ruta {
        let Some(siguiente) = actual.get(*parte) else {
            return vec![];
        };
        actual = siguiente;
    }
    actual.as_array().cloned().unwrap_or_default()
}

fn limpiar_respuesta(servicio: &str, valor: Value) -> Result<Value, String> {
    if valor.get("errors").is_some()
        || (servicio == "cloudflare" && valor.get("success") == Some(&Value::Bool(false)))
    {
        return Err("El proveedor rechazó la consulta. Revisa que el token tenga solo permisos de lectura para este servicio.".into());
    }
    let elementos = match servicio {
        "gitlab" => valor.as_array().cloned().unwrap_or_default().into_iter().map(|v| json!({
            "nombre": v.get("path_with_namespace").or_else(|| v.get("name_with_namespace")),
            "detalle": v.get("description"), "url": v.get("web_url"),
        })).collect::<Vec<_>>(),
        "linear" => {
            let equipos = extraer_lista(&valor, &["data", "teams", "nodes"]);
            let tareas = extraer_lista(&valor, &["data", "issues", "nodes"]);
            equipos.into_iter().map(|v| json!({"tipo":"Equipo", "nombre":v.get("name")}))
                .chain(tareas.into_iter().map(|v| json!({"tipo":"Tarea", "nombre":v.get("identifier"), "detalle":v.get("title"), "url":v.get("url")}))).collect()
        }
        "supabase" => valor.as_array().cloned().unwrap_or_default().into_iter().map(|v| json!({
            "nombre":v.get("name"), "detalle":v.get("status"), "url":v.get("ref"),
        })).collect(),
        "netlify" => valor.as_array().cloned().unwrap_or_default().into_iter().map(|v| json!({
            "nombre":v.get("name"), "detalle":v.get("published_deploy").and_then(|d| d.get("state")), "url":v.get("ssl_url").or_else(|| v.get("url")),
        })).collect(),
        "sentry" => valor.as_array().cloned().unwrap_or_default().into_iter().map(|v| json!({
            "nombre":v.get("name"), "detalle":v.get("slug"),
        })).collect(),
        "vercel" => extraer_lista(&valor, &["projects"]).into_iter().map(|v| json!({
            "nombre":v.get("name"), "detalle":v.get("framework"),
            "url":v.get("link").and_then(|link| link.get("url")),
        })).collect(),
        "cloudflare" => extraer_lista(&valor, &["result"]).into_iter().map(|v| json!({
            "nombre":v.get("name"), "detalle":v.get("type"),
        })).collect(),
        "render" => valor.as_array().cloned().unwrap_or_default().into_iter().map(|v| {
            let servicio = v.get("service").unwrap_or(&v);
            json!({"nombre":servicio.get("name"), "detalle":servicio.get("type"), "url":servicio.get("serviceDetails").and_then(|d| d.get("url"))})
        }).collect(),
        "terraform" => extraer_lista(&valor, &["data"]).into_iter().map(|v| json!({
            "nombre":v.get("attributes").and_then(|a| a.get("name")),
            "detalle":v.get("id"),
        })).collect(),
        _ => return Err("Servicio de desarrollo desconocido.".into()),
    };
    Ok(json!({"elementos":elementos}))
}

async fn leer_servicio(servicio: &str, token: &str) -> Result<Value, String> {
    if !SERVICIOS.contains(&servicio) {
        return Err("Servicio de desarrollo desconocido.".into());
    }
    let respuesta = autorizar(&cliente()?, servicio, token)?
        .send()
        .await
        .map_err(|_| {
            format!("No se pudo conectar con {servicio}. Revisa la conexión e inténtalo de nuevo.")
        })?;
    let estado = respuesta.status();
    if !estado.is_success() {
        return Err(match estado {
            StatusCode::UNAUTHORIZED => format!("El token de {servicio} no es válido o expiró."),
            StatusCode::FORBIDDEN => format!("El token de {servicio} necesita permiso de lectura."),
            StatusCode::TOO_MANY_REQUESTS => {
                format!("{servicio} limitó las consultas. Espera un momento e inténtalo de nuevo.")
            }
            _ => format!("{servicio} respondió con un error. Revisa los permisos del token."),
        });
    }
    let valor = respuesta
        .json::<Value>()
        .await
        .map_err(|_| format!("{servicio} devolvió una respuesta que no se pudo leer."))?;
    limpiar_respuesta(servicio, valor)
}

#[tauri::command]
pub async fn devtools_servicios_conectar(servicio: String, token: String) -> Result<Value, String> {
    if !SERVICIOS.contains(&servicio.as_str()) {
        return Err("Servicio de desarrollo desconocido.".into());
    }
    let token = token.trim().to_owned();
    validar_token(&token)?;
    let contexto = leer_servicio(&servicio, &token).await?;
    comun::guardar(
        &servicio,
        &Credencial {
            access_token: token,
            ..Credencial::default()
        },
    )?;
    Ok(contexto)
}

#[tauri::command]
pub async fn devtools_servicios_listar(servicio: String) -> Result<Value, String> {
    let token = comun::leer(&servicio)?
        .ok_or_else(|| format!("Conecta {servicio} primero."))?
        .access_token;
    leer_servicio(&servicio, &token).await
}

#[tauri::command]
pub fn devtools_servicios_desconectar(servicio: String) -> Result<(), String> {
    if !SERVICIOS.contains(&servicio.as_str()) {
        return Err("Servicio de desarrollo desconocido.".into());
    }
    comun::borrar(&servicio)
}
