use chrono::{DateTime, Datelike, Utc};
use serde::Serialize;
use std::{collections::BTreeMap, fs, path::Path};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FilaUso {
    pub periodo: String,
    pub mision: String,
    pub proveedor: String,
    pub rol: String,
    pub entrada: Option<u64>,
    pub salida: Option<u64>,
    pub costo_usd: Option<f64>,
    pub limite: Option<u64>,
    pub reinicio: Option<String>,
}

pub fn resumir_directorios(dirs: &[&Path]) -> Result<Vec<FilaUso>, std::io::Error> {
    let mut rows: BTreeMap<(String, String, String, String), FilaUso> = BTreeMap::new();
    for dir in dirs {
        if !dir.exists() {
            continue;
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            if entry.path().extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let Ok(bytes) = fs::read(entry.path()) else {
                continue;
            };
            let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
                continue;
            };
            let Some(mision) = value
                .get("id")
                .or_else(|| value.get("run_id"))
                .and_then(|v| v.as_str())
            else {
                continue;
            };
            let Some(receipts) = value
                .get("receipts")
                .or_else(|| value.get("cli_receipts"))
                .and_then(|v| v.as_array())
            else {
                continue;
            };
            for receipt in receipts {
                let (Some(proveedor), Some(rol), Some(fecha)) = (
                    receipt.get("provider").and_then(|v| v.as_str()),
                    receipt.get("role").and_then(|v| v.as_str()),
                    receipt.get("started_at").and_then(|v| v.as_str()),
                ) else {
                    continue;
                };
                let Ok(fecha) = DateTime::parse_from_rfc3339(fecha) else {
                    continue;
                };
                let fecha = fecha.with_timezone(&Utc);
                let semana = fecha.iso_week();
                let periodos = [
                    format!("misión:{mision}"),
                    format!("día:{}", fecha.format("%Y-%m-%d")),
                    format!("semana:{}-{:02}", semana.year(), semana.week()),
                ];
                let usage = receipt.get("usage");
                for periodo in periodos {
                    let key = (
                        periodo.clone(),
                        if periodo.starts_with("misión:") {
                            mision.to_owned()
                        } else {
                            "todos".to_owned()
                        },
                        proveedor.to_owned(),
                        rol.to_owned(),
                    );
                    let row = rows.entry(key.clone()).or_insert_with(|| FilaUso {
                        periodo: key.0,
                        mision: key.1,
                        proveedor: key.2,
                        rol: key.3,
                        entrada: None,
                        salida: None,
                        costo_usd: None,
                        limite: None,
                        reinicio: None,
                    });
                    sumar_u64(
                        &mut row.entrada,
                        usage
                            .and_then(|u| u.get("input_tokens"))
                            .and_then(|v| v.as_u64()),
                    );
                    sumar_u64(
                        &mut row.salida,
                        usage
                            .and_then(|u| u.get("output_tokens"))
                            .and_then(|v| v.as_u64()),
                    );
                    if let Some(cost) = usage
                        .and_then(|u| u.get("total_cost_usd"))
                        .and_then(|v| v.as_f64())
                        .filter(|v| v.is_finite() && *v >= 0.0)
                    {
                        *row.costo_usd.get_or_insert(0.0) += cost;
                    }
                    // Provider receipts currently contain no quota or reset data.
                }
            }
        }
    }
    Ok(rows.into_values().collect())
}

fn sumar_u64(total: &mut Option<u64>, value: Option<u64>) {
    if let Some(value) = value {
        *total = Some(total.unwrap_or(0).saturating_add(value));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lee_el_formato_real_de_evidencia() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("r.json"), r#"{"run_id":"r1","cli_receipts":[{"provider":"claude","role":"supervisor","started_at":"2026-10-27T02:23:49.994Z","usage":{"input_tokens":7,"output_tokens":3}}]}"#).unwrap();
        let rows = resumir_directorios(&[dir.path()]).unwrap();
        assert_eq!(rows.len(), 3);
        assert!(rows
            .iter()
            .all(|r| r.entrada == Some(7) && r.salida == Some(3)));
    }

    #[test]
    fn suma_solo_datos_informados() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("a.json"), r#"{"id":"m1","receipts":[{"provider":"claude","role":"auditor","started_at":"2026-11-16T12:00:00Z","usage":{"input_tokens":4,"total_cost_usd":0.02}},{"provider":"claude","role":"auditor","started_at":"2026-11-16T13:00:00Z","usage":{"input_tokens":6}}]}"#).unwrap();
        let rows = resumir_directorios(&[dir.path()]).unwrap();
        assert_eq!(rows.len(), 3);
        assert!(rows.iter().all(|r| r.entrada == Some(10)
            && r.salida.is_none()
            && r.costo_usd == Some(0.02)
            && r.limite.is_none()
            && r.reinicio.is_none()));
    }
}
