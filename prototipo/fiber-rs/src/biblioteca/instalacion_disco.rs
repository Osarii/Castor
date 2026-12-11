//! Almacenamiento seguro en disco para instalaciones por proyecto (L3).
//! Nunca sigue enlaces simbólicos ni escribe en ~/.claude, ~/.codex ni ~/.gemini.
use crate::biblioteca::{
    cache::sha256_hex,
    instalacion_tipos::{
        validar_ruta_instalacion, ManifiestoProyecto, PropuestaInstalacion,
        MAX_PROPUESTAS_PENDIENTES, TTL_PROPUESTA_SEGS, VERSION_INSTALADOS,
    },
};
use serde::{de::DeserializeOwned, Serialize};
use std::{
    fs::{self, File},
    io::Read,
    path::{Component, Path, PathBuf},
    time::UNIX_EPOCH,
};

pub(super) const MAX_MANIFIESTO_BYTES: u64 = 2 * 1024 * 1024;
// El JSON puede duplicar el texto al escapar comillas, barras y saltos de línea.
pub(super) const MAX_PROPUESTA_BYTES: u64 = 2 * super::instalacion_tipos::MAX_BYTES_ELEMENTO as u64 + 1024 * 1024;

pub(super) fn bloquear_proyecto(
    data: &Path,
    proyecto: &str,
) -> Result<(crate::objetivos_store::BloqueoArchivo, std::sync::MutexGuard<'static, ()>), String> {
    static CERROJO: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let hilo = CERROJO.lock()
        .map_err(|_| "BIBLIOTECA_OCUPADA: falló una escritura anterior; vuelve a abrir Quimera")?;
    let carpeta = asegurar_carpeta_segura(data, &["proyectos", &clave_proyecto(proyecto)])?;
    let ruta = carpeta.join("instalacion.lock");
    validar_no_enlace(&ruta)?;
    let archivo = crate::objetivos_store::BloqueoArchivo::adquirir(&ruta)
        .map_err(|_| "BIBLIOTECA_OCUPADA: otra instancia está modificando este proyecto; vuelve a intentarlo")?;
    // Liberar primero el archivo evita que el siguiente hilo encuentre un candado propio.
    Ok((archivo, hilo))
}

pub fn validar_raiz_datos_quimera(data: &Path) -> Result<(), String> {
    if data.as_os_str().is_empty() {
        return Err("BIBLIOTECA_DESTINO: carpeta de datos vacía.".into());
    }
    for componente in data.components() {
        match componente {
            Component::ParentDir => {
                return Err(
                    "BIBLIOTECA_DESTINO: la carpeta de datos no puede contener '..'.".into(),
                );
            }
            Component::Normal(seg) => {
                if let Some(texto) = seg.to_str() {
                    if [".claude", ".codex", ".agents", ".gemini"]
                        .iter()
                        .any(|p| texto.eq_ignore_ascii_case(p))
                    {
                        return Err(
                            "BIBLIOTECA_DESTINO: Quimera nunca escribe en ~/.claude, ~/.codex, ~/.agents ni ~/.gemini."
                                .into(),
                        );
                    }
                }
            }
            _ => {}
        }
    }
    validar_no_enlace(data)
}

pub(super) fn validar_no_enlace(ruta: &Path) -> Result<(), String> {
    match fs::symlink_metadata(ruta) {
        Ok(meta) if meta.file_type().is_symlink() => {
            Err("BIBLIOTECA_RUTA: se rechazó un enlace simbólico en los datos de la biblioteca.".into())
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err("BIBLIOTECA_RUTA: no se pudo verificar la ruta de almacenamiento.".into()),
    }
}

pub(super) fn asegurar_carpeta_segura(raiz: &Path, segmentos: &[&str]) -> Result<PathBuf, String> {
    validar_raiz_datos_quimera(raiz)?;
    let mut actual = raiz.to_path_buf();
    fs::create_dir_all(&actual)
        .map_err(|_| "BIBLIOTECA_DATOS: no se pudo preparar la carpeta de la biblioteca.".to_string())?;
    validar_no_enlace(&actual)?;
    for seg in segmentos {
        if seg.is_empty() || *seg == "." || *seg == ".." || seg.contains(['/', '\\', '\0']) {
            return Err("BIBLIOTECA_RUTA: segmento de carpeta de almacenamiento inválido.".into());
        }
        actual.push(seg);
        validar_no_enlace(&actual)?;
        if !actual.exists() {
            fs::create_dir(&actual)
                .map_err(|_| "BIBLIOTECA_DATOS: no se pudo crear una subcarpeta de instalación.".to_string())?;
        }
        validar_no_enlace(&actual)?;
    }
    Ok(actual)
}

pub(super) fn ruta_segura_bajo(base: &Path, relativa: &str) -> Result<PathBuf, String> {
    let limpia = validar_ruta_instalacion(relativa)?;
    validar_no_enlace(base)?;
    let mut actual = base.to_path_buf();
    for parte in limpia.split('/') {
        actual.push(parte);
        validar_no_enlace(&actual)?;
    }
    Ok(actual)
}

pub(super) fn leer_json<T: DeserializeOwned>(ruta: &Path, max_bytes: u64) -> Option<T> {
    let meta = fs::symlink_metadata(ruta).ok()?;
    if meta.file_type().is_symlink() || !meta.is_file() || meta.len() > max_bytes {
        return None;
    }
    let archivo = File::open(ruta).ok()?;
    let mut bytes = Vec::with_capacity((meta.len() as usize).min(max_bytes as usize));
    archivo.take(max_bytes.saturating_add(1)).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > max_bytes {
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

pub(super) fn escribir_bytes_atomico(ruta: &Path, bytes: &[u8]) -> Result<(), String> {
    let Some(carpeta) = ruta.parent() else {
        return Err("BIBLIOTECA_DATOS: ruta destino sin carpeta padre.".into());
    };
    validar_no_enlace(carpeta)?;
    fs::create_dir_all(carpeta)
        .map_err(|_| "BIBLIOTECA_DATOS: no se pudo crear la carpeta destino.".to_string())?;
    validar_no_enlace(carpeta)?;
    validar_no_enlace(ruta)?;
    crate::objetivos_store::JsonObjetivosStore::escribir_atomico(ruta, bytes)
        .map_err(|_| "BIBLIOTECA_DATOS: no se pudo confirmar la escritura del archivo".into())
}

pub(super) fn escribir_json_atomico<T: Serialize>(ruta: &Path, valor: &T) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(valor)
        .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el manifiesto.".to_string())?;
    escribir_bytes_atomico(ruta, &bytes)
}

pub(super) fn eliminar_arbol_seguro(ruta: &Path) -> Result<(), String> {
    let meta = match fs::symlink_metadata(ruta) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(_) => return Err("BIBLIOTECA_DATOS: no se pudo inspeccionar la ruta al limpiar.".into()),
    };
    if meta.file_type().is_symlink() {
        return Err("BIBLIOTECA_RUTA: se rechazó eliminar un enlace simbólico.".into());
    }
    if meta.is_file() {
        return fs::remove_file(ruta)
            .map_err(|_| "BIBLIOTECA_DATOS: no se pudo eliminar el archivo.".to_string());
    }
    if meta.is_dir() {
        let entradas = fs::read_dir(ruta)
            .map_err(|_| "BIBLIOTECA_DATOS: no se pudo listar la carpeta a eliminar.".to_string())?;
        for entrada in entradas {
            let entrada = entrada
                .map_err(|_| "BIBLIOTECA_DATOS: error leyendo la carpeta a eliminar.".to_string())?;
            eliminar_arbol_seguro(&entrada.path())?;
        }
        fs::remove_dir(ruta)
            .map_err(|_| "BIBLIOTECA_DATOS: no se pudo eliminar la carpeta.".to_string())?;
    }
    Ok(())
}

pub(super) fn clave_proyecto(proyecto_id: &str) -> String {
    sha256_hex(proyecto_id.as_bytes())
}

pub(super) fn clave_elemento(elemento_id: &str) -> String {
    sha256_hex(elemento_id.as_bytes())
}

pub(super) fn ruta_carpeta_proyecto(data: &Path, proyecto_id: &str) -> PathBuf {
    data.join("proyectos").join(clave_proyecto(proyecto_id))
}

pub(super) fn ruta_manifiesto_proyecto(data: &Path, proyecto_id: &str) -> PathBuf {
    ruta_carpeta_proyecto(data, proyecto_id).join("instalados.json")
}

pub(super) fn ruta_contenido_elemento(data: &Path, proyecto_id: &str, elemento_id: &str) -> PathBuf {
    ruta_carpeta_proyecto(data, proyecto_id)
        .join("contenido")
        .join(clave_elemento(elemento_id))
}

pub(super) fn ruta_propuesta(data: &Path, propuesta_id: &str) -> PathBuf {
    data.join("propuestas").join(format!("{propuesta_id}.json"))
}

pub(super) fn etiqueta_ubicacion(proyecto_id: &str) -> String {
    let hash = clave_proyecto(proyecto_id);
    format!("datos-quimera/biblioteca/proyectos/{}", &hash[..12])
}

pub(super) fn leer_manifiesto(
    data: &Path,
    proyecto_id: &str,
) -> Result<Option<ManifiestoProyecto>, String> {
    validar_raiz_datos_quimera(data)?;
    let carpeta_proy = ruta_carpeta_proyecto(data, proyecto_id);
    validar_no_enlace(&data.join("proyectos"))?;
    validar_no_enlace(&carpeta_proy)?;
    let ruta = ruta_manifiesto_proyecto(data, proyecto_id);
    validar_no_enlace(&ruta)?;
    if !ruta.try_exists().map_err(|_| "BIBLIOTECA_DATOS: no se pudo consultar el manifiesto")? {
        return Ok(None);
    }
    let manifiesto: ManifiestoProyecto = leer_json(&ruta, MAX_MANIFIESTO_BYTES)
        .ok_or("BIBLIOTECA_DATOS: manifiesto de instalados dañado o ilegible; se conserva sin modificar")?;
    if manifiesto.version != VERSION_INSTALADOS || manifiesto.proyecto_id != proyecto_id {
        return Err("BIBLIOTECA_DATOS: manifiesto de instalados incompatible; se conserva sin modificar".into());
    }
    Ok(Some(manifiesto))
}

pub(super) fn podar_propuestas(carpeta: &Path, ahora: u64) {
    let Ok(entradas) = fs::read_dir(carpeta) else { return; };
    let mut archivos: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    for entrada in entradas.filter_map(Result::ok) {
        let ruta = entrada.path();
        let Ok(meta) = fs::symlink_metadata(&ruta) else { continue; };
        if meta.file_type().is_symlink() || !meta.is_file() {
            continue;
        }
        if ruta.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Some(prop) = leer_json::<PropuestaInstalacion>(&ruta, MAX_PROPUESTA_BYTES) {
            if ahora.saturating_sub(prop.creada_en) >= TTL_PROPUESTA_SEGS {
                let _ = fs::remove_file(&ruta);
                continue;
            }
        }
        let fecha = meta.modified().unwrap_or(UNIX_EPOCH);
        archivos.push((fecha, ruta));
    }
    if archivos.len() <= MAX_PROPUESTAS_PENDIENTES {
        return;
    }
    archivos.sort_by_key(|(f, _)| *f);
    let sobrantes = archivos.len() - MAX_PROPUESTAS_PENDIENTES;
    for (_, ruta) in archivos.into_iter().take(sobrantes) {
        let _ = fs::remove_file(ruta);
    }
}
