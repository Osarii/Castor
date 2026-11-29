use crate::{cuentas_codex::almacen_agente, limites_codex::{self, LimitesCodex}};
use fiber_rs::{cuentas_agente::{validar_id, Proveedor, PREDETERMINADA}, objetivo_proveedores::resolver_binario};
use serde::Serialize;
use std::{collections::HashMap, sync::Mutex, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

const INTERVALO: Duration = Duration::from_secs(300);
type Cache = HashMap<String, (Instant, Lectura)>;
static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

#[derive(Serialize)]
pub struct Cuenta { proveedor: String, id: String, nombre: String }

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lectura {
    proveedor: String,
    cuenta: String,
    recibido_en: Option<u64>,
    pub(crate) motivo: Option<String>,
    pub(crate) datos: Option<LimitesCodex>,
}

fn proveedor(id: &str) -> Result<Proveedor, String> {
    match id { "codex" => Ok(Proveedor::Codex), "claude" => Ok(Proveedor::Claude), "agy" => Ok(Proveedor::Agy), _ => Err("Proveedor no integrado".into()) }
}

// Lee únicamente los metadatos de Quimera; no comprueba sesiones ni abre credenciales.
#[tauri::command]
pub async fn cuotas_cuentas(app: tauri::AppHandle) -> Result<Vec<Cuenta>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut cuentas = Vec::new();
        for id in ["codex", "claude", "agy"] {
            let almacen = almacen_agente(&app, proveedor(id)?)?;
            cuentas.push(Cuenta { proveedor: id.into(), id: PREDETERMINADA.into(), nombre: "Predeterminada".into() });
            for cuenta in almacen.listar()? {
                cuentas.push(Cuenta { proveedor: id.into(), id: cuenta.id, nombre: cuenta.nombre });
            }
        }
        Ok(cuentas)
    }).await.map_err(|_| "No se pudieron listar las cuentas")?
}

fn lectura_sin_dato(proveedor: &str, cuenta: &str) -> Lectura {
    Lectura { proveedor: proveedor.into(), cuenta: cuenta.into(), recibido_en: None, datos: None, motivo: crate::uso_ia::motivo_sin_cuenta(proveedor).map(str::to_owned) }
}

fn con_cache(cache: &mut Cache, clave: String, ahora: Instant, consultar: impl FnOnce() -> Lectura) -> Lectura {
    if let Some((fecha, lectura)) = cache.get(&clave) {
        if ahora.duration_since(*fecha) < INTERVALO { return lectura.clone() }
    }
    cache.retain(|_, (fecha, _)| ahora.duration_since(*fecha) < INTERVALO);
    let lectura = consultar();
    cache.insert(clave, (ahora, lectura.clone()));
    lectura
}

#[tauri::command]
pub async fn cuota_cuenta(app: tauri::AppHandle, proveedor: String, cuenta: String) -> Result<Lectura, String> {
    validar_id(&cuenta)?;
    let tipo = self::proveedor(&proveedor)?;
    tauri::async_runtime::spawn_blocking(move || {
        let almacen = almacen_agente(&app, tipo)?;
        let ruta = almacen.ruta(&cuenta)?;
        let inicial = lectura_sin_dato(&proveedor, &cuenta);
        if inicial.motivo.is_some() { return Ok(inicial) }
        let clave = format!("{proveedor}:{}", ruta.display());
        let mut guard = CACHE.lock().map_err(|_| "Consulta de cuota bloqueada")?;
        let cache = guard.get_or_insert_with(HashMap::new);
        Ok(con_cache(cache, clave, Instant::now(), || {
            let resultado = (|| {
                let bin = resolver_binario("codex", None).ok_or("Codex no está instalado")?;
                let comando = limites_codex::comando_cuenta(&bin, &ruta);
                limites_codex::consultar(comando, Duration::from_secs(20))
            })();
            match resultado {
                Ok(datos) => Lectura { datos: Some(datos), recibido_en: SystemTime::now().duration_since(UNIX_EPOCH).ok().map(|d| d.as_millis() as u64), ..inicial },
                Err(motivo) => Lectura { motivo: Some(motivo), ..inicial },
            }
        }))
    }).await.map_err(|_| "No se pudo consultar la cuota")?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_separa_cuentas_y_limita_incluso_fallos() {
        let mut cache = HashMap::new();
        let ahora = Instant::now();
        con_cache(&mut cache, "uno".into(), ahora, || lectura_sin_dato("claude", "uno"));
        let dato = con_cache(&mut cache, "uno".into(), ahora + Duration::from_secs(299), || panic!("No debe consultar"));
        assert_eq!(dato.cuenta, "uno");
        let otro = con_cache(&mut cache, "dos".into(), ahora, || lectura_sin_dato("agy", "dos"));
        assert_eq!(otro.cuenta, "dos");
        let nuevo = con_cache(&mut cache, "uno".into(), ahora + INTERVALO, || lectura_sin_dato("codex", "uno"));
        assert!(nuevo.motivo.is_none());
        assert!(proveedor("otro").is_err());
        assert!(validar_id("../otra").is_err());
    }
}
