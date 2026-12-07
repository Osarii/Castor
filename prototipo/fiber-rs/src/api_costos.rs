//! Precios en USD por millón y consumo acumulado por proyecto. Las claves viven en otro almacén.
use crate::{objetivos_store::JsonObjetivosStore, provider_usage::UsoProveedor};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::{Path, PathBuf}, sync::{LazyLock, Mutex}};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CostoApi {
    pub usd: Option<f64>,
    pub fecha_tarifa: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Tarifa {
    pub fecha: String,
    pub entrada: f64,
    pub salida: f64,
    pub cache_lectura: Option<f64>,
    pub cache_escritura: Option<f64>,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Configuracion {
    #[serde(default)]
    pub tarifas: BTreeMap<String, Tarifa>,
    #[serde(default)]
    pub topes: BTreeMap<String, f64>,
}

fn dinero(n: f64) -> bool { n.is_finite() && (0.0..=1_000_000.0).contains(&n) }

pub fn leer(data: &Path) -> Result<Configuracion, String> { cargar(&data.join("precios-api.json")) }

pub fn guardar(data: &Path, cfg: &Configuracion) -> Result<(), String> {
    for (modelo, tarifa) in &cfg.tarifas {
        let fecha = tarifa.fecha.as_bytes();
        let fecha_valida = fecha.len() == 10 && fecha.iter().enumerate().all(|(i, b)|
            if i == 4 || i == 7 { *b == b'-' } else { b.is_ascii_digit() })
            && (1..=12).contains(&tarifa.fecha[5..7].parse::<u8>().unwrap_or(0))
            && (1..=31).contains(&tarifa.fecha[8..10].parse::<u8>().unwrap_or(0));
        if modelo.is_empty() || modelo.len() > 128 || !fecha_valida ||
            ![Some(tarifa.entrada), Some(tarifa.salida), tarifa.cache_lectura, tarifa.cache_escritura]
                .into_iter().flatten().all(dinero)
        {
            return Err("Ingresa el modelo, fecha y precios válidos.".into());
        }
    }
    if cfg.topes.iter().any(|(p, n)| p.trim().is_empty() || !dinero(*n) || *n == 0.0) {
        return Err("El tope por proyecto debe ser mayor que cero.".into());
    }
    escribir(&data.join("precios-api.json"), cfg)
}

fn cargar<T: Default + serde::de::DeserializeOwned>(ruta: &Path) -> Result<T, String> {
    match std::fs::read(ruta) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| "No se pudo leer la configuración de costos de API".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e.to_string()),
    }
}

fn escribir(ruta: &Path, valor: &impl Serialize) -> Result<(), String> {
    let padre = ruta.parent().ok_or("Carpeta de costos inválida")?;
    crate::datos_locales::crear_directorio(padre).map_err(|e| e.to_string())?;
    JsonObjetivosStore::escribir_atomico(ruta, &serde_json::to_vec(valor).map_err(|e| e.to_string())?)
}

#[derive(Default, Serialize, Deserialize)]
struct Saldo { gastado: f64, pendiente: bool }

static COBROS: LazyLock<[Mutex<()>; 32]> = LazyLock::new(|| std::array::from_fn(|_| Mutex::new(())));
pub const TOPE: &str = "API_COST_LIMIT: se alcanzó el tope de costo de API del proyecto.";

pub struct Cuenta<'a> {
    _exclusivo: std::sync::MutexGuard<'a, ()>,
    ruta: PathBuf,
    cfg: Configuracion,
    saldo: Saldo,
    tope: Option<f64>,
}

impl Cuenta<'_> {
    pub fn abrir(data: &Path, id: &str) -> Result<Self, String> {
        let huella = crate::contracts::sha256_hex(id);
        let indice = usize::from(u8::from_str_radix(&huella[..2], 16).unwrap_or(0)) % COBROS.len();
        let exclusivo = COBROS[indice].lock().map_err(|_| "Presupuesto de API ocupado")?;
        let ruta = data.join("consumo-api").join(format!("{huella}.json"));
        let cfg = leer(data)?;
        let mut saldo: Saldo = cargar(&ruta)?;
        let tope = cfg.topes.get(id).copied();
        if let Some(tope) = tope {
            if saldo.gastado >= tope { return Err(TOPE.into()); }
            if saldo.pendiente { return Err("API_COST_UNKNOWN: falta el costo de una llamada anterior. Revisa el consumo y el tope del proyecto.".into()); }
        }
        let saldo_previo = saldo.pendiente;
        saldo.pendiente = true;
        escribir(&ruta, &saldo)?;
        saldo.pendiente = saldo_previo;
        Ok(Self { _exclusivo: exclusivo, ruta, cfg, saldo, tope })
    }

    pub fn registrar(mut self, costo: &CostoApi) -> Result<Option<&'static str>, String> {
        if let Some(usd) = costo.usd { self.saldo.gastado += usd; }
        else { self.saldo.pendiente = true; }
        escribir(&self.ruta, &self.saldo)?;
        Ok(self.tope.and_then(|tope| {
            if self.saldo.gastado >= tope { Some(TOPE) }
            else if self.saldo.pendiente { Some("API_COST_UNKNOWN: la corrida se detuvo porque falta el costo de una llamada.") }
            else { None }
        }))
    }

    pub fn calcular(&self, modelo: Option<&str>, uso: Option<&UsoProveedor>) -> CostoApi { self.cfg.calcular(modelo, uso) }
}

impl Configuracion {
    pub(crate) fn calcular(&self, modelo: Option<&str>, uso: Option<&UsoProveedor>) -> CostoApi {
        let tarifa = modelo.and_then(|m| self.tarifas.get(m))
            .filter(|t| t.fecha.as_str() <= &crate::objetivos::tiempo_actual_rfc3339()[..10]);
        let usd = tarifa.zip(uso).and_then(|(t, u)| {
            let entrada = u.entrada? as f64 * t.entrada;
            let salida = u.salida? as f64 * t.salida;
            let cache = |n: Option<u64>, p: Option<f64>| match n {
                Some(n) if n > 0 => p.map(|p| n as f64 * p),
                _ => Some(0.0),
            };
            Some((entrada + salida + cache(u.cache_lectura, t.cache_lectura)? + cache(u.cache_escritura, t.cache_escritura)?) / 1_000_000.0)
        });
        CostoApi { usd, fecha_tarifa: tarifa.map(|t| t.fecha.clone()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tope_se_detiene_y_se_conserva_al_reabrir() {
        let data = std::env::temp_dir().join(format!("precios-api-{}", uuid::Uuid::new_v4()));
        guardar(&data, &Configuracion {
            topes: BTreeMap::from([("p".into(), 1.0)]),
            tarifas: BTreeMap::from([("modelo".into(), Tarifa {
                fecha: "2026-01-01".into(), entrada: 2.0, salida: 3.0,
                cache_lectura: Some(1.0), cache_escritura: None,
            })]),
        }).unwrap();
        let cuenta = Cuenta::abrir(&data, "p").unwrap();
        let costo = cuenta.calcular(Some("modelo"), Some(&UsoProveedor {
            entrada: Some(500_000), salida: Some(0), ..Default::default()
        }));
        assert_eq!(costo.usd, Some(1.0));
        assert_eq!(cuenta.registrar(&costo).unwrap(), Some(TOPE));
        assert!(matches!(Cuenta::abrir(&data, "p"), Err(e) if e == TOPE));
        assert!(Cuenta::abrir(&data, "otro").is_ok());
        std::fs::remove_dir_all(data).unwrap();
    }
}
