use super::*;

/// None: lectura incompleta; Some(None): cuota disponible; Some(Some): agotada.
pub(super) fn lectura(v: &Value) -> Option<Option<Bloqueo>> {
    if !v["motivo"].is_null() { return None; }
    let datos = v.get("datos")?;
    let ventanas: Vec<_> = ["primary", "secondary"].into_iter().filter_map(|k| datos.get(k).filter(|v| !v.is_null())).collect();
    if ventanas.is_empty() { return None; }
    let mut agotadas = Vec::new();
    let mut completa = ventanas.len() == 2;
    for v in ventanas {
        let Some(usado) = v["usedPercent"].as_f64().filter(|n| n.is_finite() && (0.0..=100.0).contains(n)) else { completa = false; continue; };
        if usado >= 100.0 { agotadas.push(v["resetsAt"].as_u64().filter(|t| *t > super::super::lecciones::ahora() && *t <= 253_402_300_799)); }
    }
    if agotadas.is_empty() { completa.then_some(None) }
    else { Some(Some(Bloqueo { desde_ms: ahora_ms(), hasta: if agotadas.iter().any(Option::is_none) { None } else { agotadas.into_iter().flatten().max() } })) }
}
fn agotado(s: &str) -> bool {
    let s = s.to_ascii_lowercase();
    s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|p| matches!(p, "quota" | "429"))
        || ["insufficient_quota", "usage_limit_reached", "rate_limit_exceeded", "quota_exceeded", "resource_exhausted", "quota exhausted", "quota exceeded", "usage limit", "rate limit", "cuota agotada", "out of credits", "credit balance is too low", "you've hit your limit", "out of extra usage"].iter().any(|p| s.contains(p))
}
fn bloqueo(v: &Value, ahora: u64) -> Option<Bloqueo> {
    if !agotado(&v.to_string()) { return None; }
    let hasta = ["resetsAt", "reset_at", "resets_at"].iter().find_map(|k| v[*k].as_u64().filter(|n| *n > ahora && *n <= 253_402_300_799))
        .or_else(|| v["retry_after"].as_u64().filter(|s| *s > 0 && *s <= 31_536_000).and_then(|s| ahora.checked_add(s)));
    Some(Bloqueo { hasta, desde_ms: ahora_ms() })
}
pub(super) fn salida(s: &crate::isolation::SalidaAislada, ahora: u64) -> Option<Bloqueo> {
    // Solo errores: nunca clasificar una respuesta exitosa que hable sobre cuotas.
    for linea in s.stdout.lines().rev().take(2048).chain(s.stderr.lines().rev().take(2048)) {
        if let Ok(v) = serde_json::from_str::<Value>(linea) {
            if v["is_error"] == true || v["type"] == "error" || v.get("error").is_some_and(|e| !e.is_null()) {
                if let Some(b) = bloqueo(v.get("error").filter(|e| e.is_object()).unwrap_or(&v), ahora) { return Some(b); }
            }
        }
    }
    if s.exit_code != 0 && (agotado(&s.stderr) || agotado(&s.stdout)) { return Some(Bloqueo { hasta: None, desde_ms: ahora_ms() }); }
    None
}
