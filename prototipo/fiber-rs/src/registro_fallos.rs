//! Incidentes locales: observar nunca modifica ni detiene una fase.
use serde::{Deserialize, Serialize};
use std::{io::Write, path::Path};
mod clasificacion;
mod transiciones;
mod consulta;
pub use clasificacion::{clasificar, Entrada, Culpa, Subcausa, Decision};
pub use consulta::resumen;
pub(crate) use transiciones::{registrar_cambios, registrar_reparacion};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Identidad { pub id: String, pub nombre: String }
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Fase { pub id: String, pub titulo: String }
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Agente { pub proveedor: Option<String>, pub modelo: Option<String> }
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Evento { Fallo, Reparacion, Detenida, Bloqueo, Descarte }
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Evidencia {
    pub comando: Option<String>, pub codigo_salida: Option<i32>,
    pub archivo: Option<String>, pub criterio: Option<String>, pub ultimas_lineas: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Incidente {
    pub ts: u64, pub version: u8, pub quimera_version: String, pub quimera_commit: Option<String>,
    pub proyecto: Identidad, pub mision: Option<String>, pub fase: Fase, pub intento: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub ronda: Option<u32>,
    pub agente: Agente, pub rol: String, pub evento: Evento, pub motivo_crudo: String,
    pub clasificacion: Culpa, pub subcausa: Subcausa, pub regla: String, pub evidencia: Evidencia,
}

pub(crate) fn recortar(s: &str, n: usize) -> String { s.chars().take(n).collect() }
struct GuardiaArchivo(std::fs::File);
impl Drop for GuardiaArchivo {
    fn drop(&mut self) {
        // Cerrar no libera el candado si otro hilo hizo fork y el hijo heredó el descriptor.
        let _ = self.0.unlock();
    }
}
pub fn agregar(data: &Path, incidente: &Incidente) -> Result<(), String> {
    static ESCRITURA: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = ESCRITURA.lock().map_err(|e| e.to_string())?;
    // Sanear todo antes de recortar: también los títulos y la evidencia pueden contener secretos.
    let mut valor = serde_json::to_value(incidente).map_err(|e| e.to_string())?;
    crate::secretos::redactar_json(&mut valor);
    let mut seguro: Incidente = serde_json::from_value(valor).map_err(|e| e.to_string())?;
    seguro.motivo_crudo = recortar(&seguro.motivo_crudo, 2000);
    seguro.evidencia.ultimas_lineas = seguro.evidencia.ultimas_lineas.iter().rev().take(20)
        .map(|s| recortar(s, 300)).collect::<Vec<_>>().into_iter().rev().collect();
    for campo in [&mut seguro.evidencia.comando, &mut seguro.evidencia.archivo, &mut seguro.evidencia.criterio] {
        if let Some(s) = campo { *s = recortar(s, 500); }
    }
    let fecha = crate::objetivos::formatear_rfc3339(seguro.ts);
    let mes = crate::actividad_corrida::nombre_seguro(&fecha[..7])?;
    let dir = data.join("registro-fallos");
    crate::datos_locales::crear_directorio(&dir).map_err(|e| e.to_string())?;
    let archivo = crate::datos_locales::opciones_archivo().read(true).create(true).append(true) // Windows no bloquea un archivo abierto solo para agregar.
        .open(dir.join(format!("{mes}.jsonl"))).map_err(|e| e.to_string())?;
    archivo.try_lock().map_err(|e| e.to_string())?;
    let mut archivo = GuardiaArchivo(archivo);
    let mut linea = serde_json::to_vec(&seguro).map_err(|e| e.to_string())?;
    linea.push(b'\n');
    archivo.0.write_all(&linea).map_err(|e| e.to_string())
}
pub(crate) fn observar(data: &Path, incidente: &Incidente) {
    if let Err(error) = agregar(data, incidente) { let _ = writeln!(std::io::stderr(), "Aviso: no se pudo registrar el incidente: {}", crate::secretos::redactar(&error)); }
}

#[cfg(test)] mod tests;

/// Incidentes ya persistidos de una misión, en orden de registro.
pub(crate) fn de_mision(data: &Path, proyecto: &str, fase: &str, run: Option<&str>) -> Vec<Incidente> {
    use std::io::{BufRead, BufReader};
    let Ok(archivos) = std::fs::read_dir(data.join("registro-fallos")) else { return vec![] };
    let mut rutas: Vec<_> = archivos.flatten().filter(|a| a.file_type().is_ok_and(|t| t.is_file()))
        .map(|a| a.path()).filter(|p| p.extension().is_some_and(|e| e == "jsonl")).collect();
    rutas.sort();
    rutas.into_iter().filter_map(|p| std::fs::File::open(p).ok())
        .flat_map(|f| BufReader::new(f).lines().map_while(Result::ok))
        .filter_map(|l| serde_json::from_str::<Incidente>(&l).ok())
        .filter(|i| i.proyecto.id == proyecto && i.fase.id == fase && i.mision.as_deref() == run).collect()
}
