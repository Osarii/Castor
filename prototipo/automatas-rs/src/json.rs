use crate::validar_id;
use serde::{Serialize, de::DeserializeOwned};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};
use uuid::Uuid;

pub(super) fn ruta(directorio: &Path, id: &str) -> Result<PathBuf, String> {
    validar_id(id)?;
    Ok(directorio.join(format!("{id}.json")))
}

pub(super) fn archivos(directorio: &Path) -> Result<Vec<String>, String> {
    let fallo = "No se pudo listar el directorio de automatizaciones.";
    let entradas = match fs::read_dir(directorio) {
        Ok(entradas) => entradas,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err(fallo.into()),
    };
    let mut ids = Vec::new();
    for entrada in entradas {
        let ruta = entrada.map_err(|_| fallo)?.path();
        if ruta.extension().is_some_and(|ext| ext == "json") {
            let id = ruta
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            validar_id(id)?;
            ids.push(id.to_owned());
        }
    }
    ids.sort_unstable();
    Ok(ids)
}

pub(super) fn danado(ruta: &Path) -> String {
    format!(
        "El archivo de automatizaciones «{}» está dañado.",
        ruta.file_name().unwrap_or_default().to_string_lossy()
    )
}

pub(super) fn leer<T: DeserializeOwned + Default>(ruta: &Path) -> Result<T, String> {
    let fallo = "No se pudo leer el archivo de automatizaciones.";
    match fs::symlink_metadata(ruta) {
        Ok(entrada) if entrada.is_file() => {}
        Ok(_) => return Err(danado(ruta)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(T::default()),
        Err(_) => return Err(fallo.into()),
    }
    let archivo = File::open(ruta).map_err(|_| fallo)?;
    serde_json::from_reader(io::BufReader::new(archivo)).map_err(|_| danado(ruta))
}

pub(super) fn escribir(ruta: &Path, datos: &impl Serialize) -> Result<(), String> {
    let padre = ruta
        .parent()
        .ok_or("No se encontró el directorio de automatizaciones.")?;
    let fallo = "No se pudo guardar el archivo de automatizaciones.";
    fs::create_dir_all(padre).map_err(|_| fallo)?;
    let temporal = padre.join(format!(".{}.tmp", Uuid::new_v4()));
    let mut opciones = OpenOptions::new();
    opciones.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opciones, 0o600);
    let mut archivo = opciones.open(&temporal).map_err(|_| fallo)?;
    let resultado = (|| {
        serde_json::to_writer(&mut archivo, datos).map_err(|_| fallo)?;
        archivo
            .flush()
            .and_then(|_| archivo.sync_all())
            .map_err(|_| fallo)?;
        drop(archivo);
        fs::rename(&temporal, ruta).map_err(|_| fallo)?;
        #[cfg(unix)]
        File::open(padre)
            .and_then(|f| f.sync_all())
            .map_err(|_| fallo)?;
        Ok(())
    })();
    if resultado.is_err() {
        let _ = fs::remove_file(temporal);
    }
    resultado.map_err(str::to_owned)
}
