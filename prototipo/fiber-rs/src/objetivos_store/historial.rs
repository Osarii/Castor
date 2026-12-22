//! Historial resumido de los objetivos, leído de forma incremental.
//!
//! Cada evento guarda el objetivo completo, así que el archivo llega a pesar cientos de MB. Las vistas
//! solo necesitan el estado de cada fase: se retiene eso y, al crecer el archivo, se lee solo lo nuevo.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::lectura::{clave_archivo, ClaveArchivo};

/// Tramo anterior al cursor que debe seguir igual para aceptar que el archivo solo creció.
const TESTIGO: usize = 64 * 1024;

#[derive(Deserialize)]
struct Evento {
    secuencia: u64,
    objetivo_id: String,
    fecha: String,
    tipo: String,
    documento: Option<Documento>,
}

/// Los documentos sin fases (por ejemplo, los de prueba) también son válidos.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Documento {
    #[serde(default)]
    cancelado: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tareas: Option<Vec<Fase>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Fase {
    entrada: Entrada,
    #[serde(default)]
    estado: Value,
    #[serde(default)]
    motivo: Value,
    #[serde(default)]
    mision: Value,
    #[serde(default)]
    firma_error: Value,
    #[serde(default)]
    integrada_en: Value,
    #[serde(default)]
    rama_fase: Value,
    #[serde(default)]
    espera_cuota: Value,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Entrada {
    id: String,
}

#[derive(Default)]
struct Historial {
    clave: Option<ClaveArchivo>,
    cursor: usize,
    testigo: Vec<u8>,
    por_objetivo: HashMap<String, Vec<Value>>,
    ultimos: HashMap<String, Documento>,
}

type Compartido = Arc<Mutex<Historial>>;
static HISTORIALES: LazyLock<Mutex<HashMap<PathBuf, Compartido>>> = LazyLock::new(Mutex::default);

pub(super) fn leer(ruta: &Path, id: &str) -> Result<Value, String> {
    let historial = {
        let mut mapa = HISTORIALES.lock().unwrap_or_else(|e| e.into_inner());
        if mapa.len() >= 16 && !mapa.contains_key(ruta) { mapa.clear(); }
        mapa.entry(ruta.to_path_buf()).or_default().clone()
    };
    // Las consultas simultáneas esperan una única lectura.
    let mut historial = historial.lock().unwrap_or_else(|e| e.into_inner());
    if let Err(error) = historial.actualizar(ruta) {
        *historial = Historial::default();
        return Err(error);
    }
    Ok(Value::Array(historial.por_objetivo.get(id).cloned().unwrap_or_default()))
}

impl Historial {
    fn actualizar(&mut self, ruta: &Path) -> Result<(), String> {
        let Some(clave) = clave_archivo(ruta)? else {
            *self = Self::default();
            return Ok(());
        };
        if self.clave.as_ref() == Some(&clave) { return Ok(()); }
        let leido = |e: std::io::Error| format!("STORE_READ_EVENTS: {e}");
        let mut archivo = File::open(ruta).map_err(leido)?;
        let mut nuevo = Vec::new();
        if self.cursor > 0 {
            archivo.seek(SeekFrom::Start((self.cursor - self.testigo.len()) as u64)).map_err(leido)?;
            archivo.read_to_end(&mut nuevo).map_err(leido)?;
            if nuevo.starts_with(&self.testigo) {
                nuevo.drain(..self.testigo.len());
            } else {
                *self = Self::default();
            }
        }
        if self.cursor == 0 {
            nuevo.clear();
            archivo.seek(SeekFrom::Start(0)).map_err(leido)?;
            archivo.read_to_end(&mut nuevo).map_err(leido)?;
        }
        self.agregar(&nuevo).map_err(|e| format!(
            "STORE_EVENTS_CORRUPTED: el archivo de eventos está corrupto ({e}). Conservado sin cambios."))?;
        self.clave = Some(clave);
        Ok(())
    }

    /// Recorre el arreglo desde el cursor hasta su cierre.
    fn agregar(&mut self, datos: &[u8]) -> Result<(), String> {
        let base = self.cursor;
        let mut fin = 0;
        let mut i = saltar(datos, 0);
        let mut primero = base == 0;
        if primero {
            if datos.get(i) != Some(&b'[') { return Err("falta el arreglo".into()); }
            i = saltar(datos, i + 1);
        }
        loop {
            if datos.get(i) == Some(&b']') {
                if saltar(datos, i + 1) != datos.len() { return Err("contenido después del cierre".into()); }
                break;
            }
            if !primero {
                if datos.get(i) != Some(&b',') { return Err("falta un separador".into()); }
                i = saltar(datos, i + 1);
            }
            let mut lector = serde_json::Deserializer::from_slice(&datos[i..]).into_iter::<Evento>();
            let evento = lector.next().ok_or("el arreglo no está cerrado")?.map_err(|e| e.to_string())?;
            i += lector.byte_offset();
            fin = i;
            self.registrar(evento);
            primero = false;
            i = saltar(datos, i);
        }
        if fin > 0 {
            self.cursor = base + fin;
            self.testigo = datos[fin.saturating_sub(TESTIGO)..fin].to_vec();
        }
        Ok(())
    }

    fn registrar(&mut self, evento: Evento) {
        // Un documento igual al anterior no aporta cambios: solo cuenta la fecha del evento.
        let documento = evento.documento.filter(|d| self.ultimos.get(&evento.objetivo_id) != Some(d));
        self.por_objetivo.entry(evento.objetivo_id.clone()).or_default().push(json!({
            "secuencia": evento.secuencia, "objetivo": evento.objetivo_id, "fecha": evento.fecha,
            "tipo": evento.tipo, "documento": documento,
        }));
        if let Some(d) = documento { self.ultimos.insert(evento.objetivo_id, d); }
    }
}

fn saltar(datos: &[u8], desde: usize) -> usize {
    desde + datos[desde..].iter().take_while(|b| b.is_ascii_whitespace()).count()
}

#[cfg(test)]
#[path = "historial_tests.rs"]
mod tests;
