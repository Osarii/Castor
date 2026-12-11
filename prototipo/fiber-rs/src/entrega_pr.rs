//! Publicación explícita de un commit verificado como PR de GitHub.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::contracts::sha256_hex;
use crate::mission::ManifiestoMision;
use crate::objetivos::{EstadoTarea, Tarea};
use crate::objetivos_store::{ObjetivosStore, StorePorOperacion};
use crate::safe_git::{es_ancestro, es_sha_git, git_red, git_seguro, git_seguro_crudo, head_sha};

static PUBLICACION: Mutex<()> = Mutex::new(());

#[derive(Clone)]
pub struct Politica { pub permitir_remoto_local: bool, pub gh_bin: PathBuf }

impl Politica {
    pub fn produccion() -> Result<Self, String> { Ok(Self { permitir_remoto_local: false, gh_bin: resolver_gh()? }) }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Candidato { pub tarea: String, pub mision: String, pub commit_fase: Option<String> }

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CommitPublicado { pub sha: String, pub asunto: String, pub autor: String, pub verificado: bool }

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Plan {
    pub remoto: String, pub url: String, pub rama: String, pub commit: String,
    pub rama_base: String, pub sha_base: String, pub commits: Vec<CommitPublicado>,
    pub archivos: Vec<String>, pub hooks: Vec<String>, pub titulo: String, pub cuerpo: String,
    pub huella: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Confirmacion { pub confirmado: bool, pub url: String, pub rama: String, pub commit: String, pub huella: String }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Resultado { pub pr: String, pub rama: String, pub commit: String }

pub fn candidatos(data: &Path, objetivo_id: &str) -> Result<Vec<Candidato>, String> {
    let o = StorePorOperacion::nuevo(data.to_path_buf()).obtener(objetivo_id)?;
    Ok(o.tareas.iter().filter(|t| evidencia(data, t).is_ok())
        .filter_map(|t| t.mision.as_ref().map(|m| Candidato { tarea: t.entrada.id.clone(), mision: m.clone(), commit_fase: t.commit_fase.clone() }))
        .collect())
}

fn evidencia(data: &Path, t: &Tarea) -> Result<(ManifiestoMision, crate::evidence::EvidenciaCorrida), String> {
    if t.estado != EstadoTarea::Verificada { return Err("La tarea no está verificada".into()); }
    let m: ManifiestoMision = serde_json::from_value(t.entrada.variantes.get(t.variante)
        .ok_or("Falta la variante usada")?.manifiesto.clone()).map_err(|e| format!("Manifiesto inválido: {e}"))?;
    let id = t.mision.as_deref().ok_or("La tarea no tiene misión verificada")?;
    let ev = crate::objetivo_resultado::leer_resultado(data, id, &m)?
        .ok_or("Falta la evidencia final de la misión")?;
    if ev.status != "VERIFIED" || ev.audit_verdict.as_deref() != Some("PASS") || ev.objective != m.objective {
        return Err("La evidencia no acredita pruebas y auditoría PASS".into());
    }
    if ev.file_diffs.is_empty() { return Err("La evidencia no contiene cambios para publicar".into()); }
    // `changed_files` omite lo que ya estaba sucio antes de la misión; los diffs sí lo incluyen.
    let alcance = ev.alcance_con_instalacion(&m.authorized_files);
    if let Some(d) = ev.file_diffs.iter().find(|d| !crate::evidence::es_basura_del_sistema(&d.path)
        && !crate::scope_audit::ruta_autorizada(&d.path, &alcance)) {
        return Err(format!("La evidencia incluye '{}', fuera del alcance autorizado", d.path));
    }
    Ok((m, ev))
}

fn verificar_commit(repo: &Path, base: &str, sha: &str, ev: &crate::evidence::EvidenciaCorrida) -> Result<Vec<String>, String> {
    if !es_sha_git(sha) || !es_sha_git(base) { return Err("SHA de commit o base inválido".into()); }
    let padres = git_seguro(repo, &["rev-list", "--parents", "-n", "1", sha])?;
    let partes: Vec<_> = padres.split_whitespace().collect();
    if partes.len() != 2 || partes[0] != sha || partes[1] != base { return Err("El commit debe tener exactamente un padre igual a la base del manifiesto".into()); }
    let rutas = git_seguro_crudo(repo, &["diff", "--no-renames", "--name-only", "-z", base, sha, "--"])?;
    if rutas.split_terminator('\0').any(crate::contratos::es_reservado) {
        return Err("MODULOS_RESERVADO: .quimera/ nunca se publica".into());
    }
    let actual: BTreeSet<String> = rutas.split_terminator('\0').filter(|p| !crate::evidence::es_basura_del_sistema(p)).map(str::to_owned).collect();
    let guardado: BTreeSet<String> = ev.file_diffs.iter().filter(|d| !crate::evidence::es_basura_del_sistema(&d.path)).map(|d| d.path.clone()).collect();
    if actual != guardado || guardado.len() != ev.file_diffs.iter().filter(|d| !crate::evidence::es_basura_del_sistema(&d.path)).count() {
        return Err("Los archivos del commit no coinciden con la evidencia".into());
    }
    for d in &ev.file_diffs {
        if crate::evidence::es_basura_del_sistema(&d.path) { continue; }
        let patch = git_seguro_crudo(repo, &["-c", "core.fsmonitor=false", "diff", "--no-renames", "--no-ext-diff", "--unified=3", base, sha, "--", &d.path])?;
        if !(if d.truncated { patch.starts_with(&d.patch) } else { patch == d.patch }) {
            return Err(format!("El parche de '{}' no coincide con la evidencia verificada", d.path));
        }
    }
    Ok(actual.into_iter().collect())
}

fn revisar_config(repo: &Path) -> Result<(), String> {
    let config = git_seguro_crudo(repo, &["config", "--list", "--show-scope", "--includes", "-z"])?;
    let mut entries = config.split_terminator('\0');
    while let Some(scope) = entries.next() {
        let rest = entries.next().ok_or("Configuración Git inválida")?;
        if scope != "local" && scope != "worktree" { continue; }
        let (key, value) = rest.split_once('\n').unwrap_or((rest, ""));
        let k = key.to_ascii_lowercase();
        let core = matches!(k.as_str(), "core.hookspath" | "core.sshcommand" | "core.askpass" | "core.gitproxy"
            | "core.alternaterefscommand" | "extensions.partialclone");
        let blocked = core || (k == "core.fsmonitor" && !matches!(value.to_ascii_lowercase().as_str(), "" | "false"))
            || k.starts_with("credential.") || k.starts_with("url.") || k.starts_with("include.") || k.starts_with("includeif.")
            || k.starts_with("gpg.") || k.starts_with("protocol.") || k.starts_with("ssh.") || k.starts_with("http.")
            || k == "push.gpgsign" || k == "diff.external"
            || (k.starts_with("diff.") && (k.ends_with(".command") || k.ends_with(".textconv")))
            || (k.starts_with("remote.") && [".receivepack", ".uploadpack", ".proxy", ".vcs", ".promisor"].iter().any(|s| k.ends_with(s)));
        if blocked { return Err(format!("Configuración Git local no permitida: {key}")); }
    }
    Ok(())
}

fn remoto_url(repo: &Path, remoto: &str) -> Result<String, String> {
    if remoto.is_empty() || remoto.starts_with('-') || !remoto.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-/".contains(&b)) {
        return Err("Nombre de remoto inválido".into());
    }
    let urls = git_seguro_crudo(repo, &["remote", "get-url", "--push", "--all", remoto]).map_err(|e| sanear_error(&e))?;
    let lista: Vec<_> = urls.lines().collect();
    if lista.len() != 1 { return Err("El remoto debe tener exactamente una URL de push".into()); }
    Ok(lista[0].to_string())
}

fn github(url: &str, permitir_local: bool) -> Result<Option<(String, bool)>, String> {
    let (path, https) = if let Some(p) = url.strip_prefix("https://github.com/") { (p, true) }
        else if let Some(p) = url.strip_prefix("git@github.com:") { (p, false) }
        else if let Some(p) = url.strip_prefix("ssh://git@github.com/") { (p, false) }
        else if permitir_local && Path::new(url).is_absolute() { return Ok(Some(("local/prueba".into(), false))); }
        else { return Err("Solo se permite un remoto GitHub HTTPS o SSH sin credenciales embebidas".into()); };
    let p = path.strip_suffix(".git").unwrap_or(path);
    let parts: Vec<_> = p.split('/').collect();
    if parts.len() != 2 || parts.iter().any(|s| s.is_empty() || *s == "." || *s == ".." || s.starts_with('-') || !s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))) {
        return Err("URL de remoto GitHub inválida".into());
    }
    Ok(Some((format!("{}/{}", parts[0], parts[1]), https)))
}

fn hooks(repo: &Path) -> Vec<String> {
    // core.hooksPath se anula al ejecutar Git; inspeccionamos los hooks originales sin activarlos.
    let Ok(path) = git_seguro(repo, &["rev-parse", "--git-common-dir"]) else { return vec![]; };
    let dir = if Path::new(&path).is_absolute() { PathBuf::from(path) } else { repo.join(path) };
    let Ok(items) = std::fs::read_dir(dir.join("hooks")) else { return vec![]; };
    items.flatten().filter_map(|item| {
        let name = item.file_name().to_string_lossy().into_owned();
        if name.ends_with(".sample") || !item.path().is_file() { return None; }
        #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; if item.metadata().ok()?.permissions().mode() & 0o111 == 0 { return None; } }
        Some(name)
    }).collect()
}

fn helper_gh(gh: &Path) -> String {
    let quoted = gh.to_string_lossy().replace('\'', "'\\''");
    format!("credential.https://github.com.helper=!'{}' auth git-credential", quoted)
}

fn git_red_revisado(repo: &Path, args: &[&str], politica: &Politica, helper: Option<&str>) -> Result<String, String> {
    revisar_config(repo)?;
    git_red(repo, args, politica.permitir_remoto_local, helper)
}

pub fn preparar(politica: &Politica, data: &Path, objetivo_id: &str, tarea_id: &str, commit: Option<&str>, remoto: Option<&str>) -> Result<Plan, String> {
    let o = StorePorOperacion::nuevo(data.to_path_buf()).obtener(objetivo_id)?;
    let t = o.tareas.iter().find(|t| t.entrada.id == tarea_id).ok_or("Tarea desconocida")?;
    let (m, ev) = evidencia(data, t)?;
    let repo = Path::new(&m.project.repo);
    revisar_config(repo)?;
    let remoto = remoto.unwrap_or("origin");
    let url = remoto_url(repo, remoto)?;
    let gh = github(&url, politica.permitir_remoto_local)?;
    let sha = if let Some(fase) = &t.commit_fase {
        if commit.is_some_and(|c| c != fase) { return Err("El commit de fase verificado no se puede cambiar".into()); }
        fase.clone()
    } else { match commit { Some(c) if !c.is_empty() => c.to_owned(), _ => head_sha(repo)? } };
    let archivos = verificar_commit(repo, &m.project.base_commit, &sha, &ev)?;
    let helper = gh.as_ref().and_then(|(_, https)| https.then(|| helper_gh(&politica.gh_bin)));
    let config = helper.as_deref();
    let symref = git_red_revisado(repo, &["ls-remote", "--symref", &url, "HEAD"], politica, config)?;
    let rama_base = symref.lines().find_map(|l| l.strip_prefix("ref: refs/heads/").and_then(|s| s.split_once('\t')).filter(|(_, tail)| *tail == "HEAD").map(|(b, _)| b.to_string()))
        .ok_or("No se pudo determinar la rama por defecto remota")?;
    let sha_base = symref.lines().find_map(|l| l.split_once('\t').filter(|(s, name)| *name == "HEAD" && es_sha_git(s)).map(|(s, _)| s.to_string()))
        .ok_or("SHA remoto de HEAD inválido")?;
    if git_seguro(repo, &["cat-file", "-t", &sha_base]).ok().as_deref() != Some("commit") { return Err("Falta el commit de la rama remota; haga fetch primero".into()); }
    if es_ancestro(repo, &sha, &sha_base)? { return Err("El commit verificado ya está en la rama por defecto remota".into()); }
    let rama = format!("castor/pr/{}-{}-{}", objetivo_id.chars().take(8).collect::<String>(), tarea_id, &sha[..8]);
    git_seguro(repo, &["check-ref-format", "--branch", &rama]).map_err(|_| "Nombre de rama PR inválido".to_string())?;
    if rama == rama_base || matches!(rama.as_str(), "main" | "master") { return Err("La rama PR coincide con la rama base".into()); }
    let log = git_seguro_crudo(repo, &["log", "--no-show-signature", "--format=%H%x00%s%x00%an%x00", &format!("{sha_base}..{sha}")])?;
    let entries: Vec<_> = log.split_terminator('\n').collect();
    if entries.len() > 50 { return Err("Se publicarían más de 50 commits".into()); }
    let mut commits = Vec::new();
    // Mensajes, autores y contenido de TODOS los commits que se publicarían.
    let historial = git_seguro_crudo(repo, &["log", "-p", "-m", "--text", "--no-ext-diff", "--no-textconv", "--no-show-signature",
        "--format=%an %ae %cn %ce%n%B", &format!("{sha_base}..{sha}")])?;
    if crate::secretos::contiene(&historial) { return Err("El historial de commits contiene una clave privada".into()); }
    for line in entries {
        let fields: Vec<_> = line.split('\0').collect();
        if fields.len() < 3 || !es_sha_git(fields[0]) { return Err("Historial Git inválido".into()); }
        commits.push(CommitPublicado { sha: fields[0].into(), asunto: fields[1].into(), autor: fields[2].into(), verificado: fields[0] == sha });
    }
    if !commits.iter().any(|c| c.verificado) { return Err("El commit verificado no está en el rango a publicar".into()); }
    let titulo: String = o.titulo.lines().next().unwrap_or("Cambio verificado").chars().take(200).collect();
    let cuerpo = format!("Criterio:\n```text\n{}\n```\n\nCommit: {sha}\nMisión: {}\n\nVerificado por Quimera: pruebas y auditoría PASS.", t.entrada.criterio.replace("```", "` ` `"), t.mision.as_deref().unwrap_or_default());
    if commits.iter().any(|c| crate::secretos::contiene(&c.asunto)) || crate::secretos::contiene(&titulo) || crate::secretos::contiene(&cuerpo) { return Err("El PR contiene una clave privada".into()); }
    let mut plan = Plan { remoto: remoto.into(), url, rama, commit: sha, rama_base, sha_base, commits, archivos, hooks: hooks(repo), titulo, cuerpo, huella: String::new() };
    plan.huella = sha256_hex(&serde_json::to_string(&(&m.project.repo, &plan.url, &plan.rama, &plan.commit, &plan.rama_base, &plan.sha_base, &plan.commits, &plan.titulo, &plan.cuerpo)).map_err(|e| e.to_string())?);
    Ok(plan)
}

pub fn publicar(politica: &Politica, data: &Path, objetivo_id: &str, tarea_id: &str, commit: Option<&str>, remoto: Option<&str>, confirmacion: &Confirmacion) -> Result<Resultado, String> {
    let _turno = PUBLICACION.lock().unwrap_or_else(|e| e.into_inner());
    if !confirmacion.confirmado { return Err("Confirme explícitamente la publicación".into()); }
    let plan = preparar(politica, data, objetivo_id, tarea_id, commit, remoto)?;
    if confirmacion.url != plan.url || confirmacion.rama != plan.rama || confirmacion.commit != plan.commit || confirmacion.huella != plan.huella {
        return Err("El plan cambió; prepárelo y revíselo de nuevo".into());
    }
    let o = StorePorOperacion::nuevo(data.to_path_buf()).obtener(objetivo_id)?;
    let t = o.tareas.iter().find(|t| t.entrada.id == tarea_id).ok_or("Tarea desconocida")?;
    let (m, _) = evidencia(data, t)?;
    let repo = Path::new(&m.project.repo);
    revisar_config(repo)?;
    let gh_repo = github(&plan.url, politica.permitir_remoto_local)?;
    let helper = gh_repo.as_ref().and_then(|(_, https)| https.then(|| helper_gh(&politica.gh_bin)));
    let refname = format!("refs/heads/{}", plan.rama);
    let existente = git_red_revisado(repo, &["ls-remote", "--heads", &plan.url, &refname], politica, helper.as_deref())?;
    if let Some((sha, _)) = existente.split_once('\t') {
        if sha != plan.commit { return Err("La rama remota ya existe con otro commit; no se moverá".into()); }
    } else {
        let refspec = format!("{}:{refname}", plan.commit);
        git_red_revisado(repo, &["push", "--no-verify", &plan.url, &refspec], politica, helper.as_deref())?;
    }
    let Some((repo_gh, _)) = gh_repo else { return Err("Rama subida; PR no creado: remoto inválido".into()); };
    let args = ["pr", "create", "--repo", &repo_gh, "--head", &plan.rama, "--base", &plan.rama_base, "--title", &plan.titulo, "--body", &plan.cuerpo];
    revisar_config(repo)?;
    let pr = gh_ejecutar(&politica.gh_bin, data, &args).map_err(|e| format!("Rama subida; PR no creado. Puede reintentar: {e}"))?;
    let pr = pr.trim().to_string();
    if !pr.starts_with("https://github.com/") { return Err("Rama subida; gh no devolvió una URL de PR válida; puede reintentar".into()); }
    let detalle = serde_json::json!({"url":plan.url,"rama":plan.rama,"commit":plan.commit,"pr":pr});
    // El PR ya existe: un fallo al anotarlo no debe ocultar su URL.
    if let Err(e) = StorePorOperacion::nuevo(data.to_path_buf()).cambiar_con_detalle(objetivo_id, "pr_abierto", detalle, &mut |_| Ok(())) {
        eprintln!("PR abierto, pero no se pudo registrar el evento: {e}");
    }
    Ok(Resultado { pr, rama: plan.rama, commit: plan.commit })
}

pub fn sanear_error(texto: &str) -> String {
    let mut out = String::new();
    let mut remaining = texto;
    while let Some(i) = remaining.find("//") {
        out.push_str(&remaining[..i + 2]);
        remaining = &remaining[i + 2..];
        let end = remaining.find(['/', '\n', ' ', '\r']).unwrap_or(remaining.len());
        if let Some(at) = remaining[..end].rfind('@') { remaining = &remaining[at + 1..]; }
    }
    out.push_str(remaining);
    out
}

fn resolver_gh() -> Result<PathBuf, String> {
    let mut dirs: Vec<PathBuf> = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect();
    dirs.extend(["/opt/local/bin", "/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    if let Some(home) = std::env::var_os("HOME") { dirs.push(PathBuf::from(home).join(".local/bin")); }
    dirs.into_iter().map(|d| d.join("gh")).find(|p| p.is_file()).ok_or("No se encontró gh; instálelo e inicie sesión".into())
}

fn gh_ejecutar(bin: &Path, data: &Path, args: &[&str]) -> Result<String, String> {
    std::fs::create_dir_all(data).map_err(|e| e.to_string())?;
    let mut cmd = Command::new(bin);
    cmd.current_dir(data).env_clear().args(args).stdin(Stdio::null())
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", std::env::var("HOME").unwrap_or_default())
        .env("USER", std::env::var("USER").unwrap_or_default())
        .env("LOGNAME", std::env::var("LOGNAME").unwrap_or_default())
        .env("GH_PROMPT_DISABLED", "1").env("NO_COLOR", "1");
    for key in ["GH_CONFIG_DIR", "XDG_CONFIG_HOME"] { if let Some(v) = std::env::var_os(key) { cmd.env(key, v); } }
    let (ok, stdout, stderr) = crate::safe_git::ejecutar_limitado(&mut cmd, "gh")?;
    if !ok { return Err(sanear_error(&stderr)); }
    Ok(stdout)
}

#[cfg(test)] mod tests;
