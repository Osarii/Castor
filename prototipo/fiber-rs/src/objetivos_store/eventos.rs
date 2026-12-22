//! Historial de eventos: un arreglo JSON que solo crece.
//!
//! Guardar un evento no relee ni reescribe los anteriores. Se clona el archivo (en APFS, Btrfs o XFS el
//! clon comparte los bloques y no copia datos), se agrega el evento antes del cierre y el llamador
//! publica el clon con `rename`. La validación completa solo se repite si el archivo ya no es el comprobado.

use super::lectura::{clave_archivo, ClaveArchivo};
use super::RegistroEvento;
use serde::de::{Deserializer, SeqAccess, Visitor};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::fmt;

/// Versión del archivo ya comprobada completa, con la secuencia de su último evento.
#[derive(Clone)]
struct Comprobado {
    clave: ClaveArchivo,
    ultima: Option<u64>,
}

/// Por ruta: la versión publicada y la preparada. `rename` conserva la clave del temporal, así que la
/// preparada pasa a valer sola al publicarse y la anterior sigue valiendo si la publicación falla.
static COMPROBADOS: LazyLock<Mutex<HashMap<PathBuf, Vec<Comprobado>>>> = LazyLock::new(Mutex::default);

fn recordar(ruta: &Path, versiones: Vec<Comprobado>) {
    let mut mapa = COMPROBADOS.lock().unwrap_or_else(|e| e.into_inner());
    if mapa.len() >= 64 && !mapa.contains_key(ruta) { mapa.clear(); }
    mapa.insert(ruta.to_path_buf(), versiones);
}

#[cfg(test)]
pub(super) fn olvidar(ruta: &Path) {
    COMPROBADOS.lock().unwrap_or_else(|e| e.into_inner()).remove(ruta);
}

/// Comprueba el archivo completo, salvo que siga siendo el que este proceso ya comprobó o escribió.
pub(super) fn validar(ruta: &Path) -> Result<(), String> {
    comprobar(ruta).map(|_| ())
}

fn comprobar(ruta: &Path) -> Result<Option<Comprobado>, String> {
    let Some(clave) = clave_archivo(ruta)? else { return Ok(None) };
    let conocido = COMPROBADOS.lock().unwrap_or_else(|e| e.into_inner()).get(ruta)
        .and_then(|versiones| versiones.iter().find(|v| v.clave == clave).cloned());
    if conocido.is_some() { return Ok(conocido); }
    let mut ultima = None;
    recorrer(ruta, |evento| ultima = Some(evento.secuencia))?;
    let comprobado = Comprobado { clave, ultima };
    recordar(ruta, vec![comprobado.clone()]);
    Ok(Some(comprobado))
}

/// Deja en `tmp` el historial de `ruta` con un evento más, sincronizado y listo para publicar.
/// Requiere el candado del almacén. Si falla, no toca `ruta` ni deja el temporal.
pub(super) fn preparar(ruta: &Path, tmp: &Path, crear_evento: impl FnOnce(u64) -> RegistroEvento) -> Result<(), String> {
    let previo = comprobar(ruta)?;
    let secuencia = previo.as_ref().and_then(|p| p.ultima).map_or(1, |n| n + 1);
    // `[\n  {…}\n]`: sin el corchete inicial es justo lo que va después del último evento.
    let arreglo = serde_json::to_vec_pretty(&[crear_evento(secuencia)]).map_err(|e| format!("STORE_SERIALIZE_EVENTS: {e}"))?;
    let resultado = escribir(ruta, tmp, previo.as_ref(), &arreglo).and_then(|()| {
        clave_archivo(tmp)?.ok_or_else(|| "STORE_WRITE: el temporal de eventos desapareció".to_string())
    });
    match resultado {
        Ok(clave) => {
            recordar(ruta, previo.into_iter().chain([Comprobado { clave, ultima: Some(secuencia) }]).collect());
            Ok(())
        }
        Err(error) => {
            let _ = fs::remove_file(tmp);
            Err(error)
        }
    }
}

fn escribir(ruta: &Path, tmp: &Path, previo: Option<&Comprobado>, arreglo: &[u8]) -> Result<(), String> {
    let error_tmp = |e| format!("STORE_TMP_CREATE: no se pudo crear archivo temporal: {e}");
    let error_escritura = |e| format!("STORE_WRITE: {e}");
    let mut archivo = if let Some(previo) = previo {
        fs::copy(ruta, tmp).map_err(error_tmp)?;
        // La copia hereda los permisos del original; el almacén siempre es privado.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(tmp, fs::Permissions::from_mode(0o600)).map_err(error_tmp)?;
        }
        if clave_archivo(ruta)?.as_ref() != Some(&previo.clave) {
            return Err("STORE_READ_EVENTS: el historial cambió mientras se guardaba un evento".into());
        }
        let mut archivo = crate::datos_locales::opciones_archivo().read(true).write(true).open(tmp).map_err(error_tmp)?;
        let largo = archivo.metadata().map_err(error_escritura)?.len();
        let (cierre, byte) = ultimo_visible(&mut archivo, largo)?;
        if largo != previo.clave.longitud() || byte != b']' {
            return Err("STORE_EVENTS_CORRUPTED: el archivo de eventos no termina como un arreglo. Conservado sin cambios.".into());
        }
        let (fin, _) = ultimo_visible(&mut archivo, cierre)?;
        archivo.set_len(fin + 1).map_err(error_escritura)?;
        archivo.seek(SeekFrom::End(0)).map_err(error_escritura)?;
        if previo.ultima.is_some() { archivo.write_all(b",").map_err(error_escritura)?; }
        archivo.write_all(&arreglo[1..]).map_err(error_escritura)?;
        archivo
    } else {
        let mut archivo = crate::datos_locales::opciones_archivo().write(true).create_new(true).open(tmp).map_err(error_tmp)?;
        archivo.write_all(arreglo).map_err(error_escritura)?;
        archivo
    };
    archivo.flush().map_err(error_escritura)?;
    archivo.sync_all().map_err(|e| format!("STORE_FSYNC: no se pudo sincronizar a disco: {e}"))
}

/// Posición y valor del último byte que no es espacio antes de `hasta`.
fn ultimo_visible(archivo: &mut File, hasta: u64) -> Result<(u64, u8), String> {
    let mut byte = [0];
    for posicion in (0..hasta).rev() {
        archivo.seek(SeekFrom::Start(posicion)).and_then(|_| archivo.read_exact(&mut byte))
            .map_err(|e| format!("STORE_READ_EVENTS: {e}"))?;
        if !byte[0].is_ascii_whitespace() { return Ok((posicion, byte[0])); }
    }
    Err("STORE_EVENTS_CORRUPTED: el archivo de eventos está vacío. Conservado sin cambios.".into())
}

pub(super) fn recorrer(ruta: &Path, visitar: impl FnMut(RegistroEvento)) -> Result<(), String> {
    if !ruta.exists() { return Ok(()); }
    let archivo = File::open(ruta).map_err(|e| format!("STORE_READ_EVENTS: {e}"))?;
    struct Eventos<F>(F);
    impl<'de, F: FnMut(RegistroEvento)> Visitor<'de> for Eventos<F> {
        type Value = ();
        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("un arreglo de eventos de objetivos")
        }
        fn visit_seq<A: SeqAccess<'de>>(mut self, mut seq: A) -> Result<(), A::Error> {
            while let Some(evento) = seq.next_element::<RegistroEvento>()? {
                (self.0)(evento);
            }
            Ok(())
        }
    }
    let mut deserializer = serde_json::Deserializer::from_reader(BufReader::new(archivo));
    deserializer.deserialize_seq(Eventos(visitar)).and_then(|()| deserializer.end())
        .map_err(|e| format!("STORE_EVENTS_CORRUPTED: el archivo de eventos está corrupto ({e}). Conservado sin cambios."))
}
