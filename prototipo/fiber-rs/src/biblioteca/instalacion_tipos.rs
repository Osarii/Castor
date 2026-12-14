//! Tipos, constantes y validaciones puras para la instalación de skills, agentes y comandos (L3).
use crate::biblioteca::{
    cache::sha256_hex,
    esquema::{
        validar_ruta_relativa, ArchivoElemento, ElementoCatalogo, RecomendacionSeguridad,
        RevisionSeguridad, TipoElemento,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const VERSION_INSTALADOS: u32 = 1;
pub const FUENTE_REPO_OFICIAL: &str = "davila7/claude-code-templates";

pub const MAX_ARCHIVOS_ELEMENTO: usize = 256;
pub const MAX_BYTES_ARCHIVO: usize = 256 * 1024;
pub const MAX_BYTES_ELEMENTO: usize = 4 * 1024 * 1024;
pub const MAX_INSTALADOS_PROYECTO: usize = 100;
pub const MAX_PROPUESTAS_PENDIENTES: usize = 16;
pub const TTL_PROPUESTA_SEGS: u64 = 1_800;

const MAX_PROYECTO_ID_CHARS: usize = 128;
const MAX_RUTA_RELATIVA: usize = 180;
const MAX_PROFUNDIDAD_RUTA: usize = 8;

const SEGMENTOS_RESERVADOS: &[&str] = &[".git", ".claude", ".codex", ".gemini", ".quimera"];
const EXTENSIONES_BINARIAS: &[&str] = &[
    "exe", "dll", "so", "dylib", "bin", "wasm", "zip", "tar", "gz", "tgz", "bz2", "xz", "7z",
    "rar", "png", "jpg", "jpeg", "gif", "webp", "bmp", "ico", "pdf", "mp3", "mp4", "mov", "avi",
    "wav", "ogg", "jar", "class", "pyc", "pyo", "o", "a", "lib", "dmg", "pkg", "msi", "deb",
    "rpm", "node", "app", "ttf", "otf", "woff", "woff2",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitRemoto {
    pub sha: String,
    pub fecha: Option<String>,
    pub fuente: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivoDescargado {
    pub nombre: String,
    pub ruta_repo: String,
    pub ruta_relativa: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoCambioArchivo {
    Nuevo,
    Modificado,
    SinCambios,
    Eliminado,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivoPropuesta {
    pub nombre: String,
    pub ruta_relativa: String,
    pub ruta_repo: String,
    pub sha256: String,
    pub bytes: usize,
    pub contenido: String,
    pub estado_cambio: EstadoCambioArchivo,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivoInstalado {
    pub nombre: String,
    pub ruta_relativa: String,
    pub ruta_repo: String,
    pub sha256: String,
    pub bytes: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PropuestaInstalacion {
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
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementoInstalado {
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
    pub archivos: Vec<ArchivoInstalado>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifiestoProyecto {
    pub version: u32,
    pub proyecto_id: String,
    pub proyecto_nombre: Option<String>,
    pub actualizado_en: u64,
    pub elementos: Vec<ElementoInstalado>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RespuestaInstalados {
    pub version: u32,
    pub proyecto_id: String,
    pub proyecto_nombre: Option<String>,
    pub ubicacion: String,
    pub total: usize,
    pub conteos: BTreeMap<String, usize>,
    pub elementos: Vec<ElementoInstalado>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SolicitudAprobacion {
    pub proyecto_id: String,
    pub propuesta_id: String,
    pub commit_sha: String,
    pub sha256_total: String,
    pub archivos_revisados: Vec<String>,
    #[serde(default)]
    pub acepto_precaucion: bool,
    pub aprobado: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivoLocalLeido {
    pub nombre: String,
    pub ruta_relativa: String,
    pub ruta_repo: String,
    pub sha256: String,
    pub bytes: usize,
    pub contenido: String,
    pub integro: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetalleInstalado {
    pub version: u32,
    pub proyecto_id: String,
    pub proyecto_nombre: Option<String>,
    pub ubicacion: String,
    pub elemento: ElementoInstalado,
    pub archivos: Vec<ArchivoLocalLeido>,
}

pub fn es_tipo_instalable(tipo: TipoElemento) -> bool {
    matches!(
        tipo,
        TipoElemento::Skills | TipoElemento::Agents | TipoElemento::Commands
    )
}

pub fn validar_politica_y_seguridad(
    tipo: TipoElemento,
    skillspector: Option<&RevisionSeguridad>,
) -> Result<bool, String> {
    if !es_tipo_instalable(tipo) {
        return Err(match tipo {
            TipoElemento::Mcps | TipoElemento::Plugins => {
                "BIBLIOTECA_POLITICA: los MCPs y plugins requieren aprobación reforzada (L5) y no se instalan como archivos de texto.".into()
            }
            _ => {
                "BIBLIOTECA_POLITICA: este tipo de elemento es solo de lectura y no se instala en Quimera.".into()
            }
        });
    }
    if let Some(rev) = skillspector {
        match rev.recommendation {
            RecomendacionSeguridad::DoNotInstall => {
                return Err(
                    "BIBLIOTECA_BLOQUEADO: Skillspector marcó este elemento como DO_NOT_INSTALL; Quimera bloquea su instalación."
                        .into(),
                );
            }
            RecomendacionSeguridad::Caution => return Ok(true),
            RecomendacionSeguridad::Safe => return Ok(false),
        }
    }
    Ok(false)
}

/// Destino de las skills instaladas para todo Quimera: cada proyecto las recibe además de las suyas.
pub const PROYECTO_EQUIPO: &str = "equipo";

pub fn validar_proyecto_id(proyecto_id: &str) -> Result<String, String> {
    let limpio = proyecto_id.trim();
    if limpio.is_empty() || limpio.chars().count() > MAX_PROYECTO_ID_CHARS {
        return Err("BIBLIOTECA_PROYECTO: identificador de proyecto vacío o demasiado largo.".into());
    }
    if limpio == "."
        || limpio == ".."
        || limpio.starts_with('.')
        || limpio.starts_with('~')
        || limpio.contains(['/', '\\', '\0', ':', '*', '?', '"', '<', '>', '|'])
        || limpio.contains("..")
        || limpio.chars().any(char::is_control)
    {
        return Err("BIBLIOTECA_PROYECTO: identificador de proyecto con caracteres no permitidos.".into());
    }
    if !limpio
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return Err("BIBLIOTECA_PROYECTO: identificador de proyecto fuera de formato seguro.".into());
    }
    Ok(limpio.to_string())
}

pub fn validar_commit_sha(sha: &str) -> Result<String, String> {
    let limpio = sha.trim();
    if limpio.len() != 40 || !limpio.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("BIBLIOTECA_COMMIT: el commit fijado debe ser un SHA hexadecimal de 40 caracteres.".into());
    }
    Ok(limpio.to_ascii_lowercase())
}

pub fn validar_sha256_hex(valor: &str) -> Result<String, String> {
    let limpio = valor.trim();
    if limpio.len() != 64 || !limpio.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("BIBLIOTECA_INTEGRIDAD: huella SHA-256 inválida.".into());
    }
    Ok(limpio.to_ascii_lowercase())
}

pub fn validar_propuesta_id(valor: &str) -> Result<String, String> {
    let limpio = valor.trim();
    if limpio.len() < 8
        || limpio.len() > 64
        || !limpio
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err("BIBLIOTECA_PROPUESTA: identificador de propuesta inválido.".into());
    }
    Ok(limpio.to_string())
}

pub fn parsear_commit_github(bytes: &[u8], fuente: &str) -> Result<CommitRemoto, String> {
    let valor: Value = serde_json::from_slice(bytes)
        .map_err(|_| "BIBLIOTECA_COMMIT: la respuesta del commit de GitHub no es JSON válido.".to_string())?;
    let obj = valor
        .as_object()
        .ok_or("BIBLIOTECA_COMMIT: la respuesta del commit de GitHub debe ser un objeto.")?;
    let sha_crudo = obj
        .get("sha")
        .and_then(Value::as_str)
        .ok_or("BIBLIOTECA_COMMIT: falta el campo 'sha' en la respuesta de GitHub.")?;
    let sha = validar_commit_sha(sha_crudo)?;
    let fecha = obj
        .get("commit")
        .and_then(|c| c.get("committer").or_else(|| c.get("author")))
        .and_then(|a| a.get("date"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 40 && !s.chars().any(char::is_control))
        .map(str::to_owned);
    Ok(CommitRemoto {
        sha,
        fecha,
        fuente: fuente.trim().chars().take(240).collect(),
    })
}

pub fn validar_ruta_instalacion(ruta: &str) -> Result<String, String> {
    let limpia = validar_ruta_relativa(ruta)?;
    if limpia.len() > MAX_RUTA_RELATIVA {
        return Err("BIBLIOTECA_RUTA: la ruta relativa supera el largo máximo permitido.".into());
    }
    if !crate::scope_audit::ruta_relativa_valida(&limpia) {
        return Err("BIBLIOTECA_RUTA: la ruta relativa contiene segmentos o nombres no seguros.".into());
    }
    let segmentos: Vec<&str> = limpia.split('/').collect();
    if segmentos.is_empty() || segmentos.len() > MAX_PROFUNDIDAD_RUTA {
        return Err("BIBLIOTECA_RUTA: la ruta supera la profundidad máxima permitida.".into());
    }
    if segmentos[0].starts_with('.') {
        return Err("BIBLIOTECA_RUTA: no se permiten rutas ocultas en la raíz de instalación.".into());
    }
    for seg in &segmentos {
        if SEGMENTOS_RESERVADOS
            .iter()
            .any(|res| seg.eq_ignore_ascii_case(res))
        {
            return Err("BIBLIOTECA_RUTA: la ruta contiene un segmento reservado del sistema.".into());
        }
    }
    if let Some(ext) = segmentos
        .last()
        .and_then(|archivo| archivo.rsplit_once('.'))
        .map(|(_, e)| e.to_ascii_lowercase())
    {
        if EXTENSIONES_BINARIAS.contains(&ext.as_str()) {
            return Err(format!(
                "BIBLIOTECA_SOLO_TEXTO: la extensión '.{ext}' no corresponde a un archivo de texto permitido."
            ));
        }
    }
    Ok(limpia)
}

pub fn validar_contenido_texto(ruta_relativa: &str, bytes: &[u8]) -> Result<String, String> {
    let _ = validar_ruta_instalacion(ruta_relativa)?;
    if bytes.len() > MAX_BYTES_ARCHIVO {
        return Err(format!(
            "BIBLIOTECA_LIMITE: el archivo '{ruta_relativa}' supera el límite de {} KiB.",
            MAX_BYTES_ARCHIVO / 1024
        ));
    }
    if bytes.contains(&0) {
        return Err(format!(
            "BIBLIOTECA_SOLO_TEXTO: el archivo '{ruta_relativa}' contiene bytes nulos (no es texto)."
        ));
    }
    let texto = std::str::from_utf8(bytes).map_err(|_| {
        format!("BIBLIOTECA_SOLO_TEXTO: el archivo '{ruta_relativa}' no es texto UTF-8 válido.")
    })?;
    if texto
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
    {
        return Err(format!(
            "BIBLIOTECA_SOLO_TEXTO: el archivo '{ruta_relativa}' contiene caracteres de control no permitidos."
        ));
    }
    Ok(texto.to_string())
}

pub fn ruta_relativa_desde_archivo(
    elemento: &ElementoCatalogo,
    archivo: &ArchivoElemento,
) -> Result<String, String> {
    let prefijo_tipo = format!("cli-tool/components/{}/", elemento.tipo.clave());
    let prefijo_elemento = if elemento.path.starts_with("cli-tool/components/") {
        format!("{}/", elemento.path)
    } else {
        format!("{prefijo_tipo}{}/", elemento.path)
    };
    let candidata = if archivo.principal {
        archivo.nombre.clone()
    } else if let Some(resto) = archivo.ruta_repo.strip_prefix(&prefijo_elemento) {
        resto.to_string()
    } else {
        archivo.nombre.clone()
    };
    validar_ruta_instalacion(&candidata)
}

pub fn calcular_sha256_conjunto(
    commit_sha: &str,
    archivos: &[(String, String, usize)],
) -> String {
    let mut ordenados = archivos.to_vec();
    ordenados.sort_by(|a, b| a.0.cmp(&b.0));
    let mut base = format!("v{VERSION_INSTALADOS}\ncommit:{commit_sha}\n");
    for (ruta, hash, bytes) in ordenados {
        base.push_str(&format!("{ruta}\t{hash}\t{bytes}\n"));
    }
    sha256_hex(base.as_bytes())
}
