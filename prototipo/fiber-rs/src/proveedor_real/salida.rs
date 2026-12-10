use super::*;

pub(super) fn extraer_json<T: serde::de::DeserializeOwned>(texto: &str) -> Result<T, serde_json::Error> {
    let limpio = texto.trim();
    if let Ok(valor) = serde_json::from_str(limpio) {
        return Ok(valor);
    }
    if let Some(cuerpo) = limpio.strip_prefix("```") {
        if let Some((_, resto)) = cuerpo.split_once('\n') {
            if let Some(json) = resto.trim_end().strip_suffix("```") {
                if let Ok(valor) = serde_json::from_str(json.trim()) {
                    return Ok(valor);
                }
            }
        }
    }
    // Con prosa o varios objetos JSON, se toma el último objeto JSON válido del mensaje final.
    let mut ultimo_ok = None;
    let mut ultimo_error = None;
    for objeto in super::evento_terminal::extraer_objetos_json(limpio) {
        match serde_json::from_value(objeto) {
            Ok(v) => ultimo_ok = Some(v),
            Err(e) => ultimo_error = Some(e),
        }
    }
    if let Some(v) = ultimo_ok {
        return Ok(v);
    }
    for (inicio, _) in limpio.match_indices('{') {
        let mut stream = serde_json::Deserializer::from_str(&limpio[inicio..]).into_iter::<Value>();
        if let Some(Ok(valor)) = stream.next() {
            if valor.is_object() {
                match serde_json::from_value(valor) {
                    Ok(v) => ultimo_ok = Some(v),
                    Err(e) => ultimo_error = Some(e),
                }
            }
        }
    }
    if let Some(v) = ultimo_ok {
        return Ok(v);
    }
    if let Some(e) = ultimo_error {
        return Err(e);
    }
    serde_json::from_str(limpio)
}

/// Todos los textos de los eventos JSONL, en orden.
pub(super) fn textos_jsonl(stdout: &str) -> impl DoubleEndedIterator<Item = String> + '_ {
    stdout.lines().filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok()).filter_map(|v| {
        v.pointer("/item/text").or_else(|| v.pointer("/msg/message")).or_else(|| v.get("text"))
            .or_else(|| v.pointer("/result/response"))
                .or_else(|| v.get("result")).and_then(Value::as_str).map(str::to_owned)
    }).filter(|t| !t.trim().is_empty()).chain(textos_por_pasos(stdout))
}

/// Texto de las respuestas de agy armado con los `text_delta` de cada paso, por si el
/// evento final `result.response` llega vacío.
pub(super) fn textos_por_pasos(stdout: &str) -> Vec<String> {
    let mut pasos: Vec<(i64, String)> = Vec::new();
    for l in stdout.lines() {
        let Ok(v) = serde_json::from_str::<Value>(l.trim()) else { continue };
        let Some(u) = v.get("step_update") else { continue };
        if u.get("step_type").and_then(Value::as_str) != Some("agent_response") { continue; }
        let Some(d) = u.get("text_delta").and_then(Value::as_str) else { continue };
        let idx = u.get("step_index").and_then(Value::as_i64).unwrap_or(0);
        match pasos.iter_mut().find(|(i, _)| *i == idx) {
            Some((_, t)) => t.push_str(d),
            None => pasos.push((idx, d.to_string())),
        }
    }
    pasos.into_iter().map(|(_, t)| t).filter(|t| !t.trim().is_empty()).collect()
}

/// Texto final de la respuesta: Claude envuelve en JSON; Codex y agy emiten eventos por línea.
pub(crate) fn texto_final(agente: &str, stdout: &str) -> String {
    if agente == "gemini" {
        return serde_json::from_str::<Value>(stdout).ok()
            .and_then(|v| v["response"].as_str().map(str::to_owned))
            .or_else(|| {
                super::evento_terminal::extraer_objetos_json(stdout)
                    .into_iter()
                    .rev()
                    .find_map(|v| v["response"].as_str().map(str::to_owned))
            })
            .unwrap_or_else(|| stdout.to_string());
    }
    if agente == "claude" {
        if let Some(texto) = super::evento_terminal::extraer_objetos_json(stdout)
            .into_iter()
            .rev()
            .find_map(|v| v.get("result").and_then(Value::as_str).map(str::to_owned))
        {
            return texto;
        }
        return claude_final_text(stdout);
    }
    // Último mensaje de texto de los eventos JSONL; si no hay eventos, la salida tal cual.
    let mut ultimo = None;
    for linea in stdout.lines() {
        if let Ok(v) = serde_json::from_str::<Value>(linea.trim()) {
            let texto = v.pointer("/item/text")
                .or_else(|| v.pointer("/msg/message"))
                .or_else(|| v.get("text"))
                .or_else(|| v.pointer("/result/response"))
                .or_else(|| v.get("result"))
                .and_then(Value::as_str);
            if let Some(t) = texto { ultimo = Some(t.to_string()); }
        }
    }
    ultimo
        .filter(|t| !t.trim().is_empty())
        .or_else(|| textos_por_pasos(stdout).pop())
        .unwrap_or_else(|| stdout.to_string())
}

