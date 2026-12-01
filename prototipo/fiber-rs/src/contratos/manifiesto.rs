//! Solo lectura del commit base y validación; ningún comando se ejecuta aquí.
use serde::{Deserialize, Serialize};
use std::path::Path;
use crate::safe_git::{es_sha_git, git_seguro, git_seguro_crudo};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TipoApp { WebEstatica, WebServidor, Consola, Escritorio, Android }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Arranque { pub argv: Vec<String>, pub url: Option<String>, pub espera_segundos: u64 }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManifiestoApp {
    pub version: u32,
    pub tipo: TipoApp,
    pub preparar: Vec<Vec<String>>,
    pub arrancar: Arranque,
    pub probar: Vec<String>,
    pub protegidos: Vec<String>,
    pub red: bool,
}

fn argv_valido(argv: &[String]) -> bool {
    !argv.is_empty() && !argv[0].trim().is_empty()
        && argv.iter().all(|a| !a.chars().any(char::is_control))
}

fn url_local(url: &str) -> bool {
    if url.chars().any(|c| c.is_control() || c.is_whitespace()) { return false; }
    let Some(resto) = url.strip_prefix("http://").or_else(|| url.strip_prefix("https://")) else { return false; };
    let autoridad = resto.split(['/', '?', '#']).next().unwrap_or_default();
    if autoridad == "127.0.0.1" { return true; }
    autoridad.strip_prefix("127.0.0.1:").is_some_and(|p|
        !p.is_empty() && p.bytes().all(|c| c.is_ascii_digit()) && p.parse::<u16>().is_ok_and(|n| n > 0))
}

pub fn validar(bytes: &[u8]) -> Result<ManifiestoApp, String> {
    if bytes.len() > 16 * 1024 { return Err("APPS_MANIFIESTO: supera 16 KiB".into()); }
    let m: ManifiestoApp = serde_json::from_slice(bytes).map_err(|e| format!("APPS_MANIFIESTO: {e}"))?;
    if m.version != 1 { return Err("APPS_VERSION: se requiere version 1".into()); }
    if !argv_valido(&m.arrancar.argv) || !argv_valido(&m.probar) || m.preparar.iter().any(|a| !argv_valido(a)) {
        return Err("APPS_ARGUMENTOS: cada comando debe ser una lista de argumentos válida".into());
    }
    if m.arrancar.espera_segundos == 0 || m.arrancar.url.as_ref().is_some_and(|u| !url_local(u)) {
        return Err("APPS_ARRANQUE: espera positiva y URL local 127.0.0.1 requeridas".into());
    }
    if m.protegidos.iter().any(|p| !crate::scope_audit::ruta_relativa_valida(p.strip_suffix('/').unwrap_or(p))) {
        return Err("APPS_PROTEGIDOS: solo rutas relativas sin escapes".into());
    }
    Ok(m)
}

pub fn leer_base(repo: &Path, commit: &str) -> Result<Option<ManifiestoApp>, String> {
    if !repo.is_absolute() || !es_sha_git(commit) { return Err("APPS_BASE: repo absoluto y SHA requeridos".into()); }
    let entrada = git_seguro_crudo(repo, &["ls-tree", "-z", commit, "--", "quimera-app.json"])?;
    if entrada.is_empty() { return Ok(None); }
    let (meta, nombre) = entrada.strip_suffix('\0').and_then(|s| s.split_once('\t'))
        .ok_or("APPS_BASE: entrada Git inválida")?;
    let campos: Vec<_> = meta.split(' ').collect();
    if nombre != "quimera-app.json" || campos.len() != 3 || !matches!(campos[0], "100644" | "100755")
        || campos[1] != "blob" || !es_sha_git(campos[2]) {
        return Err("APPS_BASE: el manifiesto debe ser un archivo regular".into());
    }
    let oid = campos[2];
    let tamano = git_seguro(repo, &["cat-file", "-s", oid])?.parse::<usize>()
        .map_err(|_| "APPS_BASE: tamaño inválido")?;
    if tamano > 16 * 1024 { return Err("APPS_MANIFIESTO: supera 16 KiB".into()); }
    validar(git_seguro_crudo(repo, &["cat-file", "blob", oid])?.as_bytes()).map(Some)
}
