//! Lectura y escritura de evidencia por corrida (`evidence/<run_id>.json`).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

pub fn es_basura_del_sistema(ruta: &str) -> bool {
    crate::contratos::es_reservado(ruta)
        || crate::dependencias_stack::es_cache(ruta)
        || ruta.split('/').any(|parte| parte == "node_modules")
        || Path::new(ruta).file_name().is_some_and(|nombre| nombre == ".DS_Store")
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReciboInvocacion {
    pub agent: String,
    pub role: String,
    pub executable: String,
    pub exit_code: i32,
    pub termination: String,
    /// Inicio y fin de la invocación, en milisegundos desde que empezó la corrida (evidencia nueva).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uso: Option<crate::provider_usage::UsoProveedor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modelo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fecha_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub costo_api: Option<crate::api_costos::CostoApi>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rtk_tokens_ahorrados: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contexto_codex: Option<crate::chat_nuevo::Medicion>,
}

/// Invocación que está corriendo en este momento.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InvocacionActiva {
    pub agent: String,
    pub role: String,
    pub start_ms: u64,
}

/// Estado en vivo de una corrida, compartido entre el proveedor que ejecuta y quien lo consulta.
#[derive(Clone)]
pub struct VivoCorrida {
    pub t0: std::time::Instant,
    pub recibos: std::sync::Arc<std::sync::Mutex<Vec<ReciboInvocacion>>>,
    pub activa: std::sync::Arc<std::sync::Mutex<Option<InvocacionActiva>>>,
}

impl VivoCorrida {
    pub fn nuevo() -> Self {
        Self { t0: std::time::Instant::now(), recibos: Default::default(), activa: Default::default() }
    }

    pub fn instantanea(&self) -> Value {
        serde_json::json!({
            "elapsed_ms": self.t0.elapsed().as_millis() as u64,
            "receipts": self.recibos.lock().map(|g| g.clone()).unwrap_or_default(),
            "active": self.activa.lock().ok().and_then(|g| g.clone()),
        })
    }
}

impl Default for VivoCorrida {
    fn default() -> Self { Self::nuevo() }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiffArchivo {
    pub path: String,
    pub added_lines: u64,
    pub removed_lines: u64,
    pub patch: String,
    pub truncated: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub resumen: bool,
}

struct ArchivoEnDiff<'a> {
    ruta: &'a str,
    agregadas: u64,
    eliminadas: u64,
    binario: bool,
    resumen: Option<(u64, String)>,
    forzar_texto: bool,
}

mod lockfiles;
mod snapshot;
pub use snapshot::SnapshotAuditoria;

pub(crate) fn archivo_generado(ruta: &str) -> bool {
    let (dir, nombre) = ruta.rsplit_once('/').unwrap_or(("", ruta));
    lockfiles::es_lockfile(nombre)
        || nombre.to_ascii_lowercase().ends_with(".min.js")
        || dir.split('/').any(|parte| matches!(parte, "dist" | "build" | "node_modules" | ".serena"))
        || nombre.rsplit_once('.').is_some_and(|(_, ext)| matches!(
            ext.to_ascii_lowercase().as_str(),
            "svg" | "png" | "jpg" | "jpeg" | "gif" | "webp" | "avif" | "ico" | "bmp" | "tif" | "tiff"
                | "heic" | "heif" | "jxl" | "apng" | "icns" | "psd"
                | "woff" | "woff2" | "ttf" | "otf" | "eot" | "ttc"
                // Audio y video: recursos binarios que una app empaqueta tal cual.
                | "mp3" | "m4a" | "aac" | "wav" | "ogg" | "oga" | "opus" | "flac" | "aiff" | "aif"
                | "mp4" | "m4v" | "mov" | "webm" | "mkv"
        ))
}

// Para un borrado se describe el blob eliminado. Para los demás cambios se describe el candidato.
fn blob_resumido(repo: &Path, base: &str, ruta: &str) -> Result<(u64, String), String> {
    use crate::safe_git::git_seguro;
    let archivo = crate::scope_audit::ruta_segura(repo, ruta)?;
    match std::fs::metadata(archivo) {
        Ok(meta) if meta.is_file() => Ok((meta.len(), git_seguro(repo, &["hash-object", "--no-filters", "--", ruta])?)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let objeto = format!("{base}:{ruta}");
            let bytes = git_seguro(repo, &["cat-file", "-s", &objeto])?
                .parse().map_err(|_| "Tamaño de blob inválido")?;
            Ok((bytes, git_seguro(repo, &["rev-parse", "--verify", &objeto])?))
        }
        Ok(_) => Err(format!("No es un archivo regular: {ruta}")),
        Err(e) => Err(format!("No se pudo leer {ruta}: {e}")),
    }
}

// Un atributo -diff puede marcar código de texto como binario. Comprueba el contenido,
// con la misma muestra de 8 KiB que usa Git, antes de omitir ese parche.
fn contiene_blob_binario(repo: &Path, base: &str, ruta: &str) -> Result<bool, String> {
    use crate::safe_git::{git_seguro, git_seguro_bytes_con_indice};
    use std::io::Read;
    let archivo = crate::scope_audit::ruta_segura(repo, ruta)?;
    match std::fs::File::open(archivo) {
        Ok(f) => {
            let mut muestra = Vec::new();
            f.take(8 * 1024).read_to_end(&mut muestra).map_err(|e| e.to_string())?;
            if muestra.contains(&0) { return Ok(true); }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.to_string()),
    }
    if git_seguro(repo, &["--literal-pathspecs", "ls-tree", base, "--", ruta])?.is_empty() {
        return Ok(false);
    }
    let previo = git_seguro_bytes_con_indice(repo, &["cat-file", "blob", &format!("{base}:{ruta}")], None)?;
    Ok(previo[..previo.len().min(8 * 1024)].contains(&0))
}

fn separar_parches_git(salida: &str) -> std::collections::HashMap<String, String> {
    let mut mapa = std::collections::HashMap::new();
    let mut inicio: Option<usize> = None;
    let mut offset = 0;
    for linea in salida.split_inclusive('\n') {
        if linea.starts_with("diff --git ") {
            if let Some(prev) = inicio {
                registrar_parche(&mut mapa, &salida[prev..offset]);
            }
            inicio = Some(offset);
        }
        offset += linea.len();
    }
    if let Some(prev) = inicio {
        registrar_parche(&mut mapa, &salida[prev..]);
    }
    mapa
}

fn registrar_parche(mapa: &mut std::collections::HashMap<String, String>, bloque: &str) {
    let cabecera = bloque.lines().next().unwrap_or_default();
    let Some(resto) = cabecera.strip_prefix("diff --git ") else { return; };
    if resto.len() >= 5 && (resto.len() - 5) % 2 == 0 {
        let mitad = (resto.len() - 5) / 2;
        if resto.starts_with("a/")
            && resto.as_bytes().get(2 + mitad..5 + mitad) == Some(b" b/")
            && &resto[2..2 + mitad] == &resto[5 + mitad..]
        {
            mapa.insert(resto[2..2 + mitad].to_string(), bloque.to_string());
        }
    }
}

/// Mantiene el índice y los objetos que Git genere fuera del repositorio leído.
struct GitDeEvidencia {
    directorio: PathBuf,
    indice: PathBuf,
}

impl Drop for GitDeEvidencia {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.directorio); }
}

impl GitDeEvidencia {
    fn nuevo(repo: &Path) -> Result<Self, String> {
        let git = crate::safe_git::git_seguro;
        let objetos = PathBuf::from(git(repo, &["rev-parse", "--git-path", "objects"])?);
        let objetos = if objetos.is_absolute() { objetos } else { repo.join(objetos) };
        let objetos = objetos.canonicalize().map_err(|e| e.to_string())?;
        let directorio = std::env::temp_dir().join(format!("fiber-git-evidencia-{}", Uuid::new_v4()));
        let copia = Self { indice: directorio.join("index"), directorio };
        crate::datos_locales::crear_directorio(&copia.directorio).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(copia.directorio.join("info")).map_err(|e| e.to_string())?;
        std::fs::write(copia.directorio.join("info/alternates"), format!("{}\n", objetos.display()))
            .map_err(|e| e.to_string())?;
        Ok(copia)
    }

    fn comando(&self, repo: &Path, args: &[&str]) -> std::process::Command {
        let mut cmd = crate::safe_git::comando_git_local(repo);
        cmd.env("GIT_INDEX_FILE", &self.indice).env("GIT_OBJECT_DIRECTORY", &self.directorio).args(args);
        cmd
    }

    fn git(&self, repo: &Path, args: &[&str]) -> Result<String, String> {
        let salida = self.comando(repo, args).output().map_err(|e| e.to_string())?;
        if !salida.status.success() {
            return Err(format!("Git no pudo leer el candidato: {}", String::from_utf8_lossy(&salida.stderr)));
        }
        Ok(String::from_utf8_lossy(&salida.stdout).into_owned())
    }
}

fn diff_fase_filtrado(repo: &Path, base: &str, autorizados: Option<&[String]>) -> Result<Vec<DiffArchivo>, String> {
    diff_fase_ignorando(repo, base, autorizados, &[])
}

fn diff_fase_ignorando(repo: &Path, base: &str, autorizados: Option<&[String]>, ignorados: &[String]) -> Result<Vec<DiffArchivo>, String> {
    diff_fase_completo(repo, base, autorizados, ignorados, false)
}

pub(crate) fn diff_checkpoint(repo: &Path, base: &str, archivos: &[String]) -> Result<Vec<DiffArchivo>, String> {
    diff_fase_completo(repo, base, Some(archivos), &[], true)
}

fn diff_fase_completo(repo: &Path, base: &str, autorizados: Option<&[String]>, ignorados: &[String], completo: bool) -> Result<Vec<DiffArchivo>, String> {
    use crate::safe_git::{es_sha_git, git_seguro};
    if !es_sha_git(base) { return Err("Base Git inválida".into()); }
    let git_dir = git_seguro(repo, &["rev-parse", "--git-path", "index"])?;
    let indice_real = if Path::new(&git_dir).is_absolute() { PathBuf::from(git_dir) } else { repo.join(git_dir) };
    let temporal = GitDeEvidencia::nuevo(repo)?;
    if indice_real.exists() { std::fs::copy(&indice_real, &temporal.indice).map_err(|e| format!("No se pudo copiar el índice Git: {e}"))?; }
    let git = |args: &[&str]| temporal.git(repo, args);
    let sin_seguir = git(&["ls-files", "--others", "--exclude-standard", "-z"])?;
    let nuevos: Vec<&str> = sin_seguir
        .split_terminator('\0')
        .filter(|path| !ignorados.iter().any(|ignorado| ignorado == path))
        .filter(|path| !es_basura_del_sistema(path) && autorizados.map_or(true, |a| crate::scope_audit::ruta_autorizada(path, a)))
        .collect();
    for bloque in nuevos.chunks(200) {
        let mut args = Vec::with_capacity(bloque.len() + 4);
        args.extend(["--literal-pathspecs", "add", "-N", "--"]);
        args.extend(bloque.iter().copied());
        git(&args)?;
    }
    let stats = git(&["diff", "--no-renames", "--no-ext-diff", "--no-textconv", "--numstat", "-z", base, "--"])?;
    let mut filas = Vec::new();
    for row in stats.split_terminator('\0') {
        let mut parts = row.splitn(3, '\t');
        let added = parts.next().unwrap_or_default();
        let removed = parts.next().unwrap_or_default();
        let path = parts.next().ok_or("Diff Git inválido")?;
        if path.is_empty() { return Err("Ruta de diff vacía".into()); }
        if ignorados.iter().any(|ignorado| ignorado == path) || es_basura_del_sistema(path) || !autorizados.map_or(true, |a| crate::scope_audit::ruta_autorizada(path, a)) { continue; }
        let marcado_binario = added == "-" && removed == "-";
        let generado = archivo_generado(path);
        let binario = marcado_binario && (generado || contiene_blob_binario(repo, base, path)?);
        let forzar_texto = marcado_binario && !binario;
        let resumen = if !completo && (binario || generado) {
            Some(blob_resumido(repo, base, path)?)
        } else {
            None
        };
        filas.push(ArchivoEnDiff {
            ruta: path,
            agregadas: added.parse().unwrap_or(0),
            eliminadas: removed.parse().unwrap_or(0),
            binario,
            resumen,
            forzar_texto,
        });
    }
    if autorizados.is_some() {
        crate::secretos::revisar_archivos(repo, &filas.iter().map(|fila| fila.ruta.to_owned()).collect::<Vec<_>>())?;
    }
    let mut diffs = Vec::with_capacity(filas.len());
    for bloque in filas.chunks(200) {
        let opciones = ["--literal-pathspecs", "-c", "core.quotePath=false", "diff", "--no-renames", "--no-ext-diff", "--no-textconv", "--no-color", "--unified=3", "--binary"];
        let mut args = opciones.to_vec();
        args.extend([base, "--"]);
        args.extend(bloque.iter().filter(|fila| fila.resumen.is_none() && !fila.forzar_texto).map(|fila| fila.ruta));
        let mut parches = if args.len() == opciones.len() + 2 {
            Default::default()
        } else {
            separar_parches_git(&git(&args)?)
        };
        for fila in bloque {
            let path = fila.ruta;
            let crudo = match &fila.resumen {
                Some((bytes, hash)) => {
                    let (mas, menos) = if fila.binario { ("?".into(), "?".into()) }
                        else { (fila.agregadas.to_string(), fila.eliminadas.to_string()) };
                    let paquetes = lockfiles::cambios(repo, base, path)?;
                    format!("{path} | +{mas} / −{menos} | {bytes} bytes | blob Git {hash} | no revisado línea por línea{paquetes}")
                }
                None => match parches.remove(path) {
                    Some(p) => p,
                    None => {
                        let mut args = opciones.to_vec();
                        if fila.forzar_texto { args.push("--text"); }
                        args.extend([base, "--", path]);
                        git(&args)?
                    }
                },
            };
            if crudo.is_empty() { return Err(format!("Diff Git vacío para {path}")); }
            let (added_lines, removed_lines) = if fila.forzar_texto {
                crudo.lines().skip_while(|l| !l.starts_with("@@ ")).fold((0, 0), |(mas, menos), l| {
                    (mas + u64::from(l.starts_with('+')), menos + u64::from(l.starts_with('-')))
                })
            } else {
                (fila.agregadas, fila.eliminadas)
            };
            // Redactar antes de truncar: un corte no debe dejar media clave.
            let patch = if completo { crudo } else { crate::secretos::redactar(&crudo) };
            let limit = if autorizados.is_some() || fila.resumen.is_some() { patch.len() } else { 32 * 1024 };
            let truncated = patch.len() > limit;
            let mut cut = patch.len().min(limit);
            // Preserve UTF-8 boundaries on the declared Rust 1.90 toolchain.
            while !patch.is_char_boundary(cut) { cut -= 1; }
            diffs.push(DiffArchivo {
                path: crate::secretos::redactar(path),
                added_lines,
                removed_lines,
                patch: patch[..cut].into(),
                truncated,
                resumen: fila.resumen.is_some(),
            });
        }
    }
    Ok(diffs)
}

/// Compara el candidato de la misión con su commit inicial; los archivos nuevos
/// se marcan intent-to-add para que aparezcan en el diff sin crear un commit.
pub fn diff_fase(repo: &Path, base: &str) -> Result<Vec<DiffArchivo>, String> {
    diff_fase_filtrado(repo, base, None)
}

/// Parches completos para el auditor, con resúmenes de archivos no revisados línea por línea.
pub fn diff_fase_autorizado(repo: &Path, base: &str, autorizados: &[String]) -> Result<Vec<DiffArchivo>, String> {
    diff_fase_filtrado(repo, base, Some(autorizados))
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EvidenciaCorrida {
    #[serde(default)]
    pub file_diffs: Vec<DiffArchivo>,
    #[serde(default)]
    pub before_capture_id: Option<String>,
    #[serde(default)]
    pub after_capture_id: Option<String>,
    pub run_id: String,
    pub project_id: String,
    pub mode: String,
    pub status: String,
    pub objective: String,
    pub changed_files: Vec<String>,
    pub provider_invocations: u32,
    pub receipts: Vec<ReciboInvocacion>,
    #[serde(default)]
    pub audit_verdict: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub extra: Value,
}

impl EvidenciaCorrida {
    /// La instalación autorizada registra las rutas exactas que puede añadir al alcance.
    pub fn alcance_con_instalacion(&self, autorizados: &[String]) -> Vec<String> {
        let mut alcance = autorizados.to_vec();
        if let Some(archivos) = self.extra.get("archivos_instalacion").and_then(Value::as_array) {
            for ruta in archivos.iter().filter_map(Value::as_str) {
                if !alcance.iter().any(|a| a == ruta) {
                    alcance.push(ruta.to_owned());
                }
            }
        }
        alcance
    }
}

pub fn ruta_evidencia(data_dir: &Path, run_id: &str) -> PathBuf {
    data_dir.join("evidence").join(format!("{run_id}.json"))
}

pub fn guardar_evidencia(data_dir: &Path, ev: &EvidenciaCorrida) -> Result<PathBuf, String> {
    let ruta = ruta_evidencia(data_dir, &ev.run_id);
    if let Some(padre) = ruta.parent() {
        crate::datos_locales::crear_directorio(padre)
            .map_err(|e| format!("EVIDENCE_MKDIR: no se pudo crear carpeta de evidencia: {e}"))?;
    }
    let mut seguro = serde_json::to_value(ev).map_err(|e| format!("EVIDENCE_SERIALIZE: {e}"))?;
    crate::secretos::redactar_json(&mut seguro);
    let json = serde_json::to_string_pretty(&seguro)
        .map_err(|e| format!("EVIDENCE_SERIALIZE: {e}"))?;
    crate::objetivos_store::JsonObjetivosStore::escribir_atomico(&ruta, json.as_bytes())
        .map_err(|e| format!("EVIDENCE_WRITE: no se pudo escribir evidencia: {e}"))?;
    Ok(ruta)
}

pub fn leer_evidencia(data_dir: &Path, run_id: &str) -> Result<EvidenciaCorrida, String> {
    let ruta = ruta_evidencia(data_dir, run_id);
    let texto = std::fs::read_to_string(&ruta)
        .map_err(|e| format!("EVIDENCE_READ: no se pudo leer evidencia: {e}"))?;
    serde_json::from_str(&texto).map_err(|e| format!("EVIDENCE_PARSE: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn diff_real_y_limite_con_repo_temporal() {
        let dir = std::env::temp_dir().join(format!("fiber-diff-{}", Uuid::new_v4()));
        let base = crate::safe_git::inicializar_repo_desechable(&dir).unwrap();
        std::fs::write(dir.join("nuevo.txt"), "uno\ndos\n").unwrap();
        let indice = dir.join(".git/index");
        let antes = std::fs::read(&indice).unwrap();
        let diff = diff_fase(&dir, &base).unwrap();
        assert_eq!(std::fs::read(&indice).unwrap(), antes);
        assert_eq!(diff[0].path, "nuevo.txt");
        assert_eq!((diff[0].added_lines, diff[0].removed_lines), (2, 0));
        assert!(diff[0].patch.contains("+uno"));
        std::fs::write(dir.join("nuevo.txt"), "x\n".repeat(12000)).unwrap();
        let grande = diff_fase(&dir, &base).unwrap();
        assert!(grande[0].truncated);
        assert!(grande[0].patch.len() <= 32 * 1024);
        for offset in 0..4 {
            let unicode = format!("{}{}", " ".repeat(offset), "🦫\n".repeat(12000));
            std::fs::write(dir.join("nuevo.txt"), unicode).unwrap();
            let diff = diff_fase(&dir, &base).unwrap();
            assert!(diff[0].truncated);
            assert!((32 * 1024 - 3..=32 * 1024).contains(&diff[0].patch.len()));
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn diff_autorizado_incluye_untracked_y_no_expone_otro_archivo() {
        let dir = std::env::temp_dir().join(format!("fiber-diff-scope-{}", Uuid::new_v4()));
        let base = crate::safe_git::inicializar_repo_desechable(&dir).unwrap();
        std::fs::create_dir_all(dir.join("tests")).unwrap();
        std::fs::write(dir.join("tests/nuevo.py"), "assert True\n").unwrap();
        std::fs::write(dir.join("privado.txt"), "secreto\n").unwrap();
        let indice = std::fs::read(dir.join(".git/index")).unwrap();
        let scope = vec!["tests/**".into()];
        let diff = diff_fase_autorizado(&dir, &base, &scope).unwrap();
        assert_eq!(diff.len(), 1);
        assert_eq!(diff[0].path, "tests/nuevo.py");
        assert!(diff[0].patch.contains("assert True"));
        assert_eq!(std::fs::read(dir.join(".git/index")).unwrap(), indice);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn el_audio_y_el_video_cuentan_como_recursos_binarios() {
        for ruta in ["libros/noches-blancas/01.m4a", "audio/tema.MP3", "videos/intro.mp4", "sonidos/clic.wav"] {
            assert!(archivo_generado(ruta), "{ruta}");
        }
        assert!(!archivo_generado("src/audio.rs"));
    }

    #[test]
    fn resume_generados_binarios_y_svg_grande_y_preserva_codigo_marcado_binario() {
    if crate::dependencias_stack::probar_compatibilidad() { return; }
        let dir = std::env::temp_dir().join(format!("fiber-diff-resumen-{}", Uuid::new_v4()));
        crate::safe_git::inicializar_repo_desechable(&dir).unwrap();
        let git = |args: &[&str]| crate::safe_git::git_seguro(&dir, args).unwrap();
        std::fs::write(dir.join(".gitattributes"), "*.rs -diff\n").unwrap();
        std::fs::write(dir.join("Cargo.lock"), "paquete eliminado\n").unwrap();
        git(&["add", "--", ".gitattributes", "Cargo.lock"]);
        git(&["commit", "-m", "Base de la evidencia"]);
        let base = git(&["rev-parse", "HEAD"]);
        let hash_eliminado = git(&["rev-parse", "HEAD:Cargo.lock"]);
        std::fs::remove_file(dir.join("Cargo.lock")).unwrap();
        std::fs::write(dir.join("build.rs"), "fn main() {}\n").unwrap();
        std::fs::write(dir.join("paquete.dat"), b"binario\0contenido").unwrap();
        std::fs::write(dir.join("grande.svg"), "x".repeat(40_001)).unwrap();
        std::fs::write(dir.join("icono.svg"), "<svg/>\n").unwrap();
        std::fs::create_dir(dir.join("dist")).unwrap();
        std::fs::write(dir.join("dist/salida.js"), "/* generado */\n").unwrap();

        let evidencia = diff_fase(&dir, &base).unwrap();
        assert_eq!(evidencia, diff_fase_autorizado(&dir, &base, &["**".into()]).unwrap());
        let get = |ruta: &str| evidencia.iter().find(|d| d.path == ruta).unwrap();
        for ruta in ["Cargo.lock", "paquete.dat", "grande.svg", "dist/salida.js"] {
            let diff = get(ruta);
            assert!(diff.patch.contains("no revisado línea por línea"), "{}", diff.patch);
            assert!(!diff.truncated);
            assert_eq!(diff.patch.lines().count(), if ruta == "Cargo.lock" { 2 } else { 1 });
        }
        assert!(get("Cargo.lock").patch.contains(&format!("+0 / −1 | 18 bytes | blob Git {hash_eliminado}")));
        assert!(get("paquete.dat").patch.contains("+? / −? | 17 bytes"));
        assert!(get("build.rs").patch.contains("+fn main() {}"));
        assert_eq!(get("build.rs").added_lines, 1);
        assert!(get("icono.svg").resumen);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn identifica_ds_store_en_cualquier_directorio() {
        assert!(es_basura_del_sistema(".DS_Store"));
        assert!(es_basura_del_sistema("carpeta/anidada/.DS_Store"));
        assert!(!es_basura_del_sistema("carpeta/DS_Store"));
        assert!(!es_basura_del_sistema("carpeta/.DS_Store.txt"));
        assert!(es_basura_del_sistema("node_modules/pkg/index.js"));
        assert!(es_basura_del_sistema("apps/web/node_modules/pkg/index.js"));
        assert!(!es_basura_del_sistema("src/node_modules_helper.ts"));
    }

    #[test]
    fn evidencia_antigua_lee_campos_nuevos_vacios() {
        let mut old = serde_json::json!({"run_id":"x","project_id":"p","mode":"mission","status":"FAILED","objective":"o","changed_files":[],"provider_invocations":0,"receipts":[]});
        let ev: EvidenciaCorrida = serde_json::from_value(old.take()).unwrap();
        assert!(ev.file_diffs.is_empty());
        assert!(ev.before_capture_id.is_none());
        assert!(ev.reason.is_none());
        let recibo: ReciboInvocacion = serde_json::from_value(serde_json::json!({"agent":"codex","role":"implementer","executable":"codex","exit_code":0,"termination":"CONFIRMED"})).unwrap();
        assert!(recibo.uso.is_none());
    }

    #[test]
    fn vivo_corrida_expone_recibos_y_la_invocacion_activa() {
        let vivo = VivoCorrida::nuevo();
        assert!(vivo.instantanea()["active"].is_null());
        *vivo.activa.lock().unwrap() = Some(InvocacionActiva { agent: "codex".into(), role: "implementer".into(), start_ms: 5 });
        vivo.recibos.lock().unwrap().push(ReciboInvocacion {
            agent: "claude".into(), role: "supervisor".into(), executable: "claude".into(),
            exit_code: 0, termination: "CONFIRMED".into(), start_ms: Some(0), end_ms: Some(4),
            uso: None, modelo: None, costo_api: None, rtk_tokens_ahorrados: None, contexto_codex: None, fecha_ms: None,
        });
        let v = vivo.instantanea();
        assert_eq!(v["active"]["agent"], "codex");
        assert_eq!(v["receipts"][0]["end_ms"], 4);
    }

    #[test]
    fn guarda_y_lee_evidencia_json_con_mismo_formato() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-ev-{}", Uuid::new_v4()));
        let ev = EvidenciaCorrida {
            file_diffs: vec![], before_capture_id: None, after_capture_id: None,
            run_id: "run-prueba-1".into(),
            project_id: "project-1".into(),
            mode: "mission".into(),
            status: "VERIFIED".into(),
            objective: "Objetivo de prueba".into(),
            changed_files: vec!["src/a.js".into()],
            provider_invocations: 4,
            receipts: vec![ReciboInvocacion {
                agent: "codex".into(),
                role: "implementer".into(),
                executable: "fake-codex".into(),
                exit_code: 0,
                termination: "CONFIRMED".into(),
                start_ms: None,
                end_ms: None,
                uso: None, modelo: None, costo_api: None, rtk_tokens_ahorrados: None, contexto_codex: None, fecha_ms: None,
            }],
            audit_verdict: Some("PASS".into()),
            reason: None,
            error: None,
            extra: json!({}),
        };

        let ruta = guardar_evidencia(&dir, &ev).unwrap();
        assert!(ruta.exists());
        let leida = leer_evidencia(&dir, "run-prueba-1").unwrap();
        assert_eq!(leida, ev);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
