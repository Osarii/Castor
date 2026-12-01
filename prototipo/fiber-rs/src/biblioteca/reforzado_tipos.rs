//! Tipos, constantes y validaciones puras para MCPs y plugins con aprobación reforzada (L5).
use crate::biblioteca::esquema::{RecomendacionSeguridad, RevisionSeguridad, TipoElemento};
use crate::biblioteca::instalacion_tipos::{
    ArchivoInstalado, ArchivoLocalLeido, ArchivoPropuesta,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const VERSION_REFORZADOS: u32 = 1;
pub const CONFIRMACION_ACTIVAR: &str = "ACTIVAR";
pub const MAX_SERVIDORES_MCP_ELEMENTO: usize = 16;
pub const MAX_ARGS_SERVIDOR_MCP: usize = 64;
pub const MAX_REFORZADOS_PROYECTO: usize = 40;
pub const MAX_CONEXIONES_ANALISIS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransporteMcp {
    Stdio,
    Http,
    Sse,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServidorMcpAnalizado {
    pub nombre: String,
    pub archivo_origen: String,
    pub transporte: TransporteMcp,
    pub comando: Option<String>,
    pub args: Vec<String>,
    pub url: Option<String>,
    pub hosts_conectados: Vec<String>,
    pub variables_entorno: Vec<String>,
    pub cabeceras: Vec<String>,
    pub riesgos: Vec<String>,
    pub permitido_activar: bool,
    pub motivo_bloqueo: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EjecucionDetectada {
    pub servidor: String,
    pub comando: String,
    pub args: Vec<String>,
    pub archivo_origen: String,
    pub aviso: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConexionDetectada {
    pub destino: String,
    pub protocolo: String,
    pub motivo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponenteBloqueado {
    pub categoria: String,
    pub detalle: String,
    pub motivo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompatibilidadAgenteReforzado {
    pub id: String,
    pub nombre: String,
    pub estado: String,
    pub aplica_mcp: bool,
    pub aplica_guias_texto: bool,
    pub motivo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalisisReforzado {
    pub servidores_mcp: Vec<ServidorMcpAnalizado>,
    pub ejecuciones: Vec<EjecucionDetectada>,
    pub conexiones: Vec<ConexionDetectada>,
    pub variables_entorno: Vec<String>,
    pub componentes_bloqueados: Vec<ComponenteBloqueado>,
    pub archivos_bloqueados: Vec<String>,
    pub archivos_guias_seguras: Vec<String>,
    pub tiene_contenido_activable: bool,
    pub motivo_no_activable: Option<String>,
    pub compatibilidad_agentes: Vec<CompatibilidadAgenteReforzado>,
    pub avisos: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PropuestaReforzada {
    pub version: u32,
    pub propuesta_id: String,
    pub proyecto_id: String,
    pub proyecto_nombre: Option<String>,
    pub elemento_id: String,
    pub tipo: TipoElemento,
    pub name: String,
    pub path: String,
    pub category: String,
    pub description: String,
    pub author: Option<String>,
    pub repo: Option<String>,
    pub version_elemento: Option<String>,
    pub license: Option<String>,
    pub skillspector: Option<RevisionSeguridad>,
    pub requiere_confirmar_precaucion: bool,
    pub fuente_repo: String,
    pub commit_sha: String,
    pub commit_fecha: Option<String>,
    pub sha256_total: String,
    pub bytes_totales: usize,
    pub creada_en: u64,
    pub es_actualizacion: bool,
    pub hay_cambios: bool,
    pub commit_anterior: Option<String>,
    pub sha256_anterior: Option<String>,
    pub archivos: Vec<ArchivoPropuesta>,
    pub archivos_eliminados: Vec<String>,
    pub analisis: AnalisisReforzado,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementoReforzado {
    pub id: String,
    pub tipo: TipoElemento,
    pub name: String,
    pub path: String,
    pub category: String,
    pub description: String,
    pub author: Option<String>,
    pub repo: Option<String>,
    pub version: Option<String>,
    pub license: Option<String>,
    pub skillspector: Option<RevisionSeguridad>,
    pub fuente_repo: String,
    pub commit_sha: String,
    pub commit_fecha: Option<String>,
    pub sha256_total: String,
    pub bytes_totales: usize,
    pub instalado_en: u64,
    pub actualizado_en: u64,
    /// Siempre `false` al instalar o actualizar; requiere segunda confirmación para pasar a `true`.
    pub activo: bool,
    pub doble_confirmacion: bool,
    pub activado_en: Option<u64>,
    pub archivos: Vec<ArchivoInstalado>,
    pub analisis: AnalisisReforzado,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifiestoReforzados {
    pub version: u32,
    pub proyecto_id: String,
    pub proyecto_nombre: Option<String>,
    pub actualizado_en: u64,
    pub elementos: Vec<ElementoReforzado>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RespuestaReforzados {
    pub version: u32,
    pub proyecto_id: String,
    pub proyecto_nombre: Option<String>,
    pub ubicacion: String,
    pub total: usize,
    pub total_activos: usize,
    pub conteos: BTreeMap<String, usize>,
    pub compatibilidad_agentes: Vec<CompatibilidadAgenteReforzado>,
    pub elementos: Vec<ElementoReforzado>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetalleReforzado {
    pub version: u32,
    pub proyecto_id: String,
    pub proyecto_nombre: Option<String>,
    pub ubicacion: String,
    pub elemento: ElementoReforzado,
    pub archivos: Vec<ArchivoLocalLeido>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SolicitudAprobacionReforzada {
    pub proyecto_id: String,
    pub propuesta_id: String,
    pub commit_sha: String,
    pub sha256_total: String,
    pub archivos_revisados: Vec<String>,
    #[serde(default)]
    pub acepto_precaucion: bool,
    #[serde(default)]
    pub acepto_riesgos_ejecucion_red: bool,
    pub aprobado: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SolicitudActivacionReforzada {
    pub proyecto_id: String,
    pub id: String,
    pub commit_sha: String,
    pub sha256_total: String,
    pub primera_confirmacion: bool,
    pub segunda_confirmacion: bool,
    pub confirmacion_texto: String,
}

pub fn es_tipo_reforzado(tipo: TipoElemento) -> bool {
    matches!(tipo, TipoElemento::Mcps | TipoElemento::Plugins)
}

pub fn validar_politica_reforzada(
    tipo: TipoElemento,
    skillspector: Option<&RevisionSeguridad>,
) -> Result<bool, String> {
    if !es_tipo_reforzado(tipo) {
        return Err(match tipo {
            TipoElemento::Hooks | TipoElemento::Settings | TipoElemento::Mods => {
                "BIBLIOTECA_POLITICA: Quimera nunca activa ni instala hooks, ajustes ni mods."
                    .into()
            }
            TipoElemento::Skills | TipoElemento::Agents | TipoElemento::Commands => {
                "BIBLIOTECA_POLITICA: skills, agentes y comandos se instalan mediante la revisión estándar de texto."
                    .into()
            }
            _ => {
                "BIBLIOTECA_POLITICA: este tipo de elemento es solo de lectura y no se instala en Quimera."
                    .into()
            }
        });
    }
    if let Some(rev) = skillspector {
        match rev.recommendation {
            RecomendacionSeguridad::DoNotInstall => {
                return Err(
                    "BIBLIOTECA_BLOQUEADO: Skillspector marcó este elemento como DO_NOT_INSTALL; Quimera bloquea su instalación y activación."
                        .into(),
                );
            }
            RecomendacionSeguridad::Caution => return Ok(true),
            RecomendacionSeguridad::Safe => return Ok(false),
        }
    }
    Ok(false)
}
