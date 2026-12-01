//! Índice local optativo de commits; sin recorridos del árbol editable ni trabajo de fondo.
use super::almacen;
use crate::{contratos::{BloqueContexto, Tarea}, objetivos_store::{BloqueoArchivo, JsonObjetivosStore}};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, path::{Path, PathBuf}, sync::Mutex, time::{Duration, Instant}};
pub(crate) mod lectura;
pub(crate) mod relaciones;
#[cfg(test)] mod tests;
const MAX_ARCHIVOS: usize = 256;
const MAX_RELACIONES: usize = 2048;
const MAX_CACHE: usize = 2 * 1024 * 1024;
const MAX_INDICE: usize = 512 * 1024;
const PLAZO: Duration = Duration::from_secs(8);
static CERROJO: Mutex<()> = Mutex::new(());

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relacion { pub desde: String, pub hacia: String, pub tipo: String }
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Indice {
    pub commit: String, pub archivos: Vec<String>, pub relaciones: Vec<Relacion>,
    pub parcial: bool, pub omitidos: usize, pub sin_resolver: usize,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Documento { version: u8, activo: bool, #[serde(default)] impacto: bool, indices: Vec<Indice> }
fn ruta(data: &Path, repo: &Path) -> Result<PathBuf, String> {
    let comun = lectura::comun(repo)?;
    Ok(data.join("directorio").join(format!("{:x}.json", Sha256::digest(comun.to_string_lossy().as_bytes()))))
}
fn leer(data: &Path, ruta: &Path) -> Result<Documento, String> {
    for p in [data, ruta.parent().ok_or("Falta la carpeta del índice")?, ruta] {
        if let Ok(m) = fs::symlink_metadata(p) {
            if m.file_type().is_symlink() || (p != ruta && !m.is_dir()) || (p == ruta && !m.is_file()) {
                return Err("Directorio inteligente: almacén inválido".into());
            }
        }
    }
    if !ruta.try_exists().map_err(|e| e.to_string())? {
        return Ok(Documento { version: 1, activo: false, impacto: false, indices: vec![] });
    }
    let d: Documento = serde_json::from_slice(&almacen::leer_limitado(ruta, MAX_CACHE)?)
        .map_err(|_| "Directorio inteligente dañado; se conserva el archivo")?;
    if d.version != 1 || d.indices.len() > 3 { return Err("Versión o tamaño de directorio incompatible".into()); }
    for i in &d.indices { validar(i)?; }
    Ok(d)
}
pub(super) fn activo(data: &Path, repo: &Path) -> Result<bool, String> {
    if !data.join("directorio").try_exists().map_err(|e| e.to_string())? { return Ok(false); }
    let d = leer(data, &ruta(data, repo)?)?;
    Ok(d.activo && d.impacto)
}
fn validar(i: &Indice) -> Result<(), String> {
    let segura = |p: &String| p.len() <= 512 && crate::scope_audit::ruta_relativa_valida(p);
    if serde_json::to_vec(i).map_err(|e| e.to_string())?.len() > MAX_INDICE
        || !crate::safe_git::es_sha_git(&i.commit) || i.archivos.len() > MAX_ARCHIVOS
        || i.relaciones.len() > MAX_RELACIONES || !i.archivos.iter().all(segura)
        || i.archivos.windows(2).any(|p| p[0] >= p[1])
        || i.relaciones.iter().any(|r| !i.archivos.contains(&r.desde) || !i.archivos.contains(&r.hacia)
            || !["import", "use", "mod"].contains(&r.tipo.as_str())) {
        return Err("Índice de directorio inválido".into());
    }
    Ok(())
}
fn guardar(data: &Path, ruta: &Path, d: &Documento) -> Result<(), String> {
    let bytes = serde_json::to_vec(d).map_err(|e| e.to_string())?;
    if bytes.len() > MAX_CACHE { return Err("El directorio supera 2 MiB".into()); }
    // La lectura previa valida también los enlaces del destino antes de escribir.
    leer(data, ruta)?;
    JsonObjetivosStore::escribir_atomico(ruta, &bytes)
}
fn indice(d: &mut Documento, repo: &Path, commit: &str, inicio: Instant) -> Result<Indice, String> {
    if let Some(i) = d.indices.iter().find(|i| i.commit == commit) { return Ok(i.clone()); }
    let i = lectura::calcular(repo, commit, inicio)?;
    validar(&i)?;
    if d.indices.len() == 3 { d.indices.remove(0); }
    d.indices.push(i.clone());
    Ok(i)
}
pub fn comando(data: &Path, accion: &str, v: Value) -> Result<Value, String> {
    let repo = v["repo"].as_str().filter(|s| !s.is_empty() && s.len() <= 4096).ok_or("Falta el proyecto")?;
    let repo = Path::new(repo);
    if accion == "directorio_estado" && !data.join("directorio").try_exists().map_err(|e| e.to_string())? {
        return Ok(json!({"activo":false,"impacto":false,"indice":null}));
    }
    let ruta = ruta(data, repo)?;
    let _hilo = CERROJO.lock().map_err(|_| "Directorio ocupado")?;
    if accion == "directorio_estado" {
        let d = leer(data, &ruta)?;
        return Ok(json!({"activo":d.activo,"impacto":d.impacto,"indice":d.indices.last()}));
    }
    if !matches!(accion, "directorio_calcular" | "directorio_desactivar" | "directorio_impacto_activar" | "directorio_impacto_desactivar") { return Err("Acción de directorio desconocida".into()); }
    leer(data, &ruta)?;
    let _bloqueo = BloqueoArchivo::adquirir(&ruta.with_extension("lock"))?;
    let mut d = leer(data, &ruta)?;
    if accion == "directorio_impacto_activar" {
        if !d.activo { return Err("Calcula y activa primero el directorio inteligente".into()); }
        d.impacto = true;
    } else if accion == "directorio_impacto_desactivar" {
        d.impacto = false;
    } else if accion == "directorio_desactivar" {
        d.activo = false;
        d.impacto = false;
    } else {
        let inicio = Instant::now();
        let commit = lectura::head(repo, inicio)?;
        let i = indice(&mut d, repo, &commit, inicio)?;
        d.indices.retain(|a| a.commit != commit);
        d.indices.push(i);
        d.activo = true;
    }
    guardar(data, &ruta, &d)?;
    Ok(json!({"activo":d.activo,"impacto":d.impacto,"indice":d.indices.last()}))
}
pub fn contexto(data: &Path, t: &Tarea) -> Result<Vec<BloqueContexto>, String> {
    if !data.join("directorio").try_exists().map_err(|e| e.to_string())? { return Ok(vec![]); }
    let ruta = ruta(data, &t.repo)?;
    let mut d = leer(data, &ruta)?;
    if !d.activo { return Ok(vec![]); }
    if !crate::safe_git::es_sha_git(&t.base_commit) { return Err("Directorio: commit base inválido".into()); }
    let i = if let Some(i) = d.indices.iter().find(|i| i.commit == t.base_commit) { i.clone() } else {
        let _hilo = CERROJO.lock().map_err(|_| "Directorio ocupado")?;
        let _bloqueo = BloqueoArchivo::adquirir(&ruta.with_extension("lock"))?;
        d = leer(data, &ruta)?;
        if !d.activo { return Ok(vec![]); }
        let i = indice(&mut d, &t.repo, &t.base_commit, Instant::now())?;
        guardar(data, &ruta, &d)?;
        i
    };
    Ok(vec![seleccionar(&i, t)])
}
fn seleccionar(i: &Indice, t: &Tarea) -> BloqueContexto {
    let objetivo = t.objetivo.to_lowercase();
    let exactas: Vec<_> = i.archivos.iter().filter(|p| t.archivos.contains(p)
        || objetivo.contains(&p.to_lowercase())).collect();
    // shortcut: con alcance amplio se usan nombres del objetivo; añadir resolución semántica solo con evidencia de necesidad.
    let semillas: Vec<_> = if exactas.is_empty() {
        i.archivos.iter().filter(|p| {
            let nombre = Path::new(p).file_stem().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
            let mencionado = nombre.len() >= 3 && objetivo.split(|c: char| !c.is_alphanumeric() && c != '_').any(|s| s == nombre);
            mencionado || t.archivos.iter().any(|a| a != "**" && a != "*" && crate::scope_audit::coincide_alcance(p, a))
        }).take(32).collect()
    } else { exactas.into_iter().take(32).collect() };
    let mut texto = format!("Commit {}. Índice {}. Relaciones estáticas directas; no garantizan todos los usos.\n", i.commit, if i.parcial { "parcial" } else { "calculado" });
    let mut agregar = |linea: String| {
        let linea = crate::secretos::redactar(&linea);
        if texto.len() + linea.len() <= 3700 { texto.push_str(&linea); }
    };
    if semillas.is_empty() { agregar("Sin archivos relacionados identificados para esta tarea.\n".into()); }
    for p in &semillas { agregar(format!("Archivo: {p}\n")); }
    for r in &i.relaciones {
        if semillas.contains(&&r.desde) || semillas.contains(&&r.hacia) {
            agregar(format!("{} —{}→ {}\n", r.desde, r.tipo, r.hacia));
        }
    }
    BloqueContexto { origen: "cerebro.directorio".into(), titulo: "Archivos relacionados con la tarea".into(), texto }
}
