mod entorno;
mod procesos;
mod sesion;
use sesion::{Sesion, iniciar, tamano};
#[cfg(test)]
use sesion::MAX_SALIDA;
#[cfg(test)]
mod tests;

use portable_pty::CommandBuilder;
use serde::Serialize;
use std::{collections::HashMap, path::PathBuf, sync::{Arc, Mutex}};

const MAX_SESIONES: usize = 4;
#[derive(Default, Clone)]
pub struct Terminales(Arc<Mutex<HashMap<String, Sesion>>>);
impl Terminales {
    pub fn cerrar_todas(&self) { if let Ok(mut sesiones) = self.0.lock() { sesiones.clear(); } }
}

#[derive(Serialize)]
pub struct Abierta { id: String, titulo: String, carpeta: String, cli: Option<String> }
#[tauri::command]
pub async fn terminal_abrir(app: tauri::AppHandle, estado: tauri::State<'_, Terminales>, repo: Option<String>, proveedor: Option<String>, cuenta: Option<String>) -> Result<Abierta, String> {
    let estado = estado.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        if cfg!(target_os = "android") || cfg!(target_os = "ios") { return Err("La terminal requiere Quimera de escritorio.".into()); }
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).ok_or("Sin carpeta de usuario")?;
        let carpeta = std::fs::canonicalize(repo.filter(|r| !r.trim().is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(&home))).map_err(|_| "Carpeta de proyecto no disponible")?;
        if !carpeta.is_dir() { return Err("El proyecto debe ser una carpeta".into()); }
        let shell = if cfg!(windows) { PathBuf::from(std::env::var_os("SystemRoot").ok_or("No se encontró SystemRoot")?).join("System32/cmd.exe") } else { PathBuf::from("/bin/sh") };
        let mut cmd = CommandBuilder::new(shell);
        cmd.arg(if cfg!(windows) { "/D" } else { "-i" });
        cmd.cwd(&carpeta);
        let mut titulo = "Terminal del proyecto".to_string();
        let mut cli = None;
        if let Some(proveedor) = proveedor {
            use fiber_rs::cuentas_agente::Proveedor;
            let p = match proveedor.as_str() { "codex" => Proveedor::Codex, "claude" => Proveedor::Claude, "agy" => return Err("Gravity no permite garantizar cuentas separadas; no se abre una terminal de cuenta.".into()), _ => return Err("Proveedor inválido".into()) };
            let id = cuenta.ok_or("Falta la cuenta")?;
            let almacen = crate::cuentas_codex::almacen_agente(&app, p)?;
            let ruta = almacen.ruta(&id)?;
            let nombre = if id == "predeterminada" { "Predeterminada".into() } else { almacen.listar()?.into_iter().find(|c| c.id == id).ok_or("Cuenta no encontrada")?.nombre };
            let bin = fiber_rs::objetivo_proveedores::resolver_binario(&proveedor, None).ok_or("El CLI de este proveedor no está instalado")?;
            entorno::preparar(&mut cmd, std::env::vars_os(), Some((&proveedor, &ruta, &bin)))?;
            titulo = format!("{} · {nombre}", if proveedor == "codex" { "Codex" } else { "Claude" });
            cli = Some(bin.to_string_lossy().into_owned());
        } else {
            if cuenta.is_some() { return Err("Falta el proveedor".into()); }
            entorno::preparar(&mut cmd, std::env::vars_os(), None)?;
        }
        let mut sesiones = estado.0.lock().map_err(|_| "No se pudo acceder a las terminales")?;
        if sesiones.len() >= MAX_SESIONES { return Err("Máximo de cuatro terminales. Cierra una para abrir otra.".into()); }
        let sesion = iniciar(cmd, 80, 24)?;
        let id = uuid::Uuid::new_v4().to_string();
        sesiones.insert(id.clone(), sesion);
        Ok(Abierta { id, titulo, carpeta: carpeta.to_string_lossy().into_owned(), cli })
    }).await.map_err(|e| e.to_string())?
}

#[derive(Serialize)]
pub struct Lectura { bytes: Vec<u8>, fin: bool }
#[tauri::command]
pub async fn terminal_leer(estado: tauri::State<'_, Terminales>, id: String) -> Result<Lectura, String> {
    let sesiones = estado.0.lock().map_err(|_| "Terminal no disponible")?;
    let sesion = sesiones.get(&id).ok_or("Terminal cerrada")?;
    let mut b = sesion.salida.0.lock().map_err(|_| "Salida no disponible")?;
    let cantidad = b.bytes.len().min(32768);
    let bytes = b.bytes.drain(..cantidad).collect();
    sesion.salida.1.notify_one();
    Ok(Lectura { bytes, fin: b.fin && b.bytes.is_empty() })
}
#[tauri::command]
pub async fn terminal_escribir(estado: tauri::State<'_, Terminales>, id: String, texto: String) -> Result<(), String> {
    if texto.len() > 8192 { return Err("Entrada demasiado larga; pega hasta 8 KiB a la vez.".into()); }
    let estado = estado.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let writer = estado.0.lock().map_err(|_| "Terminal no disponible")?.get(&id).ok_or("Terminal cerrada")?.writer.clone();
        writer.lock().map_err(|_| "Entrada no disponible")?.write_all(texto.as_bytes()).map_err(|_| "No se pudo escribir en la terminal".into())
    }).await.map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn terminal_redimensionar(estado: tauri::State<'_, Terminales>, id: String, cols: u16, rows: u16) -> Result<(), String> {
    let estado = estado.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        estado.0.lock().map_err(|_| "Terminal no disponible")?.get(&id).ok_or("Terminal cerrada")?.master.resize(tamano(cols, rows)?).map_err(|e| e.to_string())
    }).await.map_err(|e| e.to_string())?
}
#[tauri::command]
pub async fn terminal_cerrar(estado: tauri::State<'_, Terminales>, id: String) -> Result<(), String> {
    let estado = estado.inner().clone();
    tauri::async_runtime::spawn_blocking(move || { let sesion = estado.0.lock().map_err(|_| "Terminal no disponible")?.remove(&id); drop(sesion); Ok(()) }).await.map_err(|e| e.to_string())?
}
