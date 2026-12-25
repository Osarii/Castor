//! Lector único del evento terminal de salida por proveedor (Claude, Codex, Gemini, Agy).
//! Clasifica éxito, fallo, cuota o denegación de permiso a partir de eventos estructurados,
//! usando el texto libre solo para diagnóstico o cuando el proceso salió con código distinto de cero.

use serde_json::Value;

use crate::isolation::SalidaAislada;

const MAX_ESCANEO_BYTES: usize = 2 * 1024 * 1024;
const MAX_UNIX_TS: u64 = 253_402_300_799;
const MAX_RETRY_AFTER_SECS: u64 = 31_536_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EstadoTerminal {
    Exito,
    Fallo { motivo: String },
    Cuota { motivo: String, hasta: Option<u64> },
    Permiso { motivo: String },
}

impl EstadoTerminal {
    pub(crate) fn es_exito(&self) -> bool {
        matches!(self, Self::Exito)
    }

    pub(crate) fn es_cuota(&self) -> bool {
        matches!(self, Self::Cuota { .. })
    }

    pub(crate) fn motivo(&self) -> Option<&str> {
        match self {
            Self::Exito => None,
            Self::Fallo { motivo } | Self::Cuota { motivo, .. } | Self::Permiso { motivo } => {
                Some(motivo.as_str())
            }
        }
    }
}

/// Extrae todos los objetos JSON de nivel superior en `texto`, tolerando prosa intercalada,
/// JSONL y JSON multilínea con sangría.
pub(crate) fn extraer_objetos_json(texto: &str) -> Vec<Value> {
    let tramo = if texto.len() > MAX_ESCANEO_BYTES {
        let mut inicio = texto.len() - MAX_ESCANEO_BYTES;
        while inicio < texto.len() && !texto.is_char_boundary(inicio) {
            inicio += 1;
        }
        &texto[inicio..]
    } else {
        texto
    };
    let mut objetos = Vec::new();
    let mut i = 0;
    while let Some(rel) = tramo[i..].find('{') {
        let inicio = i + rel;
        let mut stream = serde_json::Deserializer::from_str(&tramo[inicio..]).into_iter::<Value>();
        if let Some(Ok(val)) = stream.next() {
            if val.is_object() {
                objetos.push(val);
                let avance = stream.byte_offset().max(1);
                i = inicio + avance;
                continue;
            }
        }
        i = inicio + 1;
    }
    objetos
}

pub(crate) fn es_texto_cuota(s: &str) -> bool {
    let s = s.replace('’', "'").to_ascii_lowercase();
    s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .any(|p| matches!(p, "quota" | "429"))
        || [
            "insufficient_quota",
            "usage_limit_reached",
            "rate_limit_exceeded",
            "quota_exceeded",
            "resource_exhausted",
            "quota exhausted",
            "quota exceeded",
            "usage limit",
            "rate limit",
            "limit reached",
            "cuota agotada",
            "out of credits",
            "credit balance is too low",
            "you've hit your limit",
            "hit your limit",
            "out of extra usage",
        ]
        .iter()
        .any(|p| s.contains(p))
}

pub(crate) fn es_texto_permiso(s: &str) -> bool {
    let s = s.to_ascii_lowercase();
    [
        "tool permission denied",
        "permission_denied",
        "tool execution denied",
        "denied tool",
        "permission request denied",
    ]
    .iter()
    .any(|marca| s.contains(marca))
}

fn extraer_hasta_cuota(v: &Value, ahora: u64) -> Option<u64> {
    let buscar = |obj: &Value| {
        ["resetsAt", "reset_at", "resets_at"]
            .iter()
            .find_map(|k| obj[*k].as_u64().filter(|n| *n > ahora && *n <= MAX_UNIX_TS))
            .or_else(|| {
                obj["retry_after"]
                    .as_u64()
                    .filter(|s| *s > 0 && *s <= MAX_RETRY_AFTER_SECS)
                    .and_then(|s| ahora.checked_add(s))
            })
    };
    v.get("error")
        .filter(|e| e.is_object())
        .and_then(buscar)
        .or_else(|| buscar(v))
}

fn texto_motivo(v: &Value) -> String {
    let candidato = if v.get("is_error") == Some(&Value::Bool(true)) {
        v.get("result")
            .filter(|r| !r.is_null() && r.as_str().is_none_or(|s| !s.trim().is_empty()))
            .or_else(|| v.pointer("/error/message"))
            .or_else(|| v.get("error"))
            .or_else(|| v.get("message"))
    } else {
        v.pointer("/error/message")
            .or_else(|| v.pointer("/result/error/message"))
            .or_else(|| v.pointer("/result/error"))
            .or_else(|| v.get("error"))
            .or_else(|| v.get("message"))
            .or_else(|| v.get("result"))
    };
    match candidato {
        Some(Value::String(s)) if !s.trim().is_empty() => s.trim().to_string(),
        Some(otro) if !otro.is_null() => otro.to_string(),
        _ => v.to_string(),
    }
}

fn clasificar_error_objeto(v: &Value, ahora: u64) -> EstadoTerminal {
    let motivo = texto_motivo(v);
    let serializado = v.to_string();
    if es_texto_cuota(&motivo) || es_texto_cuota(&serializado) {
        return EstadoTerminal::Cuota {
            hasta: extraer_hasta_cuota(v, ahora)
                .or_else(|| crate::cuota_espera::extraer_hora_reinicio_texto(&motivo, ahora))
                .or_else(|| crate::cuota_espera::extraer_hora_reinicio_texto(&serializado, ahora)),
            motivo,
        };
    }
    if es_texto_permiso(&motivo) || es_texto_permiso(&serializado) {
        return EstadoTerminal::Permiso { motivo };
    }
    EstadoTerminal::Fallo { motivo }
}

fn tiene_permission_denials(v: &Value) -> bool {
    v.get("permission_denials")
        .and_then(Value::as_array)
        .is_some_and(|arr| !arr.is_empty())
}

fn clasificar_objeto(agente: &str, v: &Value, ahora: u64) -> Option<EstadoTerminal> {
    if tiene_permission_denials(v) {
        let motivo = v
            .get("permission_denials")
            .map(Value::to_string)
            .unwrap_or_else(|| "permission_denied".into());
        return Some(EstadoTerminal::Permiso { motivo });
    }
    let tipo = v.get("type").and_then(Value::as_str);
    let evento = v.get("event").and_then(Value::as_str);
    let is_error = v.get("is_error").and_then(Value::as_bool);
    let tiene_error = v.get("error").is_some_and(|e| !e.is_null());

    match agente {
        "claude" => {
            if is_error == Some(true) || tipo == Some("error") || tiene_error {
                return Some(clasificar_error_objeto(v, ahora));
            }
            if tipo == Some("result") || is_error == Some(false) {
                return Some(EstadoTerminal::Exito);
            }
            None
        }
        "codex" => {
            if tipo == Some("turn.failed") || tipo == Some("error") || is_error == Some(true) || tiene_error {
                return Some(clasificar_error_objeto(v, ahora));
            }
            if tipo == Some("turn.completed") {
                return Some(EstadoTerminal::Exito);
            }
            None
        }
        "agy" | "antigravity" => {
            if evento == Some("error") || tipo == Some("error") || is_error == Some(true) || tiene_error {
                return Some(clasificar_error_objeto(v, ahora));
            }
            if evento == Some("result") || v.get("result").is_some_and(Value::is_object) {
                let res = v.get("result").unwrap_or(v);
                let status = res.get("status").and_then(Value::as_str).unwrap_or("");
                if status.eq_ignore_ascii_case("ERROR")
                    || status.eq_ignore_ascii_case("FAILED")
                    || res.get("error").is_some_and(|e| !e.is_null())
                {
                    return Some(clasificar_error_objeto(v, ahora));
                }
                if status.eq_ignore_ascii_case("SUCCESS") || status.eq_ignore_ascii_case("OK") {
                    return Some(EstadoTerminal::Exito);
                }
            }
            None
        }
        "gemini" => {
            if is_error == Some(true) || tipo == Some("error") || tiene_error {
                return Some(clasificar_error_objeto(v, ahora));
            }
            if v.get("response").and_then(Value::as_str).is_some() {
                return Some(EstadoTerminal::Exito);
            }
            None
        }
        _ => {
            if tipo == Some("turn.failed")
                || tipo == Some("error")
                || evento == Some("error")
                || is_error == Some(true)
                || tiene_error
            {
                return Some(clasificar_error_objeto(v, ahora));
            }
            if evento == Some("result") {
                let res = v.get("result").unwrap_or(v);
                let status = res.get("status").and_then(Value::as_str).unwrap_or("");
                if status.eq_ignore_ascii_case("ERROR")
                    || status.eq_ignore_ascii_case("FAILED")
                    || res.get("error").is_some_and(|e| !e.is_null())
                {
                    return Some(clasificar_error_objeto(v, ahora));
                }
                if status.eq_ignore_ascii_case("SUCCESS") || status.eq_ignore_ascii_case("OK") {
                    return Some(EstadoTerminal::Exito);
                }
            }
            if tipo == Some("turn.completed") || (tipo == Some("result") && is_error == Some(false)) {
                return Some(EstadoTerminal::Exito);
            }
            None
        }
    }
}

pub(crate) fn analizar(agente: &str, salida: &SalidaAislada) -> EstadoTerminal {
    let ahora = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    analizar_con_ahora(agente, salida, ahora)
}

pub(crate) fn analizar_con_ahora(agente: &str, salida: &SalidaAislada, ahora: u64) -> EstadoTerminal {
    let objetos_stdout = extraer_objetos_json(&salida.stdout);
    let terminal_stdout = objetos_stdout
        .iter()
        .rev()
        .find_map(|v| clasificar_objeto(agente, v, ahora));

    if let Some(estado) = terminal_stdout.as_ref().filter(|e| !e.es_exito()) {
        return estado.clone();
    }

    let objetos_stderr = extraer_objetos_json(&salida.stderr);
    if let Some(estado) = objetos_stderr
        .iter()
        .rev()
        .find_map(|v| clasificar_objeto(agente, v, ahora))
        .filter(|e| !e.es_exito())
    {
        return estado;
    }

    if salida.exit_code != 0 {
        if es_texto_permiso(&salida.stderr)
            || (terminal_stdout.is_none() && es_texto_permiso(&salida.stdout))
        {
            return EstadoTerminal::Permiso {
                motivo: motivo_libre(salida),
            };
        }
        if es_texto_cuota(&salida.stderr)
            || (terminal_stdout.is_none() && es_texto_cuota(&salida.stdout))
        {
            let motivo = motivo_libre(salida);
            let hasta = crate::cuota_espera::extraer_hora_reinicio_texto(&motivo, ahora)
                .or_else(|| crate::cuota_espera::extraer_hora_reinicio_texto(&salida.stderr, ahora))
                .or_else(|| crate::cuota_espera::extraer_hora_reinicio_texto(&salida.stdout, ahora));
            return EstadoTerminal::Cuota { motivo, hasta };
        }
        return EstadoTerminal::Fallo {
            motivo: motivo_libre(salida),
        };
    }

    if es_texto_permiso(&salida.stderr) {
        return EstadoTerminal::Permiso {
            motivo: salida.stderr.trim().to_string(),
        };
    }

    EstadoTerminal::Exito
}

fn motivo_libre(salida: &SalidaAislada) -> String {
    for texto in [&salida.stdout, &salida.stderr] {
        if let Some(obj) = extraer_objetos_json(texto).into_iter().rev().next() {
            if let Some(campo) = obj.get("error").or_else(|| obj.get("result")).or_else(|| obj.get("message")) {
                if let Some(s) = campo.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                    return s.to_string();
                }
            }
        }
    }
    let err = salida.stderr.trim();
    if !err.is_empty() {
        return err.to_string();
    }
    salida.stdout.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn salida(exit_code: i32, stdout: &str, stderr: &str) -> SalidaAislada {
        SalidaAislada {
            exit_code,
            stdout: stdout.into(),
            stderr: stderr.into(),
        }
    }

    #[test]
    fn is_error_seguido_de_otra_linea_es_fallo() {
        let s = salida(
            0,
            "{\"type\":\"result\",\"is_error\":true,\"result\":\"fallo interno\"}\nlinea posterior de telemetria",
            "",
        );
        assert_eq!(
            analizar_con_ahora("claude", &s, 1000),
            EstadoTerminal::Fallo {
                motivo: "fallo interno".into()
            }
        );
    }

    #[test]
    fn codex_turn_failed_con_codigo_cero_es_fallo() {
        let s = salida(
            0,
            "{\"type\":\"thread.started\"}\n{\"type\":\"turn.started\"}\n{\"type\":\"turn.failed\",\"error\":{\"message\":\"context window exceeded\"}}",
            "",
        );
        assert_eq!(
            analizar_con_ahora("codex", &s, 1000),
            EstadoTerminal::Fallo {
                motivo: "context window exceeded".into()
            }
        );
    }

    #[test]
    fn dictamen_pass_que_menciona_permission_denied_es_exito() {
        let s = salida(
            0,
            r#"{"type":"result","is_error":false,"result":"{\"verdict\":\"PASS\",\"reviewed_files\":[\"src/a.rs\"],\"findings\":[{\"file\":\"src/a.rs\",\"message\":\"Maneja permission_denied correctamente\",\"severity\":\"low\"}]}"}"#,
            "",
        );
        assert_eq!(analizar_con_ahora("claude", &s, 1000), EstadoTerminal::Exito);

        let codex = salida(
            0,
            "{\"type\":\"item.completed\",\"item\":{\"text\":\"{\\\"verdict\\\":\\\"PASS\\\",\\\"findings\\\":[{\\\"file\\\":\\\"a.rs\\\",\\\"message\\\":\\\"permission_denied cubierto\\\",\\\"severity\\\":\\\"low\\\"}]}\"}}\n{\"type\":\"turn.completed\"}",
            "",
        );
        assert_eq!(analizar_con_ahora("codex", &codex, 1000), EstadoTerminal::Exito);
    }

    #[test]
    fn error_de_cuota_multilinea_con_codigo_cero_es_cuota() {
        let s = salida(
            0,
            "{\n  \"type\": \"result\",\n  \"is_error\": true,\n  \"result\": \"You've hit your limit\",\n  \"resets_at\": 2000\n}\n",
            "",
        );
        assert_eq!(
            analizar_con_ahora("claude", &s, 1000),
            EstadoTerminal::Cuota {
                motivo: "You've hit your limit".into(),
                hasta: Some(2000),
            }
        );
        assert_eq!(
            analizar_con_ahora("", &s, 1000),
            EstadoTerminal::Cuota {
                motivo: "You've hit your limit".into(),
                hasta: Some(2000),
            }
        );
    }

    #[test]
    fn permission_denials_de_claude_o_turn_failed_con_permiso_es_permiso() {
        let claude = salida(
            0,
            r#"{"type":"result","is_error":false,"permission_denials":[{"tool":"Bash"}],"result":"{}"}"#,
            "",
        );
        assert!(matches!(
            analizar_con_ahora("claude", &claude, 1000),
            EstadoTerminal::Permiso { .. }
        ));
        let codex = salida(
            0,
            r#"{"type":"turn.failed","error":{"message":"tool permission denied"}}"#,
            "",
        );
        assert!(matches!(
            analizar_con_ahora("codex", &codex, 1000),
            EstadoTerminal::Permiso { .. }
        ));
    }
}

pub(crate) fn extraer_json<T: serde::de::DeserializeOwned>(texto: &str) -> Result<T, serde_json::Error> {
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
    for objeto in extraer_objetos_json(limpio) {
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
