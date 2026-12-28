//! Control optativo de las invocaciones de misiones; sin tareas residentes.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::{Path, PathBuf}};
mod almacen;
mod motor;
mod senales;
mod gasto;
pub use gasto::Presupuesto;
pub(crate) use motor::ejecutar;
pub(crate) use motor::comprobar_mision;
#[cfg(test)] mod tests;
#[cfg(test)] mod flujo_tests;
#[cfg(test)] mod gasto_tests;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub recordar: bool,
    pub diario: Option<u32>,
    pub escalera: BTreeMap<String, Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gasto: Option<Presupuesto>,
}
impl Config {
    fn activa(&self) -> bool { self.recordar || self.diario.is_some() || !self.escalera.is_empty() || self.gasto.is_some() }
    fn validar(&self) -> Result<(), String> {
        if let Some(gasto) = &self.gasto { gasto.validar()?; }
        if self.diario.is_some_and(|n| n == 0 || n > 1_000_000) { return Err("El tope debe estar entre 1 y 1000000".into()); }
        for (p, modelos) in &self.escalera {
            proveedor(p)?;
            if modelos.len() < 2 || modelos.len() > 8 { return Err("Cada escalera necesita entre 2 y 8 modelos".into()); }
            for (i, m) in modelos.iter().enumerate() {
                if m.is_empty() || m.len() > 128 || m.starts_with('-') || !m.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._/:".contains(&b))
                    || modelos[..i].contains(m) || crate::secretos::contiene(m) {
                    return Err("Modelo inválido o repetido".into());
                }
            }
        }
        Ok(())
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bloqueo { pub hasta: Option<u64>, pub desde_ms: u64 }
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cuenta {
    pub proveedor: String,
    pub bloqueo: Option<Bloqueo>,
    pub pasos: BTreeMap<String, usize>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Estado {
    pub version: u8,
    pub config: Config,
    pub dia: u64,
    pub invocaciones: u32,
    #[serde(default)] pub reservado_centavos: u32,
    pub cuentas: BTreeMap<String, Cuenta>,
}
impl Default for Estado {
    fn default() -> Self { Self { version: 1, config: Config::default(), dia: 0, invocaciones: 0, reservado_centavos: 0, cuentas: BTreeMap::new() } }
}
impl Estado {
    fn validar(&self) -> Result<(), String> {
        self.config.validar()?;
        if self.version != 1 || self.cuentas.len() > 128 { return Err("Versión o cantidad de cuentas incompatible".into()); }
        for (k, c) in &self.cuentas {
            proveedor(&c.proveedor)?;
            if k.len() != 64 || !k.bytes().all(|b| b.is_ascii_hexdigit()) || c.pasos.len() > 4
                || c.pasos.iter().any(|(r, p)| !["supervisor", "implementer", "auditor", "redactor"].contains(&r.as_str()) || *p > 7) {
                return Err("Cuenta de cupos inválida".into());
            }
        }
        Ok(())
    }
    fn renovar(&mut self, ahora: u64) {
        // No devolver presupuesto si el reloj retrocede.
        if ahora / 86400 > self.dia { self.dia = ahora / 86400; self.invocaciones = 0; self.reservado_centavos = 0; }
    }
}
fn proveedor(p: &str) -> Result<(), String> {
    if ["codex", "claude", "agy", "gemini", "personalizado", "deepseek", "openrouter"].contains(&p) { Ok(()) } else { Err("Proveedor inválido".into()) }
}
pub fn clave(proveedor: &str, perfil: &Path) -> String {
    // Solo identidad de ruta, nunca se leen credenciales.
    let perfil = std::fs::canonicalize(perfil).unwrap_or_else(|_| perfil.to_path_buf());
    format!("{:x}", Sha256::digest(format!("{proveedor}\0{}", perfil.to_string_lossy()).as_bytes()))
}
pub fn comando(data: &Path, accion: &str, v: Value) -> Result<Value, String> {
    let mut d = match accion {
        "cupos_estado" => almacen::leer(data)?,
        "cupos_guardar" => {
            let config: Config = serde_json::from_value(v["config"].clone()).map_err(|_| "Configuración de cupos inválida")?;
            config.validar()?;
            almacen::cambiar(data, |d| {
                if d.config.escalera != config.escalera { for c in d.cuentas.values_mut() { c.pasos.clear(); } }
                d.config = config; Ok(())
            })?
        }
        "cupos_confirmar" => {
            if v["confirmado"] != true { return Err("Confirma que comprobaste la disponibilidad de la cuenta".into()); }
            let k = v["clave"].as_str().ok_or("Falta la cuenta")?;
            almacen::cambiar(data, |d| {
                let c = d.cuentas.get_mut(k).ok_or("Cuenta sin bloqueo registrado")?;
                c.bloqueo = None; Ok(())
            })?
        }
        _ => return Err("Acción de cupos desconocida".into()),
    };
    d.renovar(super::lecciones::ahora());
    Ok(json!(d))
}

/// Solo el adaptador nativo entrega lecturas del módulo Cuotas, nunca valores del IPC.
pub fn confirmar_lectura(data: &Path, p: &str, perfil: &Path, lectura: &Value) -> Result<(), String> {
    proveedor(p)?;
    if !almacen::leer(data)?.config.recordar { return Ok(()); }
    let Some(bloqueo) = senales::lectura(lectura) else { return Ok(()); };
    let k = clave(p, perfil);
    almacen::cambiar(data, |d| {
        if !d.config.recordar { return Ok(()); }
        let c = d.cuentas.entry(k).or_insert_with(|| Cuenta { proveedor: p.into(), ..Default::default() });
        if c.bloqueo.as_ref().is_some_and(|b| lectura["recibidoEn"].as_u64().is_none_or(|t| t < b.desde_ms)) {
            return Err("La lectura de Cuotas es anterior al bloqueo; vuelve a consultar al vencer su caché de cinco minutos".into());
        }
        c.bloqueo = bloqueo;
        Ok(())
    })?;
    Ok(())
}
fn ahora_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

/// Los objetivos conservan la tarea para Continuar, sin agotar reintentos ni sustituir proveedor.
pub(crate) fn es_espera(ev: &crate::evidence::EvidenciaCorrida) -> bool {
    ev.error.iter().chain(ev.reason.iter()).any(|e| e.starts_with("CEREBRO_CUPOS_ESPERA:"))
}
/// Si la evidencia es una espera por cuota de una cuenta (no tope diario, presupuesto ni almacén),
/// devuelve el proveedor y el reinicio Unix opcional.
pub(crate) fn espera_de_cuenta(ev: &crate::evidence::EvidenciaCorrida) -> Option<(String, Option<u64>)> {
    ev.error.iter().chain(ev.reason.iter()).find_map(|texto| {
        let resto = texto.strip_prefix("CEREBRO_CUPOS_ESPERA:")?.trim();
        let (cabeza, cola) = resto.split_once(" sin cuota;")?;
        let agente = cabeza.trim();
        if !matches!(agente, "codex" | "claude" | "agy") {
            return None;
        }
        let hasta = cola.split(';').map(str::trim)
            .find_map(|p| p.strip_prefix("reinicio en Unix ")?.trim().parse::<u64>().ok());
        Some((agente.to_string(), hasta))
    })
}
pub(crate) fn conciliar(o: &mut crate::objetivos::Objetivo, i: usize, ev: &crate::evidence::EvidenciaCorrida) -> bool {
    if !es_espera(ev) { return false; }
    let t = &mut o.tareas[i];
    if o.cancelado || t.estado != crate::objetivos::EstadoTarea::EnCurso || t.mision.as_deref() != Some(ev.run_id.as_str()) { return false; }
    o.liquidar_intento(i, ev, None);
    let t = &mut o.tareas[i];
    t.intento_aprobado = false;
    t.intentos = t.intentos.saturating_sub(1);
    t.intentos_agente = t.intentos_agente.saturating_sub(1);

    o.pausado = true;
    t.estado = crate::objetivos::EstadoTarea::EsperandoAprobacion;
    t.motivo = ev.error.clone().or_else(|| ev.reason.clone()).unwrap_or_default();
    true
}
