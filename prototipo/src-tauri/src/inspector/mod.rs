pub(crate) mod rutas;
mod git;
mod lectura;
mod directorio;
pub(crate) mod imagen;
#[cfg(test)]
mod tests;
use serde::Serialize;
use std::{fs, io::Read, path::Path};

const MAX_ARCHIVO: usize = 256 * 1024;
const MAX_LINEAS_DIFF: usize = 1200;
const MAX_ENTRADAS: usize = 300;

#[derive(Serialize)]
pub struct Entrada { ruta: String, nombre: String, carpeta: bool, aviso: Option<String> }
#[derive(Serialize)]
pub struct Listado { entradas: Vec<Entrada>, limitado: bool }
#[tauri::command]
pub async fn inspector_arbol(repo: String, ruta: String) -> Result<Listado, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = rutas::raiz(&repo)?;
        rutas::resolver(&root, &ruta, false)?;
        let contenido = directorio::listar(&root, &ruta, MAX_ENTRADAS + 1)?;
        let mut entradas = vec![];
        let mut limitado = false;
        for entrada in contenido {
            if entradas.len() == MAX_ENTRADAS { limitado = true; break; }
            let nombre = entrada.nombre;
            let rel = Path::new(&ruta).join(&nombre).to_string_lossy().into_owned();
            let aviso = rutas::resolver(&root, &rel, false).err();
            let carpeta = entrada.carpeta;
            entradas.push(Entrada { ruta: rel, nombre, carpeta, aviso });
        }
        entradas.sort_by(|a, b| b.carpeta.cmp(&a.carpeta).then(a.nombre.cmp(&b.nombre)));
        Ok(Listado { entradas, limitado })
    }).await.map_err(|e| e.to_string())?
}
fn contenido(root: &Path, relativa: &str) -> Result<String, String> {
    let ruta = rutas::resolver(root, relativa, false)?;
    if !fs::symlink_metadata(&ruta).map_err(|_| "Archivo no disponible")?.is_file() { return Err("Solo se muestran archivos regulares.".into()); }
    let mut file = lectura::abrir(root, relativa, false)?;
    let meta = file.metadata().map_err(|_| "No se pudo leer el archivo")?;
    if !meta.is_file() { return Err("Solo se muestran archivos regulares.".into()); }
    if meta.len() > MAX_ARCHIVO as u64 { return Err("Archivo grande: el límite de lectura es 256 KiB.".into()); }
    let mut bytes = Vec::new();
    file.by_ref().take(MAX_ARCHIVO as u64 + 1).read_to_end(&mut bytes).map_err(|_| "No se pudo leer el archivo")?;
    if bytes.len() > MAX_ARCHIVO { return Err("El archivo excede 256 KiB.".into()); }
    rutas::resolver(root, relativa, false)?;
    if bytes.contains(&0) { return Err("Archivo binario: no se muestra su contenido.".into()); }
    let texto = String::from_utf8(bytes).map_err(|_| "Archivo binario o texto no UTF-8: no se muestra su contenido.")?;
    if clave_privada(&texto) { return Err("Posible llave privada: contenido protegido.".into()); }
    Ok(texto)
}
fn clave_privada(texto: &str) -> bool { texto.contains("PRIVATE KEY-----") || texto.contains("\"private_key\"") || texto.contains("\"refresh_token\"") }
#[tauri::command]
pub async fn inspector_contenido(repo: String, ruta: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || contenido(&rutas::raiz(&repo)?, &ruta)).await.map_err(|e| e.to_string())?
}

#[derive(Serialize)]
pub struct Cambio { ruta: String, estado: String, aviso: Option<String> }
fn cambios_con_ajuste(root: &Path, sin_seguimiento: &str) -> Result<Vec<Cambio>, String> {
    git::validar(root)?;
    let texto = git::ejecutar(root, &["status", "--porcelain=v1", "-z", sin_seguimiento, "--ignore-submodules=all"])?;
    let mut partes = texto.split('\0');
    let mut filas = vec![];
    while let Some(p) = partes.next() {
        if p.len() < 4 { continue; }
        let estado = p.get(..2).ok_or("Estado Git inválido")?;
        let ruta = p.get(3..).ok_or("Ruta Git inválida")?;
        if estado.contains('R') || estado.contains('C') { partes.next(); }
        if filas.len() >= MAX_ENTRADAS { return Err("Más de 300 cambios. Abre archivos desde el árbol para revisarlos.".into()); }
        filas.push(Cambio { ruta: ruta.into(), estado: estado.into(), aviso: rutas::resolver(root, ruta, true).err() });
    }
    Ok(filas)
}
fn cambios(root: &Path) -> Result<Vec<Cambio>, String> {
    cambios_con_ajuste(root, "--untracked-files=normal")
}

#[tauri::command]
pub async fn inspector_cambios_archivos(repo: String) -> Result<Vec<Cambio>, String> {
    tauri::async_runtime::spawn_blocking(move || cambios_con_ajuste(&rutas::raiz(&repo)?, "--untracked-files=all")).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn inspector_cambios(repo: String) -> Result<Vec<Cambio>, String> {
    tauri::async_runtime::spawn_blocking(move || cambios(&rutas::raiz(&repo)?)).await.map_err(|e| e.to_string())?
}
fn texto_git(root: &Path, objeto: &str) -> Result<String, String> {
    let tamano: u64 = git::ejecutar(root, &["cat-file", "-s", objeto])?.trim().parse().map_err(|_| "Tamaño de Git inválido")?;
    if tamano > MAX_ARCHIVO as u64 { return Err("La versión de Git supera 256 KiB.".into()); }
    let texto = git::ejecutar(root, &["cat-file", "blob", objeto])?;
    if texto.len() > MAX_ARCHIVO || texto.contains('\0') || texto.contains('\u{fffd}') { return Err("La versión de Git es binaria, no UTF-8 o mayor de 256 KiB.".into()); }
    if clave_privada(&texto) { return Err("Posible llave privada en la versión de Git: contenido protegido.".into()); }
    Ok(texto)
}
fn parche(root: &Path, ruta: &str, indice: bool) -> Result<Vec<fiber_rs::vista_cambios::LineaDiff>, String> {
    let fisica = rutas::resolver(root, ruta, true)?;
    git::validar(root)?;
    let antes = if git::ejecutar(root, &["cat-file", "-e", &format!("HEAD:{ruta}")]).is_ok() { texto_git(root, &format!("HEAD:{ruta}"))? } else { String::new() };
    let despues = if indice {
        if git::ejecutar(root, &["ls-files", "--", ruta])?.is_empty() { String::new() } else { texto_git(root, &format!(":{ruta}"))? }
    } else if fisica.exists() { contenido(root, ruta)? } else { String::new() };
    // El comparador compartido usa LCS: se limita antes de reservar su matriz cuadrática.
    if antes.lines().count() > MAX_LINEAS_DIFF || despues.lines().count() > MAX_LINEAS_DIFF { return Err("La comparación admite hasta 1200 líneas por versión. Revisa el contenido desde Archivos.".into()); }
    Ok(fiber_rs::vista_cambios::diff_lineas(&antes, &despues))
}
#[tauri::command]
pub async fn inspector_diff(repo: String, ruta: String, indice: bool) -> Result<Vec<fiber_rs::vista_cambios::LineaDiff>, String> {
    tauri::async_runtime::spawn_blocking(move || parche(&rutas::raiz(&repo)?, &ruta, indice)).await.map_err(|e| e.to_string())?
}
