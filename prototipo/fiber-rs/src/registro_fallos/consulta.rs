use super::*;
use serde_json::{json, Value};
use std::{collections::BTreeMap, io::{BufRead, BufReader}};

pub(crate) fn desde_fecha(fecha: &str) -> Result<u64, String> {
    if fecha.len() != 10 || !fecha.bytes().enumerate().all(|(i,b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() }) {
        return Err("desde debe ser AAAA-MM-DD".into());
    }
    let ts = crate::objetivos::parsear_tiempo_rfc3339(&format!("{fecha}T00:00:00Z")).ok_or("Fecha desde inválida")?;
    if &crate::objetivos::formatear_rfc3339(ts)[..10] != fecha { return Err("Fecha desde inválida".into()); }
    Ok(ts)
}

/// Solo abre archivos existentes para lectura. El límite afecta a recientes, no a los conteos.
pub fn resumen(data: &Path, args: &Value) -> Result<Value, String> {
    let texto = |k: &str| -> Result<Option<&str>, String> {
        args.get(k).map(|v| v.as_str().ok_or_else(|| format!("{k} debe ser texto"))).transpose()
    };
    let desde = texto("desde")?.map(desde_fecha).transpose()?.unwrap_or(0);
    let proyecto = texto("proyecto")?;
    let agente = texto("agente")?;
    let culpa = texto("clasificacion")?;
    if culpa.is_some_and(|c| !["ia", "motor", "entorno", "indeterminado"].contains(&c)) { return Err("Clasificación inválida".into()); }
    let limite = args.get("limite").map(|v| v.as_u64().ok_or("limite debe ser un entero positivo")).transpose()?.unwrap_or(10).min(1000) as usize;
    let dir = data.join("registro-fallos");
    let mut registros = Vec::new();
    let mut invalidas = 0;
    match std::fs::read_dir(&dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {},
        Err(e) => return Err(e.to_string()),
        Ok(archivos) => for archivo in archivos {
            let archivo = archivo.map_err(|e| e.to_string())?;
            let nombre = archivo.file_name().to_string_lossy().into_owned();
            if nombre.len() != 13 || !nombre.ends_with(".jsonl") || !archivo.file_type().map_err(|e| e.to_string())?.is_file() { continue; }
            let f = std::fs::File::open(archivo.path()).map_err(|e| e.to_string())?;
            for linea in BufReader::new(f).lines() {
                let linea = linea.map_err(|e| e.to_string())?;
                let Ok(mut i) = serde_json::from_str::<Incidente>(&linea) else { invalidas += 1; continue };
                if i.ts < desde || proyecto.is_some_and(|p| p != i.proyecto.id && p != i.proyecto.nombre)
                    || agente.is_some_and(|a| i.agente.proveedor.as_deref() != Some(a) && i.agente.modelo.as_deref() != Some(a))
                    || culpa.is_some_and(|c| json!(i.clasificacion) != c) { continue; }
                i.motivo_crudo = recortar(&crate::secretos::redactar(&i.motivo_crudo), 200);
                registros.push(i);
            }
        },
    }
    let total = registros.len();
    let mut clases: BTreeMap<String, usize> = ["ia", "motor", "entorno", "indeterminado"].map(|s| (s.into(),0)).into();
    let mut subcausas = BTreeMap::<String, usize>::new();
    let mut motor = BTreeMap::<String, usize>::new();
    for i in &registros {
        let c = json!(i.clasificacion).as_str().unwrap().to_owned();
        let s = json!(i.subcausa).as_str().unwrap().to_owned();
        *clases.entry(c).or_default() += 1;
        *subcausas.entry(s.clone()).or_default() += 1;
        if i.clasificacion == Culpa::Motor { *motor.entry(s).or_default() += 1; }
    }
    let filas = |mapa: BTreeMap<String, usize>| -> Vec<Value> { mapa.into_iter().map(|(nombre,conteo)| json!({"nombre":nombre,"conteo":conteo,"porcentaje": if total == 0 {0.0} else {conteo as f64 * 100.0 / total as f64}})).collect() };
    let mut top: Vec<_> = motor.into_iter().collect();
    top.sort_by(|a,b| b.1.cmp(&a.1).then(a.0.cmp(&b.0))); top.truncate(3);
    registros.sort_by(|a,b| b.ts.cmp(&a.ts)); registros.truncate(limite);
    // El detalle de evidencia no es parte del resumen.
    let recientes: Vec<_> = registros.into_iter().map(|i| json!({"ts":i.ts,"proyecto":i.proyecto,"mision":i.mision,"fase":i.fase,"intento":i.intento,"agente":i.agente,"rol":i.rol,"evento":i.evento,"clasificacion":i.clasificacion,"subcausa":i.subcausa,"regla":i.regla,"motivo":i.motivo_crudo})).collect();
    Ok(json!({"total":total,"por_clasificacion":filas(clases),"por_subcausa":filas(subcausas),"recientes":recientes,"motor_top3":top.into_iter().map(|(s,n)| json!({"subcausa":s,"conteo":n})).collect::<Vec<_>>(),"lineas_invalidas":invalidas}))
}
