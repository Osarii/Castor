//! Contratos de Fase 0. Las áreas solo se comunican a través de este módulo.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub mod archivos;
pub mod manifiesto;
pub mod motor;
pub mod mcp;
mod registro;
pub use registro::{modulos, Registro};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Nivel { Bien, Revisar, Rompe }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hallazgo {
    pub origen: String,
    pub nivel: Nivel,
    pub mensaje: String,
    pub archivo: Option<String>,
    pub linea: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BloqueContexto { pub origen: String, pub titulo: String, pub texto: String }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchivoAportado { pub ruta: String, pub contenido: String }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tarea {
    pub repo: PathBuf, pub copia: PathBuf, pub base_commit: String,
    pub tarea_id: String, pub objetivo: String, pub archivos: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResultadoTarea { pub tarea_id: String, pub paso: bool, pub resumen: String, pub hallazgos: Vec<Hallazgo> }

pub trait Modulo {
    fn aportes_juntos(&self, _t: &Tarea) -> Option<(Vec<BloqueContexto>, Vec<ArchivoAportado>)> { None }
    fn contexto(&self, _t: &Tarea) -> Vec<BloqueContexto> { vec![] }
    fn comprobar(&self, _t: &Tarea) -> Vec<Hallazgo> { vec![] }
    fn al_terminar(&self, _t: &Tarea, _r: &ResultadoTarea) {}
    fn protegidos(&self, _t: &Tarea) -> Vec<String> { vec![] }
    fn archivos(&self, _t: &Tarea) -> Vec<ArchivoAportado> { vec![] }
}

pub fn veredicto(hallazgos: &[Hallazgo]) -> Nivel {
    hallazgos.iter().map(|h| h.nivel).max().unwrap_or(Nivel::Bien)
}

pub(crate) fn revisar(origen: &str, mensaje: &str) -> Hallazgo {
    Hallazgo { origen: origen.into(), nivel: Nivel::Revisar,
        mensaje: crate::secretos::redactar(mensaje), archivo: None, linea: None }
}

pub fn exigir_bien(hallazgos: &[Hallazgo]) -> Result<(), String> {
    if veredicto(hallazgos) == Nivel::Bien { return Ok(()); }
    Err(format!("MODULOS_REVISION: {}", serde_json::to_string(hallazgos).map_err(|e| e.to_string())?))
}

pub fn es_reservado(ruta: &str) -> bool {
    ruta.split('/').next().is_some_and(|p| p.eq_ignore_ascii_case(".quimera"))
}

#[cfg(test)]
mod tests;
