//! Reparto determinista de cuentas entre fases (round-robin por proveedor).
//!
//! Solo se usa cuando `politica.repartir_cuentas` está activo. Una cuenta
//! explícita en la tarea siempre gana; el contador de rotación solo avanza con
//! las fases que se asignan aquí, en el orden en que aparecen en el plan.
//! Trabaja únicamente con identificadores de cuenta, nunca con credenciales.

use crate::objetivos::NuevoObjetivo;
use std::collections::BTreeMap;

/// Cuentas elegibles por proveedor (`codex`, `claude`, `agy`).
pub type CuentasDisponibles = BTreeMap<String, Vec<String>>;

/// Normaliza el nombre del agente de una variante al proveedor de cuentas.
pub fn proveedor_de(agente: &str) -> Option<&'static str> {
    match agente {
        "codex" => Some("codex"),
        "claude" => Some("claude"),
        "agy" | "antigravity" => Some("agy"),
        _ => None,
    }
}

/// Valida, deduplica y conserva el orden de las cuentas recibidas.
pub fn normalizar(entrada: &CuentasDisponibles) -> Result<CuentasDisponibles, String> {
    let mut salida = CuentasDisponibles::new();
    for (proveedor, ids) in entrada {
        let Some(canon) = proveedor_de(proveedor) else {
            return Err(format!("Proveedor de cuentas desconocido: {proveedor}"));
        };
        let lista = salida.entry(canon.to_string()).or_default();
        for id in ids {
            crate::cuentas_agente::validar_id(id)?;
            if !lista.contains(id) {
                lista.push(id.clone());
            }
        }
    }
    Ok(salida)
}

/// Asigna `cuenta` a las tareas que no la tienen. Devuelve cuántas asignó.
/// Sin reparto activo, o con menos de dos cuentas del proveedor, no cambia nada.
pub fn repartir(objetivo: &mut NuevoObjetivo, disponibles: &CuentasDisponibles) -> Result<usize, String> {
    if !objetivo.politica.repartir_cuentas {
        return Ok(0);
    }
    let disponibles = normalizar(disponibles)?;
    let mut contadores: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut asignadas = 0;
    for tarea in objetivo.tareas.iter_mut().filter(|t| t.cuenta.is_none()) {
        let Some(proveedor) = tarea.variantes.first().and_then(|v| proveedor_de(&v.agente)) else {
            continue;
        };
        let Some(ids) = disponibles.get(proveedor).filter(|ids| ids.len() >= 2) else {
            continue;
        };
        let n = contadores.entry(proveedor).or_insert(0);
        tarea.cuenta = Some(ids[*n % ids.len()].clone());
        *n += 1;
        asignadas += 1;
    }
    Ok(asignadas)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objetivos::{Politica, TareaInput, Variante};
    use serde_json::json;

    fn objetivo(reparto: bool, tareas: &[(&str, &str, Option<&str>)]) -> NuevoObjetivo {
        NuevoObjetivo {
            cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
            solicitud_id: "s".into(),
            titulo: "t".into(),
            politica: Politica { repartir_cuentas: reparto, ..Politica::default() },
            tareas: tareas
                .iter()
                .map(|(id, agente, cuenta)| TareaInput {
                    id: (*id).into(),
                    criterio: "c".into(),
                    depende_de: vec![],
                    variantes: vec![Variante { agente: (*agente).into(), manifiesto: json!({}) }],
                    revision_manual: false,
                    archivos_aceptacion: vec![],
                    prueba_aceptacion: None,
                    cuenta: cuenta.map(String::from),
                })
                .collect(),
        }
    }

    fn cuentas(codex: &[&str]) -> CuentasDisponibles {
        CuentasDisponibles::from([("codex".to_string(), codex.iter().map(|s| s.to_string()).collect())])
    }

    fn ids(o: &NuevoObjetivo) -> Vec<Option<&str>> {
        o.tareas.iter().map(|t| t.cuenta.as_deref()).collect()
    }

    #[test]
    fn rota_en_orden_y_es_estable() {
        let mut a = objetivo(true, &[("1", "codex", None), ("2", "codex", None), ("3", "codex", None)]);
        let mut b = a.clone();
        assert_eq!(repartir(&mut a, &cuentas(&["uno", "dos"])).unwrap(), 3);
        repartir(&mut b, &cuentas(&["uno", "dos"])).unwrap();
        assert_eq!(ids(&a), vec![Some("uno"), Some("dos"), Some("uno")]);
        assert_eq!(a, b);
    }

    #[test]
    fn la_cuenta_explicita_gana_y_no_consume_turno() {
        let mut o = objetivo(true, &[("1", "codex", Some("fija")), ("2", "codex", None), ("3", "codex", None)]);
        repartir(&mut o, &cuentas(&["uno", "dos"])).unwrap();
        assert_eq!(ids(&o), vec![Some("fija"), Some("uno"), Some("dos")]);
    }

    #[test]
    fn sin_reparto_o_con_una_sola_cuenta_no_cambia_nada() {
        let mut off = objetivo(false, &[("1", "codex", None), ("2", "codex", None)]);
        assert_eq!(repartir(&mut off, &cuentas(&["uno", "dos"])).unwrap(), 0);
        assert_eq!(ids(&off), vec![None, None]);
        let mut una = objetivo(true, &[("1", "codex", None)]);
        assert_eq!(repartir(&mut una, &cuentas(&["uno"])).unwrap(), 0);
        assert_eq!(ids(&una), vec![None]);
    }

    #[test]
    fn cada_proveedor_rota_por_separado_y_valida_ids() {
        let mut o = objetivo(true, &[("1", "codex", None), ("2", "claude", None), ("3", "codex", None), ("4", "claude", None)]);
        let mut d = cuentas(&["c1", "c2"]);
        d.insert("claude".into(), vec!["k1".into(), "k2".into(), "k1".into()]);
        repartir(&mut o, &d).unwrap();
        assert_eq!(ids(&o), vec![Some("c1"), Some("k1"), Some("c2"), Some("k2")]);
        assert!(repartir(&mut o.clone(), &cuentas(&["../mal", "x"])).is_err());
        assert!(normalizar(&CuentasDisponibles::from([("otro".into(), vec![])])).is_err());
    }
}
