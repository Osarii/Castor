//! Tokens por modelo del historial local de Codex (`$CODEX_HOME/sessions`).
//! Solo se leen cantidades de tokens, el modelo y la fecha; nunca mensajes ni rutas.
use super::claude::{Acumulado, UsoLocal, SEMANA};
use serde_json::Value;
use std::{fs, io::{BufRead, BufReader}, path::Path, time::UNIX_EPOCH};

fn numero(v: &Value, clave: &str) -> u64 { v.get(clave).and_then(Value::as_u64).unwrap_or(0) }

pub(super) fn consultar(codex_home: &Path, ahora: u64) -> Result<UsoLocal, String> {
    let mut acumulado = Acumulado::default();
    let mut pendientes = vec![codex_home.join("sessions")];
    while let Some(dir) = pendientes.pop() {
        let Ok(meta) = fs::symlink_metadata(&dir) else { continue };
        if !meta.is_dir() { continue; }
        let Ok(entradas) = fs::read_dir(&dir) else { continue };
        for entrada in entradas.flatten() {
            let Ok(tipo) = entrada.file_type() else { continue };
            let ruta = entrada.path();
            if tipo.is_dir() { pendientes.push(ruta); continue; }
            if !tipo.is_file() || ruta.extension().and_then(|x| x.to_str()) != Some("jsonl") { continue; }
            let reciente = entrada.metadata().ok().and_then(|m| m.modified().ok())
                .and_then(|f| f.duration_since(UNIX_EPOCH).ok())
                .is_none_or(|f| f.as_secs() >= ahora.saturating_sub(SEMANA));
            if !reciente { continue; }
            let Ok(archivo) = fs::File::open(&ruta) else { continue };
            let mut modelo = String::new();
            for linea in BufReader::new(archivo).lines() {
                let Ok(linea) = linea else { break };
                if !linea.contains("\"turn_context\"") && !linea.contains("\"token_count\"") { continue; }
                let Ok(dato) = serde_json::from_str::<Value>(&linea) else { continue };
                let carga = &dato["payload"];
                if dato["type"] == "turn_context" {
                    if let Some(m) = carga["model"].as_str() { modelo = m.chars().take(64).collect(); }
                    continue;
                }
                if carga["type"] != "token_count" { continue; }
                let uso = &carga["info"]["last_token_usage"];
                if !uso.is_object() { continue; }
                let Some(fecha) = dato["timestamp"].as_str().and_then(fiber_rs::objetivos::parsear_tiempo_rfc3339) else { continue };
                if fecha > ahora { continue; }
                acumulado.hay_uso = true;
                let cache = numero(uso, "cached_input_tokens");
                let entrada = numero(uso, "input_tokens").saturating_sub(cache);
                acumulado.sumar(&modelo, ahora - fecha, [entrada, numero(uso, "output_tokens"), numero(uso, "cache_write_input_tokens"), cache]);
            }
        }
    }
    acumulado.uso().ok_or_else(|| "No hay registros de tokens en el historial local de este perfil de Codex.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn suma_tokens_por_modelo_y_ventana_sin_contar_la_cache_como_entrada() {
        let dir = std::env::temp_dir().join(format!("codex-uso-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(dir.join("sessions/2026/12/06")).unwrap();
        let ahora = fiber_rs::objetivos::parsear_tiempo_rfc3339("2026-12-06T12:00:00Z").unwrap();
        let contexto = |m: &str| serde_json::json!({"timestamp": "2026-12-01T00:00:00Z", "type": "turn_context", "payload": {"model": m, "cwd": "/privado"}}).to_string();
        let conteo = |ts: &str, entrada: u64, cache: u64| serde_json::json!({"timestamp": ts, "type": "event_msg", "payload": {"type": "token_count",
            "info": {"last_token_usage": {"input_tokens": entrada, "cached_input_tokens": cache, "output_tokens": 5}}}}).to_string();
        let sin_info = serde_json::json!({"timestamp": "2026-12-06T11:00:00Z", "type": "event_msg", "payload": {"type": "token_count", "info": null}}).to_string();
        fs::write(dir.join("sessions/2026/12/06/rollout.jsonl"), [
            contexto("gpt-6.2-sol"), conteo("2026-12-06T11:00:00Z", 100, 40), sin_info,
            contexto("gpt-6-luna"), conteo("2026-12-04T11:00:00Z", 10, 0), "{".into(),
        ].join("\n")).unwrap();
        let uso = consultar(&dir, ahora).unwrap();
        assert_eq!(uso.modelos_cinco_horas.len(), 1);
        let sol = &uso.modelos_cinco_horas[0];
        assert_eq!((sol.modelo.as_str(), sol.entrada, sol.cache_lectura, sol.salida), ("gpt-6.2-sol", 60, 40, 5));
        assert_eq!(uso.modelos_siete_dias.len(), 2);
        assert_eq!(uso.ultimos_siete_dias, 105 + 15);
        assert!(consultar(&dir.join("nada"), ahora).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
