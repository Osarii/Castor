//! Instalación previa a las fases; los reintentos reutilizan el plan sin invocar agentes.
use fiber_rs::{plan_stack::PlanProyecto, safe_git::head_sha};
use instalador_rs::{OpcionesInstalacion, instalar_proyecto};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::{Path, PathBuf}, sync::{Mutex, OnceLock}};

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct EstadoInstalacion {
    pub estado: String,
    pub paquetes: usize,
    pub causa: Option<String>,
}
static ESTADOS: OnceLock<Mutex<HashMap<String, EstadoInstalacion>>> = OnceLock::new();
static INSTALACION: Mutex<()> = Mutex::new(());

fn guardar_estado(repo: &Path, estado: EstadoInstalacion) {
    ESTADOS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner()).insert(repo.to_string_lossy().into_owned(), estado);
}

#[tauri::command]
pub(crate) fn instalacion_stack_estado(repo: String) -> EstadoInstalacion {
    if let Some(estado) = ESTADOS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner()).get(&repo).cloned() { return estado; }
    // El commit propio conserva la etapa completada al volver a abrir Quimera.
    let paquete = fiber_rs::safe_git::git_seguro(Path::new(&repo), &["show", "refs/quimera/dependencias:package.json"])
        .ok().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
    paquete.map(|p| EstadoInstalacion { estado:"listo".into(), paquetes:["dependencies", "devDependencies"].iter().map(|c| p[c].as_object().map_or(0, |o| o.len())).sum(), causa:None }).unwrap_or_default()
}

pub(crate) fn ruta_plan(data: &Path, clave: &str) -> PathBuf {
    data.join("planes-dependencias").join(format!("{clave}.json"))
}

pub(crate) fn guardar_plan(data: &Path, clave: &str, plan: &PlanProyecto) -> Result<(), String> {
    let ruta = ruta_plan(data, clave);
    fiber_rs::datos_locales::crear_directorio(ruta.parent().unwrap()).map_err(|e| e.to_string())?;
    std::fs::write(ruta, serde_json::to_vec(plan).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

pub(crate) fn leer_plan(data: &Path, clave: &str) -> Result<Option<PlanProyecto>, String> {
    match std::fs::read(ruta_plan(data, clave)) {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

pub(crate) fn instalar(repo: &Path, plan: &PlanProyecto) -> Result<(), String> {
    instalar_con_opciones(repo, plan, &OpcionesInstalacion::default())
}

pub(crate) fn instalar_con_opciones(repo: &Path, plan: &PlanProyecto, opciones: &OpcionesInstalacion) -> Result<(), String> {
    if fiber_rs::dependencias_stack::instalacion_en_fase() { return Ok(()); }
    if plan.dependencias.is_empty() && instalador_rs::planificar(repo)?.is_none() { return Ok(()); }
    let _cerrojo = INSTALACION.lock().unwrap_or_else(|e| e.into_inner());
    let mut estado = EstadoInstalacion { estado: "instalando".into(), paquetes: plan.dependencias.len(), causa: None };
    guardar_estado(repo, estado.clone());
    let resultado = instalar_proyecto(repo, &plan.dependencias, opciones);
    estado.estado = if resultado.is_ok() { "listo" } else { "fallida" }.into();
    estado.causa = resultado.as_ref().err().map(|e| format!("No se pudieron instalar las dependencias del stack: {e}"));
    guardar_estado(repo, estado.clone());
    resultado.map(|_| ()).map_err(|_| estado.causa.unwrap())
}

pub(crate) fn instalar_y_guardar(data: &Path, clave: &str, repo: &Path, plan: &PlanProyecto) -> Result<String, String> {
    guardar_plan(data, clave, plan)?;
    instalar(repo, plan)?;
    head_sha(repo)
}

#[cfg(test)]
#[path = "instalador_plan_tests.rs"]
mod tests;
