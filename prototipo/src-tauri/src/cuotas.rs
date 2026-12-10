mod codex;
mod claude;
pub(crate) use codex::LimitesCodex;
use crate::cuentas_codex::almacen_agente;
use fiber_rs::{cuentas_agente::{validar_id, Proveedor, PREDETERMINADA}, objetivo_proveedores::resolver_binario};
use serde::Serialize;
use std::{collections::HashMap, sync::{Arc, Mutex}, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

const INTERVALO: Duration = Duration::from_secs(300);
type Entrada = Arc<Mutex<Option<(Instant, Lectura)>>>;
type Cache = HashMap<String, Entrada>;
static CACHE: std::sync::LazyLock<Mutex<Cache>> = std::sync::LazyLock::new(|| Mutex::new(HashMap::new()));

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
    uso_local: Option<claude::UsoLocal>,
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

fn motivo_sin_cuenta(proveedor: &str) -> Option<&'static str> {
    match proveedor {
        "agy" => Some("agy usage muestra la cuota de la sesión de Gravity, pero no permite verificar que corresponde a este perfil local. Quimera aún no dispone de un historial local de tokens atribuible a este perfil."),
        _ => None,
    }
}

fn lectura_sin_dato(proveedor: &str, cuenta: &str) -> Lectura {
    Lectura { proveedor: proveedor.into(), cuenta: cuenta.into(), recibido_en: None, datos: None, uso_local: None, motivo: motivo_sin_cuenta(proveedor).map(str::to_owned) }
}

fn con_cache(cache: &Mutex<Cache>, clave: String, ahora: Instant, consultar: impl FnOnce() -> Lectura) -> Result<Lectura, String> {
    let entrada = {
        let mut cache = cache.lock().map_err(|_| "Consulta de cuota bloqueada")?;
        cache.retain(|_, entrada| Arc::strong_count(entrada) > 1 || entrada.try_lock().map_or(true, |dato|
            dato.as_ref().is_some_and(|(fecha, _)| ahora.saturating_duration_since(*fecha) < INTERVALO)));
        cache.entry(clave).or_default().clone()
    };
    // Cada perfil serializa sus consultas; ningún proceso retiene el bloqueo global.
    let mut dato = entrada.lock().map_err(|_| "Consulta de cuota bloqueada")?;
    if let Some((fecha, lectura)) = dato.as_ref() {
        if ahora.saturating_duration_since(*fecha) < INTERVALO { return Ok(lectura.clone()) }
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
        if inicial.motivo.is_some() { return Ok(inicial) }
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
            let resultado = (|| {
                let bin = resolver_binario("codex", None).ok_or("Codex no está instalado")?;
                let comando = codex::comando_cuenta(&bin, &ruta);
                codex::consultar(comando, Duration::from_secs(20))
            })();
            match resultado {
                Ok(datos) => Lectura { datos: Some(datos), recibido_en: recibido_en(), ..inicial },
                Err(motivo) => Lectura { motivo: Some(motivo), ..inicial },
            }
        })
    }).await.map_err(|_| "No se pudo consultar la cuota")?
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
        assert!(validar_id("../otra").is_err());
    }
}
