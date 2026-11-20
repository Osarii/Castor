//! Parseo de métricas de uso (tokens) de la salida JSON de proveedores
//! (port de `providerUsage` en `server/live-runner.mjs` / `server/provider-usage.test.mjs`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct UsoProveedor {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
}

fn u64_de(obj: &Value, claves: &[&str]) -> u64 {
    for k in claves {
        if let Some(v) = obj.get(*k).and_then(Value::as_u64) {
            return v;
        }
    }
    0
}

/// Extrae tokens de entrada, salida y caché desde la salida JSON o JSONL de un proveedor.
pub fn parsear_uso_proveedor(output: &str) -> Option<UsoProveedor> {
    let mut ultimo: Option<UsoProveedor> = None;

    for linea in output.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Ok(val) = serde_json::from_str::<Value>(linea) {
            if let Some(u) = val.get("usage") {
                ultimo = Some(UsoProveedor {
                    input_tokens: u64_de(u, &["input_tokens", "prompt_tokens"]),
                    output_tokens: u64_de(u, &["output_tokens", "completion_tokens"]),
                    cache_read_tokens: u64_de(u, &["cache_read_input_tokens", "cached_input_tokens"]),
                });
            }
        }
    }

    if ultimo.is_some() {
        return ultimo;
    }

    if let Ok(val) = serde_json::from_str::<Value>(output) {
        if let Some(u) = val.get("usage") {
            return Some(UsoProveedor {
                input_tokens: u64_de(u, &["input_tokens", "prompt_tokens"]),
                output_tokens: u64_de(u, &["output_tokens", "completion_tokens"]),
                cache_read_tokens: u64_de(u, &["cache_read_input_tokens", "cached_input_tokens"]),
            });
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extrae_tokens_desde_json_de_claude_y_jsonl_de_codex() {
        let claude = r#"{"type":"result","usage":{"input_tokens":120,"output_tokens":45,"cache_read_input_tokens":30}}"#;
        assert_eq!(
            parsear_uso_proveedor(claude),
            Some(UsoProveedor {
                input_tokens: 120,
                output_tokens: 45,
                cache_read_tokens: 30,
            })
        );

        let codex = "{\"type\":\"turn.started\"}\n{\"type\":\"turn.completed\",\"usage\":{\"input_tokens\":50,\"output_tokens\":20,\"cached_input_tokens\":10}}\n";
        assert_eq!(
            parsear_uso_proveedor(codex),
            Some(UsoProveedor {
                input_tokens: 50,
                output_tokens: 20,
                cache_read_tokens: 10,
            })
        );

        assert_eq!(parsear_uso_proveedor("salida sin json"), None);
    }
}
