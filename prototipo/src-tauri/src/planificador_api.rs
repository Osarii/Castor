//! Planificación sin herramientas. Ollama solo usa el daemon local.
use serde_json::{Value, json};
use std::{path::Path, time::Duration};

fn cliente() -> Result<reqwest::Client, String> {
    reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).no_proxy()
        .timeout(Duration::from_secs(120)).build().map_err(|e| e.to_string())
}

pub fn admite(agente: &str) -> bool { matches!(agente, "ollama" | "deepseek" | "openrouter") }

fn destinos(agente: &str) -> Result<(&'static str, &'static str), String> {
    match agente {
        "ollama" => Ok(("http://127.0.0.1:11434/api/tags", "http://127.0.0.1:11434/api/chat")),
        "deepseek" => Ok(("https://api.deepseek.com/models", "https://api.deepseek.com/chat/completions")),
        "openrouter" => Ok(("https://openrouter.ai/api/v1/models", "https://openrouter.ai/api/v1/chat/completions")),
        _ => Err("Proveedor de planificación inválido".into()),
    }
}

async fn respuesta(mut r: reqwest::Response, llave: Option<&str>) -> Result<Value, String> {
    let codigo = r.status();
    let mut bytes = Vec::new();
    while let Some(bloque) = r.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() + bloque.len() > 2_000_000 { return Err("La respuesta supera el tamaño permitido.".into()); }
        bytes.extend_from_slice(&bloque);
    }
    if !codigo.is_success() {
        let texto = String::from_utf8_lossy(&bytes);
        let limpio = llave.map_or_else(|| texto.to_string(), |llave| texto.replace(llave, "[redactado]"));
        return Err(format!("HTTP {codigo} {}", limpio.chars().take(1500).collect::<String>()));
    }
    let texto = String::from_utf8_lossy(&bytes);
    let limpio = llave.map_or_else(|| texto.to_string(), |llave| texto.replace(llave, "[redactado]"));
    serde_json::from_str(&limpio).map_err(|_| "El proveedor devolvió JSON inválido.".into())
}

fn autorizar(req: reqwest::RequestBuilder, llave: Option<&str>) -> reqwest::RequestBuilder {
    match llave { Some(llave) => req.bearer_auth(llave), None => req }
}

async fn modelos(agente: &str, llave: Option<&str>) -> Result<Vec<String>, String> {
    let (lista, _) = destinos(agente)?;
    let r = autorizar(cliente()?.get(lista).timeout(Duration::from_secs(5)), llave)
        .send().await.map_err(|e| e.to_string())?;
    let valor = respuesta(r, llave).await?;
    let (lista, campo) = if agente == "ollama" { ("models", "name") } else { ("data", "id") };
    Ok(valor[lista].as_array().into_iter().flatten()
        .filter_map(|m| m[campo].as_str()).map(str::to_owned).collect())
}

#[tauri::command]
pub async fn modelos_planificador_api(agente: String) -> Result<Vec<String>, String> {
    let id = agente.clone();
    let llave = tauri::async_runtime::spawn_blocking(move || crate::api_keys::llave_planificador(&id))
        .await.map_err(|e| format!("No se pudo consultar el llavero: {e}"))??;
    modelos(&agente, llave.as_deref()).await
}

pub fn revisar(agente: &str, modelo: &str, prompt: &str) -> Result<(String, fiber_rs::provider_usage::UsoProveedor), String> {
    let llave = crate::api_keys::llave_planificador(agente)?;
    let (_, url) = destinos(agente)?;
    let valor = tauri::async_runtime::block_on(enviar(url, modelo, prompt, llave.as_deref()))?;
    let texto = valor.pointer("/choices/0/message/content").and_then(Value::as_str).map(str::to_owned)
        .ok_or("El proveedor no devolvió texto.")?;
    Ok((texto, uso(&valor, false)))
}

async fn enviar(url: &str, modelo: &str, prompt: &str, llave: Option<&str>) -> Result<Value, String> {
    let cuerpo = json!({"model":modelo, "messages":[{"role":"user","content":prompt}], "stream":false});
    let r = autorizar(cliente()?.post(url).json(&cuerpo), llave).send().await.map_err(|e| e.to_string())?;
    respuesta(r, llave).await
}

fn uso(v: &Value, local: bool) -> fiber_rs::provider_usage::UsoProveedor {
    let cache = v.pointer("/usage/prompt_cache_hit_tokens").or_else(|| v.pointer("/usage/prompt_tokens_details/cached_tokens")).and_then(Value::as_u64);
    let entrada = v.pointer(if local { "/prompt_eval_count" } else { "/usage/prompt_tokens" }).and_then(Value::as_u64);
    fiber_rs::provider_usage::UsoProveedor {
        entrada: entrada.map(|n| n.saturating_sub(cache.unwrap_or(0))),
        salida: v.pointer(if local { "/eval_count" } else { "/usage/completion_tokens" }).and_then(Value::as_u64),
        cache_lectura: cache, cache_escritura: None,
    }
}

pub fn consultar(data: &Path, repo: &Path, proyecto: &str, agente: &str, modelo: &str, prompt: &str) -> Result<String, String> {
    let llave = crate::api_keys::llave_planificador(agente)?;
    let (_, url) = destinos(agente)?;
    let local = agente == "ollama";
    let cuenta = if local { None } else { Some(fiber_rs::api_costos::Cuenta::abrir(data, proyecto)?) };
    let inicio = std::time::Instant::now();
    let resultado = tauri::async_runtime::block_on(async {
        if local && !modelos(agente, None).await?.iter().any(|m| m == modelo) {
            return Err("El modelo no está disponible en Ollama.".into());
        }
        enviar(url, modelo, prompt, llave.as_deref()).await
    });
    let uso = resultado.as_ref().ok().map(|v| uso(v, local));
    let costo_api = cuenta.as_ref().map(|cuenta| cuenta.calcular(Some(modelo), uso.as_ref()));
    let detener = match (cuenta, &costo_api) {
        (Some(cuenta), Some(costo)) => cuenta.registrar(costo)?,
        _ => None,
    };
    let recibo = fiber_rs::evidence::ReciboInvocacion {
        agent: agente.into(), role: "planificador".into(), executable: agente.into(), exit_code: if resultado.is_ok() { 0 } else { 1 },
        termination: "CONFIRMED".into(), start_ms: Some(0), end_ms: Some(inicio.elapsed().as_millis() as u64),
        uso, modelo: Some(modelo.into()), costo_api, rtk_tokens_ahorrados: None, contexto_codex: None,
        fecha_ms: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_millis() as u64),
    };
    if let Err(e) = crate::consumo::guardar_planificador(data, repo, &recibo) { eprintln!("No se pudo guardar el consumo de planificación: {e}"); }
    if let Some(motivo) = detener { return Err(motivo.into()); }
    resultado?.pointer(if local { "/message/content" } else { "/choices/0/message/content" })
        .and_then(Value::as_str).map(str::to_owned).ok_or("El proveedor no devolvió texto.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recibos_de_planificacion_distinguen_cache_y_modelo_local() {
        let cloud = uso(&json!({"usage":{"prompt_tokens":25,"completion_tokens":5,"prompt_cache_hit_tokens":10}}), false);
        assert_eq!((cloud.entrada, cloud.salida, cloud.cache_lectura), (Some(15), Some(5), Some(10)));
        let local = uso(&json!({"prompt_eval_count":12,"eval_count":3}), true);
        assert_eq!((local.entrada, local.salida, local.cache_lectura), (Some(12), Some(3), None));
        assert!(destinos("ollama").unwrap().1.starts_with("http://127.0.0.1:11434/"));
    }
}
