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
#[cfg(test)]
mod tests {
    use crate::proveedor_real::evento_terminal::{analizar_con_ahora, EstadoTerminal};

    #[test]
    fn detecta_error_de_cuota_multilinea_con_codigo_cero() {
        let s = crate::isolation::SalidaAislada {
            exit_code: 0,
            stdout: "{\n  \"type\": \"result\",\n  \"is_error\": true,\n  \"result\": \"quota exceeded\",\n  \"resets_at\": 2000\n}\n".into(),
            stderr: String::new(),
        };
        assert!(matches!(analizar_con_ahora("claude", &s, 1000), EstadoTerminal::Cuota { hasta: Some(2000), .. }));
    }
}
