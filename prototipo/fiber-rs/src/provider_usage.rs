//! Uso medido en eventos finales estructurados de cada CLI.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct UsoProveedor {
    pub entrada: Option<u64>,
    pub salida: Option<u64>,
    pub cache_lectura: Option<u64>,
    pub cache_escritura: Option<u64>,
}

fn uso(u: &Value, codex: bool) -> Option<UsoProveedor> {
    let numero = |clave: &str| u.get(clave).and_then(Value::as_u64);
    let cache_lectura = numero(if codex { "cached_input_tokens" } else { "cache_read_input_tokens" })
        .or_else(|| if codex { None } else { numero("cache_read_tokens") });
    let cache_escritura = numero(if codex { "cache_write_input_tokens" } else { "cache_creation_input_tokens" });
    let resultado = UsoProveedor {
        entrada: numero("input_tokens").map(|n| if codex {
            n.saturating_sub(cache_lectura.unwrap_or(0)).saturating_sub(cache_escritura.unwrap_or(0))
        } else { n }),
        salida: numero("output_tokens"),
        cache_lectura,
        cache_escritura,
    };
    (resultado != UsoProveedor::default()).then_some(resultado)
}

/// En un resultado de error, un uso todo a cero significa que no se midió nada.
fn sin_consumo(u: &UsoProveedor) -> bool {
    [u.entrada, u.salida, u.cache_lectura, u.cache_escritura].iter().all(|v| v.unwrap_or(0) == 0)
}

fn uso_gemini(output: &str) -> Option<(Option<String>, UsoProveedor)> {
    let valor = serde_json::from_str::<Value>(output).ok()?;
    let modelos = valor.pointer("/stats/models")?.as_object()?;
    if modelos.is_empty() { return None; }
    let modelo = (modelos.len() == 1).then(|| modelos.keys().next().unwrap().clone());
    let mut total = UsoProveedor::default();
    for tokens in modelos.values().filter_map(|m| m.get("tokens")) {
        let cache = tokens["cached"].as_u64();
        let entrada = tokens["prompt"].as_u64().map(|n| n.saturating_sub(cache.unwrap_or(0)));
        let salida = tokens["candidates"].as_u64().map(|n| n.saturating_add(tokens["thoughts"].as_u64().unwrap_or(0)));
        for (destino, n) in [(&mut total.entrada, entrada), (&mut total.salida, salida), (&mut total.cache_lectura, cache)] {
            if let Some(n) = n { *destino = Some(destino.unwrap_or(0).saturating_add(n)); }
        }
    }
    (total != UsoProveedor::default()).then_some((modelo, total))
}

/// Codex emite un `turn.completed` por turno real: se suman los turnos iniciados
/// y se ignoran resultados repetidos sin un nuevo `turn.started`.
pub fn parsear_uso_proveedor(proveedor: &str, output: &str) -> Option<UsoProveedor> {
    if proveedor == "gemini" { return uso_gemini(output).map(|(_, uso)| uso); }
    if crate::revision_api::admite(proveedor) {
        let valor = serde_json::from_str::<Value>(output).ok()?;
        return serde_json::from_value(valor["uso"].clone()).ok();
    }
    let mut total = UsoProveedor::default();
    let mut visto = false;
    let mut turno_iniciado = false;
    let mut codex_completado = false;
    for linea in output.lines() {
        let Ok(v) = serde_json::from_str::<Value>(linea) else { continue };
        if proveedor == "codex" && v.get("type").and_then(Value::as_str) == Some("turn.started") {
            turno_iniciado = true;
            continue;
        }
        let evento = match proveedor {
            "codex" if v.get("type").and_then(Value::as_str) == Some("turn.completed") => v.get("usage").and_then(|u| uso(u, true)),
            "claude" if v.get("type").and_then(Value::as_str) == Some("result") => {
                let error = v.get("is_error").and_then(Value::as_bool) == Some(true);
                v.get("usage").and_then(|u| uso(u, false)).filter(|m| !(error && sin_consumo(m)))
            }
            "agy" | "antigravity" if v.get("event").and_then(Value::as_str) == Some("result") => {
                let error = v.pointer("/result/status").and_then(Value::as_str) != Some("SUCCESS");
                v.pointer("/result/usage").and_then(|u| {
                    let mut medida = uso(u, false).unwrap_or_default();
                    medida.cache_escritura = u.get("cache_write_tokens").and_then(Value::as_u64);
                    (medida != UsoProveedor::default() && !(error && sin_consumo(&medida))).then_some(medida)
                })
            }
            _ => None,
        };
        let Some(evento) = evento else { continue };
        if proveedor != "codex" {
            total = evento;
            visto = true;
            continue;
        }
        if codex_completado && !turno_iniciado { continue }
        codex_completado = true;
        turno_iniciado = false;
        visto = true;
        for (destino, valor) in [
            (&mut total.entrada, evento.entrada), (&mut total.salida, evento.salida),
            (&mut total.cache_lectura, evento.cache_lectura), (&mut total.cache_escritura, evento.cache_escritura),
        ] {
            if let Some(n) = valor { *destino = Some(destino.unwrap_or(0).saturating_add(n)); }
        }
    }
    visto.then_some(total)
}

/// Solo devuelve el modelo cuando el CLI lo identifica sin ambigüedad.
pub fn modelo_reportado(proveedor: &str, output: &str) -> Option<String> {
    if proveedor == "gemini" { return uso_gemini(output).and_then(|(modelo, _)| modelo); }
    for linea in output.lines().rev() {
        let Ok(v) = serde_json::from_str::<Value>(linea) else { continue };
        if proveedor == "claude" && v.get("type").and_then(Value::as_str) == Some("result") {
            let modelos = v.get("modelUsage")?.as_object()?;
            if modelos.len() == 1 { return modelos.keys().next().cloned(); }
        }
        if matches!(proveedor, "agy" | "antigravity") && v.get("event").and_then(Value::as_str) == Some("result") {
            return v.pointer("/result/model").and_then(Value::as_str).map(str::to_owned);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gemini_lee_json_multilinea_y_separa_cache_y_razonamiento() {
        let json = "{\n\"stats\":{\"models\":{\"gemini\":{\"tokens\":{\"prompt\":10,\"cached\":2,\"candidates\":3,\"thoughts\":1}}}}}";
        assert_eq!(modelo_reportado("gemini", json).as_deref(), Some("gemini"));
        let uso = parsear_uso_proveedor("gemini", json).unwrap();
        assert_eq!((uso.entrada, uso.salida, uso.cache_lectura), (Some(8), Some(4), Some(2)));
    }

    #[test]
    fn solo_eventos_finales_y_campos_medidos() {
        let codex = r#"{"type":"turn.completed","usage":{"input_tokens":20,"cached_input_tokens":15,"output_tokens":2}}"#;
        assert_eq!(parsear_uso_proveedor("codex", &format!("{codex}\n{codex}")), Some(UsoProveedor { entrada: Some(5), salida: Some(2), cache_lectura: Some(15), cache_escritura: None }));
        assert_eq!(parsear_uso_proveedor("codex", &format!("{codex}\n{{\"type\":\"turn.started\"}}\n{codex}")).unwrap().entrada, Some(10));
        assert_eq!(parsear_uso_proveedor("codex", r#"{"type":"message","usage":{"input_tokens":999}}"#), None);
        assert_eq!(parsear_uso_proveedor("codex", r#"{"type":"turn.completed","usage":{"input_tokens":1,"cached_input_tokens":2}}"#).unwrap().entrada, Some(0));
        assert_eq!(parsear_uso_proveedor("codex", r#"{"type":"turn.completed","usage":{"output_tokens":1}}"#).unwrap().entrada, None);
        assert_eq!(parsear_uso_proveedor("agy", r#"{"event":"result","result":{"status":"ERROR","usage":{"input_tokens":0}}}"#), None);
        assert_eq!(parsear_uso_proveedor("agy", r#"{"event":"result","result":{"status":"ERROR","usage":{"input_tokens":7,"output_tokens":0}}}"#).unwrap().entrada, Some(7));
        assert_eq!(parsear_uso_proveedor("claude", r#"{"type":"result","is_error":true,"usage":{"input_tokens":0,"output_tokens":0}}"#), None);
        assert_eq!(parsear_uso_proveedor("claude", r#"{"type":"result","usage":{"input_tokens":0,"output_tokens":0}}"#).unwrap().salida, Some(0));
        assert_eq!(parsear_uso_proveedor("antigravity", r#"{"event":"result","result":{"status":"SUCCESS","usage":{"input_tokens":3,"output_tokens":4,"cache_read_tokens":8}}}"#).unwrap().cache_lectura, Some(8));
        assert_eq!(parsear_uso_proveedor("agy", r#"{"event":"result","result":{"status":"SUCCESS","usage":{"cache_write_tokens":2}}}"#).unwrap().cache_escritura, Some(2));
        assert_eq!(parsear_uso_proveedor("claude", r#"{"type":"result","usage":{"cache_creation_input_tokens":5}}"#).unwrap().entrada, None);
        assert_eq!(modelo_reportado("claude", r#"{"type":"result","modelUsage":{"claude-sonnet-4-5-20250929":{"inputTokens":3}}}"#).as_deref(), Some("claude-sonnet-4-5-20250929"));
        assert_eq!(modelo_reportado("codex", codex), None);
        assert_eq!(modelo_reportado("agy", r#"{"event":"result","result":{"model":"gemini-4-argon"}}"#).as_deref(), Some("gemini-4-argon"));
    }
}
