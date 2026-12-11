//! Preparación ligada al commit base, con instalación automática protegida para las fases.
use std::{collections::HashMap, fs, path::{Path, PathBuf}, sync::{atomic::AtomicBool, Mutex, MutexGuard}, time::{Duration, Instant}};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;
use crate::{isolation::{Aislamiento, ModoAislamiento, SolicitudAislada}, safe_git::es_sha_git};

mod dependencias;
pub use dependencias::{aprobar_dependencias, estado_dependencias};

const ARCHIVO: &str = "preparacion-aprobaciones.json";
/// Serializa leer-modificar-escribir: una revocación no puede perderse por una aprobación simultánea.
static ESCRITURA: Mutex<()> = Mutex::new(());
fn bloquear_escritura() -> MutexGuard<'static, ()> { ESCRITURA.lock().unwrap_or_else(|e| e.into_inner()) }
const ERROR_APROBACION: &str = "PREPARACION_SIN_APROBAR: aprueba castor.json en la vista del proyecto antes de iniciar la misión";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    #[serde(default)] pub preparacion: Vec<String>,
    #[serde(default)] pub limpieza: Vec<String>,
    #[serde(default = "timeout_por_defecto")] pub timeout_segundos: u64,
    #[serde(default)] pub red: bool,
}
fn timeout_por_defecto() -> u64 { 600 }

#[derive(Clone, Debug, Serialize)]
pub struct Estado {
    pub presente: bool,
    pub aprobado: bool,
    pub hash: Option<String>,
    pub preparacion: Vec<String>,
    pub limpieza: Vec<String>,
    pub red: bool,
    pub timeout_segundos: u64,
    pub commit: String,
}

fn git(repo: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = crate::safe_git::comando_git_local(repo).args(args)
        .env("GIT_NO_REPLACE_OBJECTS", "1")
        .output().map_err(|e| format!("PREPARACION_GIT: {e}"))?;
    if !output.status.success() { return Err("PREPARACION_GIT: no se pudo leer el commit base".into()); }
    Ok(output.stdout)
}

fn leer(repo: &Path, commit: &str) -> Result<Option<(Plan, String)>, String> {
    if !repo.is_absolute() || !es_sha_git(commit) { return Err("PREPARACION_ENTRADA_INVALIDA: repo absoluto y commit SHA requeridos".into()); }
    let tree = git(repo, &["ls-tree", "--full-tree", "-z", commit, "--", "castor.json"])?;
    if tree.is_empty() { return Ok(None); }
    let entry = tree.strip_suffix(&[0]).ok_or("PREPARACION_GIT: entrada inválida")?;
    let (meta, name) = entry.split_once_byte(b'\t').ok_or("PREPARACION_GIT: entrada inválida")?;
    if name != b"castor.json" { return Err("PREPARACION_GIT: ruta inválida".into()); }
    let fields: Vec<_> = meta.split(|b| *b == b' ').collect();
    if fields.len() != 3 || !matches!(fields[0], b"100644" | b"100755") || fields[1] != b"blob" {
        return Err("PREPARACION_INVALIDA: castor.json debe ser un blob regular".into());
    }
    let oid = std::str::from_utf8(fields[2]).map_err(|_| "PREPARACION_GIT: objeto inválido")?;
    if !es_sha_git(oid) { return Err("PREPARACION_GIT: objeto inválido".into()); }
    let size = String::from_utf8(git(repo, &["cat-file", "-s", oid])?).map_err(|_| "PREPARACION_GIT: tamaño inválido")?;
    if size.trim().parse::<usize>().map_err(|_| "PREPARACION_GIT: tamaño inválido")? > 16 * 1024 {
        return Err("PREPARACION_INVALIDA: castor.json supera 16 KiB".into());
    }
    let bytes = git(repo, &["cat-file", "blob", oid])?;
    if bytes.len() > 16 * 1024 { return Err("PREPARACION_INVALIDA: castor.json supera 16 KiB".into()); }
    let plan: Plan = serde_json::from_slice(&bytes).map_err(|e| format!("PREPARACION_INVALIDA: {e}"))?;
    if !(1..=1800).contains(&plan.timeout_segundos) { return Err("PREPARACION_INVALIDA: timeout fuera de 1..=1800".into()); }
    for lista in [&plan.preparacion, &plan.limpieza] {
        if lista.len() > 20 { return Err("PREPARACION_INVALIDA: demasiados comandos".into()); }
        for cmd in lista {
            if cmd.trim().is_empty() || cmd.chars().count() > 2000 || cmd.chars().any(invisible) {
                return Err("PREPARACION_INVALIDA: comando vacío, excesivo o con caracteres invisibles".into());
            }
        }
    }
    let mut hash = Sha256::new();
    hash.update(b"castor.preparacion.v1\0");
    hash.update(&bytes);
    Ok(Some((plan, hex::encode(hash.finalize()))))
}

fn invisible(c: char) -> bool {
    c.is_control() || (c.is_whitespace() && c != ' ') || matches!(c, '\u{00ad}' | '\u{034f}' | '\u{0600}'..='\u{0605}' | '\u{061c}' | '\u{070f}' | '\u{08e2}' | '\u{115f}'..='\u{1160}' | '\u{17b4}'..='\u{17b5}' | '\u{180b}'..='\u{180f}' | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{e0001}'..='\u{e007f}' | '\u{e0100}'..='\u{e01ef}')
}

fn ubicacion(repo: &Path, data: &Path) -> Result<(PathBuf, PathBuf), String> {
    let repo = repo.canonicalize().map_err(|_| ERROR_APROBACION)?;
    let data = data.canonicalize().map_err(|_| ERROR_APROBACION)?;
    let common = String::from_utf8(git(&repo, &["rev-parse", "--path-format=absolute", "--git-common-dir"])?).map_err(|_| ERROR_APROBACION)?;
    let common = PathBuf::from(common.trim()).canonicalize().map_err(|_| ERROR_APROBACION)?;
    if data.starts_with(&repo) || data.starts_with(common.parent().ok_or(ERROR_APROBACION)?) { return Err(ERROR_APROBACION.into()); }
    Ok((common, data.join(ARCHIVO)))
}

fn aprobaciones(path: &Path) -> Result<HashMap<String, String>, String> {
    match fs::symlink_metadata(path) {
        Ok(meta) if !meta.file_type().is_file() => Err(ERROR_APROBACION.into()),
        Ok(_) => serde_json::from_slice(&fs::read(path).map_err(|_| ERROR_APROBACION)?).map_err(|_| ERROR_APROBACION.into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(HashMap::new()),
        Err(_) => Err(ERROR_APROBACION.into()),
    }
}

pub fn estado(repo: &Path, commit: &str, data: Option<&Path>) -> Result<Estado, String> {
    let Some((plan, hash)) = leer(repo, commit)? else { return Ok(Estado { presente: false, aprobado: false, hash: None, preparacion: vec![], limpieza: vec![], red: false, timeout_segundos: 600, commit: commit.into() }); };
    let aprobado = data.and_then(|d| ubicacion(repo, d).ok())
        .and_then(|(key, path)| aprobaciones(&path).ok().and_then(|m| m.get(&key.to_string_lossy().to_string()).cloned()))
        .is_some_and(|v| v == hash);
    Ok(Estado { presente: true, aprobado, hash: Some(hash), preparacion: plan.preparacion, limpieza: plan.limpieza, red: plan.red, timeout_segundos: plan.timeout_segundos, commit: commit.into() })
}

pub fn plan_aprobado(repo: &Path, commit: &str, data: Option<&Path>) -> Result<Option<Plan>, String> {
    let state = estado(repo, commit, data)?;
    if !state.presente { return dependencias::plan_si_aprobado(repo, commit, data); }
    if !state.aprobado { return Err(ERROR_APROBACION.into()); }
    Ok(Some(Plan { preparacion: state.preparacion, limpieza: state.limpieza, red: state.red, timeout_segundos: state.timeout_segundos }))
}

pub(crate) fn plan_automatico(repo: &Path, commit: &str) -> Result<Option<Plan>, String> {
    let resolver = || -> Result<Option<Plan>, String> {
        let declarado = leer(repo, commit)?.map(|(plan, _)| plan)
            .filter(|p| !p.preparacion.is_empty() || !p.limpieza.is_empty());
        if declarado.as_ref().is_some_and(|p| p.preparacion.as_slice() != [dependencias::COMANDO]
            || !p.limpieza.is_empty()) {
            return Err("castor.json requiere comandos fuera de la instalación con archivo de bloqueo y sin scripts.".into());
        }
        let seguro = dependencias::plan(repo, commit, true)?;
        if declarado.is_some() && seguro.is_none() {
            return Err("No se pudo verificar una instalación segura para castor.json.".into());
        }
        Ok(seguro.map(|mut plan| {
            if let Some(p) = declarado { plan.timeout_segundos = p.timeout_segundos; plan.red = p.red; }
            plan
        }))
    };
    resolver().map_err(|e| format!("PREPARACION_AUTOMATICA: {e}"))
}

fn guardar(path: &Path, map: &HashMap<String, String>) -> Result<(), String> {
    let tmp = path.with_file_name(format!(".{ARCHIVO}-{}", Uuid::new_v4()));
    let bytes = serde_json::to_vec(map).map_err(|e| e.to_string())?;
    fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    let result = fs::rename(&tmp, path).map_err(|e| e.to_string());
    if result.is_err() { let _ = fs::remove_file(tmp); }
    result
}

pub fn aprobar(repo: &Path, commit: &str, hash: &str, data: &Path) -> Result<(), String> {
    let _guardia = bloquear_escritura();
    let (key, path) = ubicacion(repo, data)?;
    let actual = leer(repo, commit)?.ok_or("No hay castor.json en el commit base")?.1;
    if actual != hash { return Err("PREPARACION_HASH_OBSOLETO: vuelve a revisar castor.json".into()); }
    let mut map = aprobaciones(&path)?;
    map.insert(key.to_string_lossy().into_owned(), actual);
    guardar(&path, &map)
}

pub fn revocar(repo: &Path, data: &Path) -> Result<(), String> {
    let _guardia = bloquear_escritura();
    let (key, path) = ubicacion(repo, data)?;
    let mut map = aprobaciones(&path)?;
    map.remove(&key.to_string_lossy().to_string());
    guardar(&path, &map)
}

pub fn git_file(worktree: &Path) -> Result<Vec<u8>, String> {
    if !fs::symlink_metadata(worktree.join(".git")).map_err(|_| "PREPARACION_INTEGRIDAD: falta archivo .git")?.file_type().is_file() {
        return Err("PREPARACION_INTEGRIDAD: .git dejó de ser archivo regular".into());
    }
    fs::read(worktree.join(".git")).map_err(|_| "PREPARACION_INTEGRIDAD: falta archivo .git del worktree".into())
}

/// Huella de lo que se confirmaría: estado Git y contenido de cada archivo modificado o no ignorado.
/// `.git` se compara antes de ejecutar cualquier Git en esa carpeta.
pub fn huella(worktree: &Path, git_antes: &[u8]) -> Result<Vec<u8>, String> {
    if git_file(worktree)? != git_antes { return Err("PREPARACION_INTEGRIDAD: cambió el archivo .git".into()); }
    let mut hash = Sha256::new();
    let mut agregar = |bytes: &[u8]| { hash.update((bytes.len() as u64).to_le_bytes()); hash.update(bytes); };
    agregar(crate::safe_git::head_sha(worktree)?.as_bytes());
    agregar(crate::safe_git::git_seguro(worktree, &["branch", "--show-current"])?.as_bytes());
    let status = git(worktree, &["status", "--porcelain", "-z", "-uall"])?;
    let registros = String::from_utf8_lossy(&status);
    let mut filtrado = Vec::new();
    let mut iter = registros.split_terminator('\0');
    while let Some(registro) = iter.next() {
        let bytes = registro.as_bytes();
        let es_renombre = bytes.len() >= 4 && (matches!(bytes[0], b'R' | b'C') || matches!(bytes[1], b'R' | b'C'));
        let ruta = if bytes.len() >= 4 && bytes[2] == b' ' { &registro[3..] } else { registro };
        let origen = if es_renombre { iter.next() } else { None };
        if crate::evidence::es_basura_del_sistema(ruta) { continue; }
        filtrado.extend_from_slice(registro.as_bytes());
        filtrado.push(0);
        if let Some(orig) = origen {
            filtrado.extend_from_slice(orig.as_bytes());
            filtrado.push(0);
        }
    }
    agregar(&filtrado);
    for ruta in crate::safe_git::archivos_modificados(worktree)? {
        let completa = worktree.join(&ruta);
        let Ok(meta) = fs::symlink_metadata(&completa) else { continue };
        #[cfg(unix)]
        agregar(&std::os::unix::fs::PermissionsExt::mode(&meta.permissions()).to_le_bytes());
        if meta.file_type().is_symlink() {
            agregar(fs::read_link(completa).map_err(|e| e.to_string())?.to_string_lossy().as_bytes());
        } else if meta.is_file() {
            agregar(&fs::read(completa).map_err(|e| e.to_string())?);
        }
    }
    Ok(hash.finalize().to_vec())
}

pub fn verificar_limpio(worktree: &Path, git_antes: &[u8]) -> Result<(), String> {
    if git_file(worktree)? != git_antes { return Err("PREPARACION_INTEGRIDAD: cambió el archivo .git".into()); }
    if !crate::safe_git::archivos_modificados(worktree)?.is_empty() {
        return Err("PREPARACION_INTEGRIDAD: la preparación solo puede crear archivos ignorados por Git (revisa .gitignore)".into());
    }
    Ok(())
}

/// Comprobación del sandbox antes de cada comando de preparación (solicitud y carpeta temporal).
pub type Canario<'a> = &'a dyn Fn(&SolicitudAislada, &Path) -> Result<(), String>;

/// Plan del catálogo del anfitrión, autorizado antes de iniciar la fase.
/// Se resuelve después de implementar, tanto en la fase como en el candidato.
pub type PreparadorDependencias = std::sync::Arc<dyn Fn(&Path) -> Result<Option<InstalacionAutorizada>, String> + Send + Sync>;

/// Lista explícita del catálogo del anfitrión; nunca se lee del manifiesto del agente.
pub struct InstalacionAutorizada {
    pub plan: Plan,
    pub archivos: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Cierre {
    /// La limpieza falló; no cambia el veredicto, pero queda registrado.
    pub error_limpieza: Option<String>,
    /// La limpieza cambió lo que se iba a confirmar (solo se comprueba con `proteger`).
    pub arbol_alterado: Option<String>,
}

/// Prepara `worktree`, ejecuta `cuerpo` y limpia siempre que se haya intentado preparar.
/// `proteger` es para worktrees cuyo contenido se confirma después (fases): la limpieza no puede tocarlo.
pub fn envolver<T>(
    plan: Option<&Plan>, worktree: &Path, aislamiento: &dyn Aislamiento, cancelado: &AtomicBool,
    canario: Canario<'_>, proteger: bool, cuerpo: impl FnOnce() -> Result<T, String>,
) -> Result<(T, Cierre), String> {
    let Some(plan) = plan else { return Ok((cuerpo()?, Cierre::default())) };
    let git_antes = git_file(worktree)?;
    let candidato = if proteger { Some(huella(worktree, &git_antes)?) } else { None };
    let valor = ejecutar(plan, worktree, aislamiento, cancelado, false, canario)
        .and_then(|_| {
            if let Some(antes) = candidato {
                if huella(worktree, &git_antes)? != antes {
                    return Err("PREPARACION_INTEGRIDAD: la preparación cambió el candidato".into());
                }
                Ok(())
            } else {
                verificar_limpio(worktree, &git_antes)
            }
        })
        .and_then(|_| cuerpo());
    let antes = (proteger && valor.is_ok()).then(|| huella(worktree, &git_antes));
    let error_limpieza = ejecutar(plan, worktree, aislamiento, cancelado, true, canario).err();
    let valor = match valor {
        Ok(v) => v,
        Err(e) => {
            if let Some(limpieza) = error_limpieza { eprintln!("Limpieza tras un fallo: {limpieza}"); }
            return Err(e);
        }
    };
    let arbol_alterado = antes.and_then(|antes| match (antes, huella(worktree, &git_antes)) {
        (Ok(a), Ok(b)) if a == b => None,
        (Err(e), _) | (_, Err(e)) => Some(e),
        _ => Some("la limpieza cambió archivos del resultado".into()),
    });
    Ok((valor, Cierre { error_limpieza, arbol_alterado }))
}

fn diagnostico(stdout: &str, stderr: &str) -> String {
    let texto = if stderr.trim().is_empty() { stdout.trim() } else { stderr.trim() };
    let seguro = crate::proveedor_real::diagnostico_sin_secretos(texto, usize::MAX);
    let sobran = seguro.chars().count().saturating_sub(800);
    seguro.chars().skip(sobran).collect()
}

/// Corre los comandos de preparación, o los de limpieza (sin red, sin cancelación y con 60 s en total).
pub fn ejecutar(plan: &Plan, worktree: &Path, aislamiento: &dyn Aislamiento, cancelado: &AtomicBool, limpieza: bool, canario: Canario<'_>) -> Result<(), String> {
    let cmds = if limpieza { &plan.limpieza } else { &plan.preparacion };
    if cmds.is_empty() { return Ok(()); }
    let etiqueta = if limpieza { "LIMPIEZA_FALLIDA" } else { "PREPARACION_FALLIDA" };
    let tmp = std::env::temp_dir().join(format!("quimera-preparacion-{}", Uuid::new_v4()));
    fs::create_dir(&tmp).map_err(|e| format!("PREPARACION_TMP: {e}"))?;
    let fin_limpieza = Instant::now() + Duration::from_secs(60);
    let sin_cancelar = AtomicBool::new(false);
    let result = (|| {
        let tmp = tmp.canonicalize().map_err(|e| format!("PREPARACION_TMP: {e}"))?;
        let worktree = worktree.canonicalize().map_err(|e| format!("PREPARACION_WORKTREE: {e}"))?;
        for cmd in cmds {
            let timeout_ms = if limpieza {
                let restante = fin_limpieza.saturating_duration_since(Instant::now()).as_millis() as u64;
                if restante == 0 { return Err("LIMPIEZA_TIMEOUT: se agotaron 60 segundos".into()); }
                restante.min(plan.timeout_segundos * 1000)
            } else { plan.timeout_segundos * 1000 };
            let solicitud = SolicitudAislada {
                limpiar_descendientes: false,
                programa: if cfg!(windows) { "cmd" } else { "/bin/sh" }.into(),
                args: if cfg!(windows) { vec!["/C".into(), cmd.clone()] } else { vec!["-c".into(), cmd.clone()] },
                cwd: worktree.clone(), lectura_rx: vec![worktree.clone()], escritura_rw: vec![worktree.clone(), tmp.clone()],
                permitir_red: plan.red && !limpieza, modo: ModoAislamiento::ContenedorEstricto,
                denegadas: vec![], permitir_llavero_agy: false,
                env: ["TMPDIR", "BUN_INSTALL_CACHE_DIR", "npm_config_cache", "XDG_CACHE_HOME"].into_iter().map(|k| (k.into(), tmp.to_string_lossy().into_owned())).collect(),
                timeout_ms: Some(timeout_ms), silence_timeout_ms: None,
            };
            if !limpieza { canario(&solicitud, &tmp)?; }
            let bandera = if limpieza { &sin_cancelar } else { cancelado };
            let salida = aislamiento.ejecutar_cancelable(&solicitud, bandera).map_err(|e| format!("{etiqueta}: {e}"))?;
            if salida.exit_code != 0 {
                return Err(format!("{etiqueta}: `{cmd}` terminó con código {}: {}", salida.exit_code, diagnostico(&salida.stdout, &salida.stderr)));
            }
        }
        Ok(())
    })();
    // Es una carpeta temporal del sistema: si no se puede borrar, no invalida la preparación.
    if let Err(e) = fs::remove_dir_all(&tmp) { eprintln!("No se pudo borrar {}: {e}", tmp.display()); }
    result
}

trait SplitOnceByte { fn split_once_byte(&self, byte: u8) -> Option<(&[u8], &[u8])>; }
impl SplitOnceByte for [u8] {
    fn split_once_byte(&self, byte: u8) -> Option<(&[u8], &[u8])> {
        let n = self.iter().position(|b| *b == byte)?;
        Some((&self[..n], &self[n + 1..]))
    }
}

#[cfg(test)] mod tests;
