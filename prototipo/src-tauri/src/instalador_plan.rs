//! Instalación previa a las fases; los reintentos reutilizan el plan sin invocar agentes.
use fiber_rs::{plan_stack::PlanProyecto, safe_git::head_sha};
use instalador_rs::{OpcionesInstalacion, instalar_proyecto_con_cargo};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::{Path, PathBuf}, sync::{Mutex, OnceLock}};

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct EstadoInstalacion {
    pub estado: String,
    pub paquetes: usize,
    pub causa: Option<String>,
    /// Entradas del plan que no pertenecen al manifiesto de la aplicación.
    #[serde(default)]
    pub omitidas: Vec<String>,
    /// Títulos de las fases guardadas cuando la instalación falla.
    #[serde(default)]
    pub fases: Vec<String>,
}
static ESTADOS: OnceLock<Mutex<HashMap<String, EstadoInstalacion>>> = OnceLock::new();
static INSTALACION: Mutex<()> = Mutex::new(());

fn guardar_estado(repo: &Path, estado: EstadoInstalacion) {
    ESTADOS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner()).insert(repo.to_string_lossy().into_owned(), estado);
}

fn ruta_fallo(data: &Path, repo: &Path) -> PathBuf {
    use sha2::{Digest, Sha256};
    data.join("instalaciones-fallidas").join(format!("{:x}.json", Sha256::digest(repo.to_string_lossy().as_bytes())))
}

#[tauri::command]
pub(crate) fn instalacion_stack_estado(app: tauri::AppHandle, repo: String) -> EstadoInstalacion {
    let data = crate::rutas_datos::directorio_datos(&app).ok();
    estado_de(data.as_deref(), repo)
}

fn estado_de(data: Option<&Path>, repo: String) -> EstadoInstalacion {
    if let Some(estado) = ESTADOS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner()).get(&repo).cloned() { return estado; }
    // Un fallo sobrevive al reinicio junto con las fases.
    if let Some(fallo) = data.and_then(|d| std::fs::read(ruta_fallo(d, Path::new(&repo))).ok())
        .and_then(|b| serde_json::from_slice(&b).ok()) { return fallo; }
    // El commit propio conserva la etapa completada al volver a abrir Quimera.
    let paquete = fiber_rs::safe_git::git_seguro(Path::new(&repo), &["show", "refs/quimera/dependencias:package.json"])
        .ok().and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
    paquete.map(|p| EstadoInstalacion { estado:"listo".into(), paquetes:["dependencies", "devDependencies"].iter().map(|c| p[c].as_object().map_or(0, |o| o.len())).sum(), causa:None, ..Default::default() }).unwrap_or_default()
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
        Ok(bytes) => {
            let mut plan: PlanProyecto = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            fiber_rs::plan_stack::quitar_criterios_de_instalacion(&mut plan.fases);
            Ok(Some(plan))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

pub(crate) fn completar_cargo_pendiente(repo: &Path, plan: &PlanProyecto) -> Result<Option<String>, String> {
    completar_cargo_pendiente_con_opciones(repo, plan, &OpcionesInstalacion::default())
}

fn completar_cargo_pendiente_con_opciones(
    repo: &Path, plan: &PlanProyecto, opciones: &OpcionesInstalacion,
) -> Result<Option<String>, String> {
    if fiber_rs::dependencias_stack::instalacion_en_fase() { return Ok(None); }
    let Some(cargo) = plan.proyecto_cargo() else { return Ok(None); };
    let _cerrojo = INSTALACION.lock().unwrap_or_else(|e| e.into_inner());
    if !cargo.necesita_manifiestos(repo)? { return Ok(None); }
    instalar_bajo_cerrojo(repo, plan, Some(&cargo), opciones)?;
    head_sha(repo).map(Some)
}

pub(crate) fn instalar_con_opciones(repo: &Path, plan: &PlanProyecto, opciones: &OpcionesInstalacion) -> Result<(), String> {
    if fiber_rs::dependencias_stack::instalacion_en_fase() { return Ok(()); }
    let cargo = plan.proyecto_cargo();
    let _cerrojo = INSTALACION.lock().unwrap_or_else(|e| e.into_inner());
    if cargo.is_none() && plan.dependencias.is_empty() && instalador_rs::planificar(repo)?.is_none() { return Ok(()); }
    instalar_bajo_cerrojo(repo, plan, cargo.as_ref(), opciones)
}

fn instalar_bajo_cerrojo(
    repo: &Path, plan: &PlanProyecto, cargo: Option<&instalador_rs::ProyectoCargo>, opciones: &OpcionesInstalacion,
) -> Result<(), String> {
    let omitidas = instalador_rs::dependencias_omitidas(&plan.dependencias);
    let mut estado = EstadoInstalacion {
        estado: "instalando".into(), paquetes: plan.dependencias.len() - omitidas.len(), omitidas, ..Default::default()
    };
    guardar_estado(repo, estado.clone());
    let resultado = instalar_proyecto_con_cargo(repo, &plan.dependencias, cargo, opciones);
    estado.estado = if resultado.is_ok() { "listo" } else { "fallida" }.into();
    estado.causa = resultado.as_ref().err().map(|e| format!("No se pudieron instalar las dependencias del stack: {e}"));
    guardar_estado(repo, estado.clone());
    resultado.map(|_| ()).map_err(|_| estado.causa.unwrap())
}

pub(crate) fn instalar_y_guardar(data: &Path, clave: &str, repo: &Path, plan: &PlanProyecto) -> Result<String, String> {
    instalar_y_guardar_con_opciones(data, clave, repo, plan, &OpcionesInstalacion::default())
}

fn instalar_y_guardar_con_opciones(data: &Path, clave: &str, repo: &Path, plan: &PlanProyecto, opciones: &OpcionesInstalacion) -> Result<String, String> {
    guardar_plan(data, clave, plan)?;
    let fallo = ruta_fallo(data, repo);
    let _ = std::fs::remove_file(&fallo);
    if let Err(causa) = instalar_con_opciones(repo, plan, opciones) {
        let mut estado = estado_de(None, repo.to_string_lossy().into_owned());
        estado.fases = plan.fases.iter().map(|f| f.titulo.clone()).collect();
        guardar_estado(repo, estado.clone());
        let escrito = fiber_rs::datos_locales::crear_directorio(fallo.parent().unwrap()).map_err(|e| e.to_string())
            .and_then(|()| serde_json::to_vec(&estado).map_err(|e| e.to_string()))
            .and_then(|bytes| std::fs::write(&fallo, bytes).map_err(|e| e.to_string()));
        if let Err(e) = escrito { eprintln!("No se pudo guardar el fallo de instalación: {e}"); }
        return Err(causa);
    }
    head_sha(repo)
}

#[cfg(test)]
#[path = "instalador_plan_tests.rs"]
mod tests;
