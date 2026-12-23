//! Planes ya aceptados, por pedido, repositorio, HEAD y stack.
use crate::{plan_por_partes::CoberturaPlan, recomendacion_proyecto::CapaStack};
use fiber_rs::{plan_stack::PlanProyecto, planificacion_fases::FasePrevista, safe_git::head_sha};
use std::path::{Path, PathBuf};

pub(super) fn clave_cache(prompt: &str, repo: &str, head: &str) -> String {
    use sha2::{Digest, Sha256};
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&("dependencias-v1", prompt, repo, head)).expect("tupla serializable"))
    )
}

pub(crate) fn clave_cache_con_stack(prompt: &str, repo: &str, head: &str, stack: &[CapaStack]) -> String {
    if stack.is_empty() {
        return clave_cache(prompt, repo, head);
    }
    use sha2::{Digest, Sha256};
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&("dependencias-v1", prompt, repo, head, stack)).expect("tupla serializable"))
    )
}

pub(crate) fn ruta_cache(data: &Path, key: &str) -> PathBuf {
    data.join("fases-previstas").join(format!("{key}.json"))
}

pub(super) fn leer_cache_clave(data: &Path, key: &str) -> Result<Option<Vec<FasePrevista>>, String> {
    Ok(leer_cache_entrada(data, key)?.map(|(plan, _)| plan.fases))
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum CacheFases {
    ConCobertura { plan: PlanProyecto, cobertura: CoberturaPlan },
    Simple(Vec<FasePrevista>),
    /// Método anterior de varias consultas: no dice qué puntos cubre, así que se ignora.
    PorPartes { #[serde(rename = "requisitos")] _requisitos: Vec<serde::de::IgnoredAny> },
}

type Entrada = (PlanProyecto, Option<CoberturaPlan>);

pub(super) fn leer_cache_entrada(data: &Path, key: &str) -> Result<Option<Entrada>, String> {
    leer_ruta(&ruta_cache(data, key))
}

fn leer_ruta(ruta: &Path) -> Result<Option<Entrada>, String> {
    let bytes = match std::fs::read(ruta) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    Ok(match serde_json::from_slice(&bytes).map_err(|e| e.to_string())? {
        CacheFases::ConCobertura { plan, cobertura } => Some((plan, Some(cobertura))),
        CacheFases::Simple(fases) => Some((PlanProyecto { fases, dependencias: vec![] }, None)),
        CacheFases::PorPartes { .. } => None,
    })
}

fn leer_revisado(ruta: &Path) -> Result<Option<(PlanProyecto, CoberturaPlan)>, String> {
    Ok(leer_ruta(ruta)?.and_then(|(plan, cobertura)| Some((plan, cobertura?))))
}

pub(crate) fn leer_cache_revisado(data: &Path, key: &str) -> Result<Option<(PlanProyecto, CoberturaPlan)>, String> {
    leer_revisado(&ruta_cache(data, key))
}

fn ruta_sin_instalar(data: &Path, key: &str) -> PathBuf {
    crate::instalador_plan::ruta_plan(data, key).with_extension("cobertura.json")
}

/// Plan aceptado cuya instalación no terminó: reintentar no vuelve a consultar.
pub(crate) fn leer_sin_instalar(data: &Path, key: &str) -> Result<Option<(PlanProyecto, CoberturaPlan)>, String> {
    leer_revisado(&ruta_sin_instalar(data, key))
}

pub(super) fn guardar_sin_instalar(
    data: &Path, key: &str, plan: &PlanProyecto, cobertura: &CoberturaPlan,
) -> Result<(), String> {
    escribir_revisado(&ruta_sin_instalar(data, key), plan, cobertura)
}

pub(super) fn leer_cache(data: &Path, prompt: &str, repo: &str) -> Result<Option<Vec<FasePrevista>>, String> {
    let head = head_sha(Path::new(repo)).map_err(|e| format!("Repositorio inválido o sin commits: {e}"))?;
    leer_cache_clave(data, &clave_cache(prompt, repo, &head))
}

pub(crate) fn escribir_cache(
    data: &Path, prompt: &str, repo: &str, head: &str, fases: &[FasePrevista],
) -> Result<(), String> {
    escribir_cache_clave(data, &clave_cache(prompt, repo, head), fases)
}

pub(super) fn escribir_cache_clave(data: &Path, key: &str, fases: &[FasePrevista]) -> Result<(), String> {
    let bytes = serde_json::to_vec(fases).map_err(|e| e.to_string())?;
    escribir_bytes(&ruta_cache(data, key), &bytes)
}

pub(super) fn escribir_cache_revisado(
    data: &Path, key: &str, plan: &PlanProyecto, cobertura: &CoberturaPlan,
) -> Result<(), String> {
    escribir_revisado(&ruta_cache(data, key), plan, cobertura)
}

fn escribir_revisado(ruta: &Path, plan: &PlanProyecto, cobertura: &CoberturaPlan) -> Result<(), String> {
    let bytes = serde_json::to_vec(&serde_json::json!({"plan": plan, "cobertura": cobertura})).map_err(|e| e.to_string())?;
    escribir_bytes(ruta, &bytes)
}

fn escribir_bytes(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    fiber_rs::datos_locales::crear_directorio(path.parent().unwrap()).map_err(|e| e.to_string())?;
    let temporal = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
    let resultado = fiber_rs::datos_locales::opciones_archivo().create_new(true).write(true).open(&temporal)
        .and_then(|mut archivo| archivo.write_all(bytes))
        .and_then(|()| std::fs::rename(&temporal, path));
    if resultado.is_err() { let _ = std::fs::remove_file(&temporal); }
    resultado.map_err(|e| e.to_string())
}
