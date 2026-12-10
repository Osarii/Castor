mod entorno;
mod rutas;
mod procesos;
mod sesion;
use sesion::{Sesion, iniciar_con_emisor, tamano};
#[cfg(test)]
use sesion::{MAX_LOTE, MAX_SALIDA, iniciar};
#[cfg(test)]
mod tests;

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use portable_pty::CommandBuilder;
use tauri::Manager;
use serde::Serialize;
use std::{collections::HashMap, io::Write, path::PathBuf, sync::{Arc, Mutex}};

const MAX_SESIONES: usize = 4;

/// Orden que abre el inicio de sesión del CLI de la cuenta dentro de la terminal.
/// Claude con un perfil propio usa `setup-token`: el token resultante se guarda en
/// la carpeta de la cuenta desde Ajustes y sirve también para las corridas aisladas.
fn orden_inicio_sesion(proveedor: &str, predeterminada: bool) -> String {
    let sub = match (proveedor, predeterminada) {
        ("claude", true) => "auth login",
        ("claude", false) => "setup-token",
        _ => "login",
    };
    format!("\"$QUIMERA_CLI\" {sub}\n")
}
#[derive(Default, Clone)]
pub struct Terminales(Arc<Mutex<HashMap<String, Sesion>>>);
impl Terminales {
    pub fn cerrar_todas(&self) { if let Ok(mut sesiones) = self.0.lock() { sesiones.clear(); } }
}

#[derive(Serialize)]
pub struct Abierta { id: String, titulo: String, carpeta: String, cli: Option<String> }
#[derive(Serialize, Clone)]
pub struct SalidaTerminal { datos: String, fin: bool }
#[tauri::command]
pub async fn terminal_abrir(
    app: tauri::AppHandle,
    estado: tauri::State<'_, Terminales>,
    repo: Option<String>,
    proveedor: Option<String>,
    cuenta: Option<String>,
    iniciar_sesion: Option<bool>,
    canal: tauri::ipc::Channel<SalidaTerminal>,
) -> Result<Abierta, String> {
    let estado = estado.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        if cfg!(target_os = "android") || cfg!(target_os = "ios") { return Err("La terminal requiere Quimera de escritorio.".into()); }
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).ok_or("Sin carpeta de usuario")?;
        let datos = app.path().app_data_dir().map_err(|_| "Carpeta de datos no disponible")?;
        let datos_fiber = crate::vista_fases::directorio_datos(&app)?;
        // La terminal de una cuenta sirve para iniciar sesión: no necesita un proyecto abierto.
        let sin_repo = repo.as_deref().is_none_or(|r| r.trim().is_empty());
        let carpeta = if sin_repo && matches!(proveedor.as_deref(), Some("codex" | "claude")) {
            rutas::carpeta_inicio_sesion(&std::env::temp_dir())?
        } else {
            rutas::validar(repo.as_deref(), &PathBuf::from(home), &[datos, datos_fiber])?
        };
        let mut orden_inicial = None;
        let shell = if cfg!(windows) { PathBuf::from(std::env::var_os("SystemRoot").ok_or("No se encontró SystemRoot")?).join("System32/cmd.exe") } else { PathBuf::from("/bin/sh") };
        let mut cmd = CommandBuilder::new(shell);
        cmd.arg(if cfg!(windows) { "/D" } else { "-i" });
        cmd.cwd(&carpeta);
        let mut titulo = "Terminal del proyecto".to_string();
        let mut cli = None;
        if proveedor.as_deref() == Some("personalizado") {
            let perfil = fiber_rs::agente_personalizado::leer()?.ok_or("Configura el agente personalizado en Ajustes.")?;
            if perfil.salida.is_some() { return Err("El perfil está configurado para ejecutarse sin interacción.".into()); }
            let (bin, args) = perfil.preparar(&carpeta, "")?;
            cmd = CommandBuilder::new(bin);
            cmd.args(args);
            cmd.cwd(&carpeta);
            entorno::preparar(&mut cmd, std::env::vars_os(), None)?;
            titulo = "Agente personalizado".into();
        } else if let Some(proveedor) = proveedor {
            use fiber_rs::cuentas_agente::Proveedor;
            let p = match proveedor.as_str() { "codex" => Proveedor::Codex, "claude" => Proveedor::Claude, "agy" => return Err("Gravity no permite garantizar cuentas separadas; no se abre una terminal de cuenta.".into()), _ => return Err("Proveedor inválido".into()) };
            let id = cuenta.ok_or("Falta la cuenta")?;
            let almacen = crate::cuentas_codex::almacen_agente(&app, p)?;
            let ruta = almacen.ruta(&id)?;
            let nombre = if id == "predeterminada" { "Predeterminada".into() } else { almacen.listar()?.into_iter().find(|c| c.id == id).ok_or("Cuenta no encontrada")?.nombre };
            let bin = fiber_rs::objetivo_proveedores::resolver_binario(&proveedor, None).ok_or("El CLI de este proveedor no está instalado")?;
            entorno::preparar(&mut cmd, std::env::vars_os(), Some((&proveedor, &ruta, &bin)))?;
            titulo = format!("{} · {nombre}", if proveedor == "codex" { "Codex" } else { "Claude" });
            if iniciar_sesion == Some(true) { orden_inicial = Some(orden_inicio_sesion(&proveedor, id == "predeterminada")); }
            cli = Some(bin.to_string_lossy().into_owned());
        } else {
            if cuenta.is_some() { return Err("Falta el proveedor".into()); }
            entorno::preparar(&mut cmd, std::env::vars_os(), None)?;
        }
        let mut sesiones = estado.0.lock().map_err(|_| "No se pudo acceder a las terminales")?;
        if sesiones.len() >= MAX_SESIONES { return Err("Máximo de cuatro terminales. Cierra una para abrir otra.".into()); }
        let emisor = Box::new(move |bytes: Vec<u8>, fin: bool| {
            let datos = if bytes.is_empty() { String::new() } else { BASE64.encode(bytes) };
            canal.send(SalidaTerminal { datos, fin }).is_ok()
        });
        let sesion = iniciar_con_emisor(cmd, 80, 24, Some(emisor))?;
        if let Some(orden) = orden_inicial {
            // El shell lee la orden en cuanto arranca; el usuario ve el comando escrito.
            let _ = sesion.writer.lock().map(|mut w| { let _ = w.write_all(orden.as_bytes()); let _ = w.flush(); });
        }
        let id = uuid::Uuid::new_v4().to_string();
        sesiones.insert(id.clone(), sesion);
        Ok(Abierta { id, titulo, carpeta: carpeta.to_string_lossy().into_owned(), cli })
    }).await.map_err(|e| e.to_string())?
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
