//! OSV bajo demanda: solo ecosistema, nombre público y versión exacta.
use fiber_rs::cerebro::seguridad::{self, Paquete, Respuesta};
use serde_json::{json, Value};
use std::{path::PathBuf, time::{Duration, SystemTime, UNIX_EPOCH}};

fn consulta(paquetes: &[Paquete]) -> Value {
    json!({"queries":paquetes.iter().map(|p| json!({"package":{"ecosystem":p.ecosistema,"name":p.nombre},"version":p.version})).collect::<Vec<_>>()})
}
fn interpretar(v: &Value, paquetes: &[Paquete]) -> Result<Vec<Respuesta>, ()> {
    let resultados = v["results"].as_array().filter(|a| a.len() == paquetes.len()).ok_or(())?;
    let ahora = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| ())?.as_secs();
    resultados.iter().zip(paquetes).map(|(r,p)| {
        let o = r.as_object().ok_or(())?;
        if o.keys().any(|k| k != "vulns") { return Err(()); }
        let vulnerable = match o.get("vulns") {
            None => false,
            Some(v) => {
                let a = v.as_array().ok_or(())?;
                if a.iter().any(|v| v["id"].as_str().is_none_or(|id| id.is_empty() || id.len() > 256)) { return Err(()); }
                !a.is_empty()
            }
        };
        Ok(Respuesta { paquete:p.clone(), vulnerable, consultado:ahora })
    }).collect()
}
async fn osv(paquetes: &[Paquete]) -> Result<Vec<Respuesta>, ()> {
    if paquetes.is_empty() { return Ok(vec![]); }
    let cliente = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(4)).timeout(Duration::from_secs(12)).build().map_err(|_| ())?;
    let mut r = cliente.post("https://api.osv.dev/v1/querybatch").json(&consulta(paquetes)).send().await.map_err(|_| ())?;
    if !r.status().is_success() { return Err(()); }
    let mut bytes = Vec::new();
    while let Some(b) = r.chunk().await.map_err(|_| ())? {
        if bytes.len() + b.len() > 256 * 1024 { return Err(()); }
        bytes.extend_from_slice(&b);
    }
    interpretar(&serde_json::from_slice::<Value>(&bytes).map_err(|_| ())?, paquetes)
}
pub async fn consultar(data: PathBuf, v: Value) -> Result<Value, String> {
    let repo = v["repo"].as_str().filter(|s| !s.is_empty() && s.len() <= 4096).ok_or("CEREBRO_SEGURIDAD: falta el proyecto")?;
    let repo = PathBuf::from(repo);
    let d = data.clone(); let r = repo.clone();
    let informe = tauri::async_runtime::spawn_blocking(move || {
        let t = seguridad::tarea_local(&r)?;
        seguridad::analizar(&d, &t)
    }).await.map_err(|_| "CEREBRO_SEGURIDAD: no se pudo analizar")?
        .map_err(|_| "CEREBRO_SEGURIDAD: no se pudo leer el cambio; revisa el proyecto")?;
    let paquetes: Vec<_> = informe.paquetes.into_iter().filter(|p| p.version != "sin-version-exacta").collect();
    // Un fallo invalida también resultados anteriores: jamás convertir falta de red en bien.
    let respuestas = osv(&paquetes).await.unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || {
        seguridad::guardar_respuestas(&data, &repo, respuestas)?;
        seguridad::comando(&data, "seguridad_analizar", json!({"repo":repo}))
    }).await.map_err(|_| "CEREBRO_SEGURIDAD: no se pudo preparar el informe")?
        .map_err(|_| "CEREBRO_SEGURIDAD: no se pudo guardar o releer; vuelve a comprobar".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn paquete() -> Paquete { Paquete { ecosistema:"npm".into(),nombre:"react".into(),version:"1.2.3".into() } }
    #[test]
    fn solo_metadatos_y_respuestas_simuladas_estrictas() {
        let p = vec![paquete()];
        assert_eq!(consulta(&p), json!({"queries":[{"package":{"ecosystem":"npm","name":"react"},"version":"1.2.3"}]}));
        assert!(!interpretar(&json!({"results":[{}]}), &p).unwrap()[0].vulnerable);
        assert!(interpretar(&json!({"results":[{"vulns":[{"id":"SIMULADA-1"}]}]}), &p).unwrap()[0].vulnerable);
        for v in [json!({}),json!({"results":[]}),json!({"results":[null]}),json!({"results":[{"vulns":null}]}),json!({"results":[{"error":"sin red"}]}),json!({"results":[{"vulns":[{}]}]})] { assert!(interpretar(&v,&p).is_err()); }
    }
}
