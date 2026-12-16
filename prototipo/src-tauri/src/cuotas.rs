mod codex;
mod claude;
pub(crate) mod gravity;
mod historial_codex;
pub mod resumen;
pub(crate) use codex::LimitesCodex;
use crate::cuentas_codex::almacen_agente;
use fiber_rs::{cuentas_agente::{validar_id, Proveedor, PREDETERMINADA}, objetivo_proveedores::resolver_binario};
use serde::Serialize;
use std::{collections::HashMap, sync::{Arc, Mutex}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

const INTERVALO: Duration = Duration::from_secs(300);
/// Una lectura fallida (sin sesión, CLI lento) se reintenta pronto: al iniciar sesión
/// la cuota debe aparecer sin esperar cinco minutos.
const INTERVALO_FALLO: Duration = Duration::from_secs(30);

fn vigencia(lectura: &Lectura) -> Duration {
    if lectura.datos.is_none() && lectura.uso_local.is_none() && lectura.motivo.is_some() { INTERVALO_FALLO } else { INTERVALO }
}
type Entrada = Arc<Mutex<Option<(Instant, Lectura)>>>;
type Cache = HashMap<String, Entrada>;
static CACHE: std::sync::LazyLock<Mutex<Cache>> = std::sync::LazyLock::new(|| Mutex::new(HashMap::new()));

#[derive(Clone, Serialize)]
pub struct Cuenta { proveedor: String, id: String, nombre: String }

impl Cuenta {
    pub(crate) fn proveedor(&self) -> &str { &self.proveedor }
    pub(crate) fn id(&self) -> &str { &self.id }
    pub(crate) fn nombre(&self) -> &str { &self.nombre }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lectura {
    proveedor: String,
    cuenta: String,
    recibido_en: Option<u64>,
    pub(crate) motivo: Option<String>,
    pub(crate) datos: Option<LimitesCodex>,
    uso_local: Option<claude::UsoLocal>,
}

impl Lectura {
    pub(crate) fn tiene_uso_local(&self) -> bool { self.uso_local.is_some() }
}

// Lee únicamente los metadatos de Quimera; no comprueba sesiones ni abre credenciales.
#[tauri::command]
pub async fn cuotas_cuentas(app: tauri::AppHandle) -> Result<Vec<Cuenta>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut cuentas = Vec::new();
        for id in ["codex", "claude", "agy"] {
            let almacen = almacen_agente(&app, id.parse::<Proveedor>()?)?;
            cuentas.push(Cuenta { proveedor: id.into(), id: PREDETERMINADA.into(), nombre: "Predeterminada".into() });
            for cuenta in almacen.listar()? {
                cuentas.push(Cuenta { proveedor: id.into(), id: cuenta.id, nombre: cuenta.nombre });
            }
        }
        Ok(cuentas)
    }).await.map_err(|_| "No se pudieron listar las cuentas")?
}

fn lectura_sin_dato(proveedor: &str, cuenta: &str) -> Lectura {
    Lectura { proveedor: proveedor.into(), cuenta: cuenta.into(), recibido_en: None, datos: None, uso_local: None, motivo: None }
}

fn con_cache(cache: &Mutex<Cache>, clave: String, ahora: Instant, consultar: impl FnOnce() -> Lectura) -> Result<Lectura, String> {
    let entrada = {
        let mut cache = cache.lock().map_err(|_| "Consulta de cuota bloqueada")?;
        cache.retain(|_, entrada| Arc::strong_count(entrada) > 1 || entrada.try_lock().map_or(true, |dato|
            dato.as_ref().is_some_and(|(fecha, lectura)| ahora.saturating_duration_since(*fecha) < vigencia(lectura))));
        cache.entry(clave).or_default().clone()
    };
    // Cada perfil serializa sus consultas; ningún proceso retiene el bloqueo global.
    let mut dato = entrada.lock().map_err(|_| "Consulta de cuota bloqueada")?;
    if let Some((fecha, lectura)) = dato.as_ref() {
        if ahora.saturating_duration_since(*fecha) < vigencia(lectura) { return Ok(lectura.clone()) }
    }
    let lectura = consultar();
    *dato = Some((ahora, lectura.clone()));
    Ok(lectura)
}

#[tauri::command]
pub async fn cuota_cuenta(app: tauri::AppHandle, proveedor: String, cuenta: String) -> Result<Lectura, String> {
    validar_id(&cuenta)?;
    let tipo = proveedor.parse::<Proveedor>()?;
    if crate::prueba_ui::activa() {
        let mut lectura = lectura_sin_dato(&proveedor, &cuenta);
        lectura.motivo = Some("Consulta de cuota desactivada en el modo de prueba de interfaz".into());
        return Ok(lectura);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let almacen = almacen_agente(&app, tipo)?;
        let ruta = almacen.ruta(&cuenta)?;
        let inicial = lectura_sin_dato(&proveedor, &cuenta);
        let clave = format!("{proveedor}:{}", ruta.display());
        con_cache(&CACHE, clave, Instant::now(), || {
            let recibido_en = || SystemTime::now().duration_since(UNIX_EPOCH).ok().map(|d| d.as_millis() as u64);
            if tipo == Proveedor::Claude {
                let ahora = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
                return match claude::consultar(&ruta, ahora) {
                    Ok(uso) => Lectura { uso_local: Some(uso), recibido_en: recibido_en(), ..inicial },
                    Err(motivo) => Lectura { motivo: Some(motivo), ..inicial },
                };
            }
            if tipo == Proveedor::Agy {
                let resultado = resolver_binario("agy", None).ok_or_else(|| "Gravity no está instalado".to_string())
                    .and_then(|bin| gravity::consultar(&bin, &ruta, Duration::from_secs(20)));
                return match resultado {
                    Ok(datos) => Lectura { datos: Some(datos), recibido_en: recibido_en(), ..inicial },
                    Err(motivo) => Lectura { motivo: Some(motivo), ..inicial },
                };
            }
            let resultado = (|| {
                let bin = resolver_binario("codex", None).ok_or("Codex no está instalado")?;
                let comando = codex::comando_cuenta(&bin, &ruta);
                codex::consultar(comando, Duration::from_secs(20))
            })();
            // El historial local alimenta el costo aproximado por API aunque falle el límite.
            let ahora = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
            let uso_local = historial_codex::consultar(&ruta, ahora).ok();
            match resultado {
                Ok(datos) => Lectura { datos: Some(datos), recibido_en: recibido_en(), uso_local, ..inicial },
                Err(motivo) => Lectura { motivo: Some(motivo), recibido_en: uso_local.as_ref().and_then(|_| recibido_en()), uso_local, ..inicial },
            }
        })
    }).await.map_err(|_| "No se pudo consultar la cuota")?
}

/// Resumen de cuotas por cuenta para Hoy (reutiliza el caché y las lecturas de `cuota_cuenta`).
#[tauri::command]
pub async fn cuotas_resumen_hoy(
    app: tauri::AppHandle,
) -> Result<Vec<resumen::ResumenCuotaCuenta>, String> {
    let cuentas = cuotas_cuentas(app.clone()).await?;
    let ahora = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let mut tareas = Vec::with_capacity(cuentas.len());
    for cuenta in cuentas {
        let app_clon = app.clone();
        tareas.push(tauri::async_runtime::spawn(async move {
            let lectura = cuota_cuenta(app_clon, cuenta.proveedor.clone(), cuenta.id.clone())
                .await
                .ok();
            resumen::resumir_lectura(&cuenta, lectura.as_ref(), ahora)
        }));
    }
    let mut salida = Vec::with_capacity(tareas.len());
    for tarea in tareas {
        if let Ok(item) = tarea.await {
            salida.push(item);
        }
    }
    Ok(salida)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn una_cuenta_lenta_no_bloquea_otra_en_cache() {
        let cache = Arc::new(Mutex::new(HashMap::new()));
        con_cache(&cache, "B".into(), Instant::now(), || lectura_sin_dato("codex", "B")).unwrap();
        let (inicio, espera) = std::sync::mpsc::channel();
        let (fin, seguir) = std::sync::mpsc::channel();
        let copia = cache.clone();
        let hilo = std::thread::spawn(move || con_cache(&copia, "A".into(), Instant::now(), || {
            inicio.send(()).unwrap();
            seguir.recv_timeout(Duration::from_secs(2)).unwrap();
            lectura_sin_dato("codex", "A")
        }));
        espera.recv_timeout(Duration::from_secs(1)).unwrap();
        let (respuesta, receptor) = std::sync::mpsc::channel();
        let copia = cache.clone();
        let otra = std::thread::spawn(move || respuesta.send(con_cache(&copia, "B".into(), Instant::now(), || panic!("Debe usar caché"))).unwrap());
        let resultado = receptor.recv_timeout(Duration::from_millis(300));
        fin.send(()).unwrap();
        hilo.join().unwrap().unwrap(); otra.join().unwrap();
        assert_eq!(resultado.unwrap().unwrap().cuenta, "B");
    }
    #[test]
    fn cache_separa_cuentas_y_limita_incluso_fallos() {
        let cache = Mutex::new(HashMap::new());
        let ahora = Instant::now();
        con_cache(&cache, "uno".into(), ahora, || lectura_sin_dato("claude", "uno")).unwrap();
        let dato = con_cache(&cache, "uno".into(), ahora + Duration::from_secs(299), || panic!("No debe consultar"));
        let dato = dato.unwrap();
        assert_eq!(dato.cuenta, "uno");
        let otro = con_cache(&cache, "dos".into(), ahora, || lectura_sin_dato("agy", "dos"));
        let otro = otro.unwrap();
        assert_eq!(otro.cuenta, "dos");
        let nuevo = con_cache(&cache, "uno".into(), ahora + INTERVALO + Duration::from_secs(1), || lectura_sin_dato("codex", "uno"));
        assert!(nuevo.unwrap().motivo.is_none());
        assert!("otro".parse::<Proveedor>().is_err());
        // Un fallo caduca a los 30 s; una lectura con datos dura cinco minutos.
        let mut fallo = lectura_sin_dato("codex", "tres");
        fallo.motivo = Some("Sin sesión".into());
        con_cache(&cache, "tres".into(), ahora, || fallo.clone()).unwrap();
        let tras_fallo = con_cache(&cache, "tres".into(), ahora + INTERVALO_FALLO + Duration::from_secs(1), || lectura_sin_dato("codex", "tres"));
        assert!(tras_fallo.unwrap().motivo.is_none());
        assert!(validar_id("../otra").is_err());
    }
}
