use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Component, Path, PathBuf},
    process::{Command, Output, Stdio},
};

const REF_LOCKS: &str = "refs/quimera/locks";

#[derive(Deserialize, Serialize)]
pub(crate) struct LockResuelto {
    ultimo_commit: String,
    hash: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CambioGit {
    pub(crate) ruta: String,
    pub(crate) es_nuevo: bool,
}

fn comando_git(repo: &Path) -> Command {
    let mut cmd = Command::new("git");
    for var in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_COMMON_DIR",
    ] {
        cmd.env_remove(var);
    }
    cmd.arg("-C")
        .arg(repo)
        .args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "core.fsmonitor=false",
            "-c",
            "commit.gpgsign=false",
        ]);
    cmd
}

pub(crate) fn git_crudo(repo: &Path, args: &[&str]) -> Result<String, String> {
    let salida = comando_git(repo)
        .args(args)
        .output()
        .map_err(|e| format!("No se pudo ejecutar git: {e}"))?;
    salida_git(salida, args)
}

fn salida_git(salida: Output, args: &[&str]) -> Result<String, String> {
    if !salida.status.success() {
        let stderr = String::from_utf8_lossy(&salida.stderr).trim().to_owned();
        return Err(if stderr.is_empty() {
            format!("git {} falló con estado {}", args.join(" "), salida.status)
        } else {
            stderr
        });
    }
    String::from_utf8(salida.stdout).map_err(|e| format!("Salida de git no válida: {e}"))
}

pub(crate) fn git_trim(repo: &Path, args: &[&str]) -> Result<String, String> {
    Ok(git_crudo(repo, args)?.trim().to_owned())
}

pub(crate) fn raiz_repo(repo: &Path) -> Result<PathBuf, String> {
    let canon = repo
        .canonicalize()
        .map_err(|e| format!("No se pudo resolver la ruta del repositorio: {e}"))?;
    let toplevel = git_trim(&canon, &["rev-parse", "--show-toplevel"])?;
    let toplevel_canon = Path::new(&toplevel)
        .canonicalize()
        .map_err(|e| format!("No se pudo resolver la raíz de Git: {e}"))?;
    if toplevel_canon != canon {
        return Err("La ruta debe ser la carpeta raíz del repositorio Git.".into());
    }
    Ok(canon)
}

pub(crate) fn head_sha(repo: &Path) -> Result<String, String> {
    git_trim(repo, &["rev-parse", "--verify", "HEAD"])
}

pub(crate) fn registrar_instalacion(repo: &Path, commit: &str) -> Result<(), String> {
    git_trim(repo, &["update-ref", "refs/quimera/dependencias", commit])?;
    Ok(())
}

pub(crate) fn registro_locks(repo: &Path) -> BTreeMap<String, LockResuelto> {
    git_crudo(repo, &["cat-file", "blob", REF_LOCKS])
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

fn ultimo_commit_lock(repo: &Path, ruta: &str) -> Result<String, String> {
    git_trim(repo, &["log", "-1", "--format=%H", "--", ruta])
}

pub(crate) fn hash_lock(repo: &Path, ruta: &str) -> Result<String, String> {
    git_trim(repo, &["hash-object", "--no-filters", "--", ruta])
}

pub(crate) fn lockfile_propio(
    repo: &Path,
    ruta: &str,
    registro: &BTreeMap<String, LockResuelto>,
) -> Result<bool, String> {
    let propio = git_trim(repo, &["rev-parse", "--verify", "refs/quimera/dependencias"]).ok();
    let registrado = registro.get(ruta);
    if propio.is_none() && registrado.is_none() {
        return Ok(false);
    }
    let ultimo = ultimo_commit_lock(repo, ruta)?;
    if propio.as_deref() == Some(ultimo.as_str()) {
        let Ok(esperado) = git_trim(repo, &["rev-parse", &format!("{ultimo}:{ruta}")]) else {
            return Ok(false);
        };
        if hash_lock(repo, ruta)? == esperado {
            return Ok(true);
        }
    }
    if let Some(lock) = registrado
        && lock.ultimo_commit == ultimo
    {
        return Ok(hash_lock(repo, ruta)? == lock.hash);
    }
    Ok(false)
}

pub(crate) fn registrar_locks(
    repo: &Path,
    rutas: impl IntoIterator<Item = String>,
) -> Result<(), String> {
    let mut registro = registro_locks(repo);
    let mut actualizado = false;
    for ruta in rutas {
        if ruta_sin_enlaces(repo, &ruta)?.is_file() {
            let ultimo_commit = ultimo_commit_lock(repo, &ruta)?;
            let hash = hash_lock(repo, &ruta)?;
            registro.insert(ruta, LockResuelto { ultimo_commit, hash });
            actualizado = true;
        }
    }
    if !actualizado {
        return Ok(());
    }

    let json = serde_json::to_vec(&registro).map_err(|e| e.to_string())?;
    let args = ["hash-object", "-w", "--stdin"];
    let mut proceso = comando_git(repo)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("No se pudo ejecutar git: {e}"))?;
    let escritura = proceso.stdin.take().unwrap().write_all(&json);
    let salida = proceso
        .wait_with_output()
        .map_err(|e| format!("No se pudo ejecutar git: {e}"))?;
    let blob = salida_git(salida, &args)?;
    escritura.map_err(|e| e.to_string())?;
    git_trim(repo, &["update-ref", REF_LOCKS, blob.trim()])?;
    Ok(())
}

pub(crate) fn rama_actual(repo: &Path) -> Result<Option<String>, String> {
    let salida = comando_git(repo)
        .args(["symbolic-ref", "--quiet", "HEAD"])
        .output()
        .map_err(|e| format!("No se pudo consultar la rama actual: {e}"))?;
    if salida.status.success() {
        let ref_rama = String::from_utf8(salida.stdout)
            .map_err(|e| format!("Salida de git no válida: {e}"))?;
        let trimmed = ref_rama.trim();
        return Ok((!trimmed.is_empty()).then(|| trimmed.to_owned()));
    }
    if salida.status.code() == Some(1) {
        return Ok(None);
    }
    let stderr = String::from_utf8_lossy(&salida.stderr).trim().to_owned();
    Err(if stderr.is_empty() {
        format!("git symbolic-ref falló con estado {}", salida.status)
    } else {
        stderr
    })
}

pub(crate) fn existe_en_head(repo: &Path, ruta: &str) -> bool {
    let spec = format!("HEAD:{ruta}");
    comando_git(repo)
        .args(["cat-file", "-e", &spec])
        .output()
        .is_ok_and(|o| o.status.success())
}

fn ruta_relativa_dentro(base: &Path, relativa: &str) -> Result<PathBuf, String> {
    let mut actual = base.to_path_buf();
    let mut tuvo_componentes = false;
    for comp in Path::new(relativa).components() {
        match comp {
            Component::Normal(seg) => {
                tuvo_componentes = true;
                actual.push(seg);
            }
            _ => return Err(format!("Ruta relativa inválida: {relativa}")),
        }
    }
    if !tuvo_componentes {
        return Err("Ruta relativa vacía.".into());
    }
    Ok(actual)
}

pub(crate) fn ruta_sin_enlaces(base: &Path, relativa: &str) -> Result<PathBuf, String> {
    let mut actual = base.to_path_buf();
    let mut tuvo_componentes = false;
    for comp in Path::new(relativa).components() {
        match comp {
            Component::Normal(seg) => {
                tuvo_componentes = true;
                actual.push(seg);
                match fs::symlink_metadata(&actual) {
                    Ok(meta) if meta.file_type().is_symlink() => {
                        return Err(format!("No se permiten enlaces simbólicos: {relativa}"));
                    }
                    Ok(_) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(format!("No se pudo inspeccionar {relativa}: {e}")),
                }
            }
            _ => return Err(format!("Ruta relativa inválida: {relativa}")),
        }
    }
    if !tuvo_componentes {
        return Err("Ruta relativa vacía.".into());
    }
    Ok(actual)
}

pub(crate) fn archivos_visibles(repo: &Path) -> Result<Vec<String>, String> {
    let salida = git_crudo(
        repo,
        &[
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ],
    )?;
    let mut rutas = Vec::new();
    for ruta in salida.split_terminator('\0') {
        if ruta_sin_enlaces(repo, ruta).is_ok_and(|p| p.is_file()) {
            rutas.push(ruta.to_owned());
        }
    }
    Ok(rutas)
}

pub(crate) fn ruta_info_exclude(repo: &Path) -> Result<PathBuf, String> {
    let common = git_trim(
        repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    let common_canon = Path::new(&common)
        .canonicalize()
        .map_err(|e| format!("No se pudo resolver el directorio común de Git: {e}"))?;
    ruta_sin_enlaces(&common_canon, "info/exclude")
}

pub(crate) fn actualizar_info_exclude(repo: &Path, patrones: &[String]) -> Result<(), String> {
    let exclude = ruta_info_exclude(repo)?;
    let anterior = match fs::read_to_string(&exclude) {
        Ok(contenido) => contenido,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("No se pudo leer .git/info/exclude: {e}")),
    };
    let existentes: Vec<&str> = anterior.lines().collect();
    let faltantes: Vec<&str> = patrones
        .iter()
        .map(String::as_str)
        .filter(|patron| !existentes.contains(patron))
        .collect();
    if faltantes.is_empty() {
        return Ok(());
    }
    let mut actualizado = anterior;
    if !actualizado.is_empty() && !actualizado.ends_with('\n') {
        actualizado.push('\n');
    }
    for patron in faltantes {
        actualizado.push_str(patron);
        actualizado.push('\n');
    }
    if let Some(padre) = exclude.parent() {
        fs::create_dir_all(padre)
            .map_err(|e| format!("No se pudo crear el directorio info de Git: {e}"))?;
    }
    fs::write(&exclude, actualizado)
        .map_err(|e| format!("No se pudo escribir .git/info/exclude: {e}"))
}

pub(crate) fn estado_cambios(repo: &Path) -> Result<Vec<CambioGit>, String> {
    let salida = git_crudo(
        repo,
        &["status", "--porcelain=v1", "-z", "--untracked-files=all"],
    )?;
    let mut partes = salida.split_terminator('\0');
    let mut cambios = Vec::new();
    while let Some(entrada) = partes.next() {
        if entrada.len() < 4 {
            continue;
        }
        let xy = &entrada[..2];
        let ruta = &entrada[3..];
        let bytes = xy.as_bytes();
        let es_rename_o_copia =
            matches!(bytes[0], b'R' | b'C') || matches!(bytes[1], b'R' | b'C');
        if es_rename_o_copia {
            if let Some(origen) = partes.next() {
                cambios.push(CambioGit {
                    ruta: origen.to_owned(),
                    es_nuevo: false,
                });
            }
        }
        let es_nuevo = xy == "??"
            || bytes[0] == b'A'
            || bytes[1] == b'A'
            || (es_rename_o_copia && !existe_en_head(repo, ruta));
        cambios.push(CambioGit {
            ruta: ruta.to_owned(),
            es_nuevo,
        });
    }
    Ok(cambios)
}

pub(crate) fn revertir_cambios(repo: &Path, cambios: &[CambioGit]) -> Result<(), String> {
    if cambios.is_empty() {
        return Ok(());
    }
    let mut errores: Vec<String> = Vec::new();
    if let Err(e) = git_crudo(repo, &["reset", "-q", "HEAD", "--"]) {
        errores.push(format!("No se pudo restaurar el índice: {e}"));
    }
    let mut rastreados: Vec<&str> = Vec::new();
    for cambio in cambios {
        if cambio.es_nuevo {
            let destino = match ruta_relativa_dentro(repo, &cambio.ruta) {
                Ok(p) => p,
                Err(e) => {
                    errores.push(e);
                    continue;
                }
            };
            match fs::symlink_metadata(&destino) {
                Ok(meta) if meta.file_type().is_dir() => {
                    if let Err(e) = fs::remove_dir_all(&destino) {
                        errores.push(format!("No se pudo limpiar {}: {e}", cambio.ruta));
                    }
                }
                Ok(_) => {
                    if let Err(e) = fs::remove_file(&destino) {
                        errores.push(format!("No se pudo limpiar {}: {e}", cambio.ruta));
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    errores.push(format!("No se pudo inspeccionar {}: {e}", cambio.ruta));
                }
            }
        } else {
            rastreados.push(cambio.ruta.as_str());
        }
    }
    rastreados.sort_unstable();
    rastreados.dedup();
    if !rastreados.is_empty() {
        let mut args = vec!["checkout", "HEAD", "--"];
        args.extend(rastreados);
        if let Err(e) = git_crudo(repo, &args) {
            errores.push(format!("No se pudieron restaurar archivos modificados: {e}"));
        }
    }
    if errores.is_empty() {
        Ok(())
    } else {
        Err(errores.join("; "))
    }
}

/// Restaura la rama y el `HEAD` iniciales cuando un paso de instalación los alteró.
///
/// Evita `git reset --hard`: intenta primero `git reset --keep` (que protege cambios locales
/// no confirmados si hubiera conflicto) y, si `--keep` rechaza por ediciones superpuestas del
/// propio paso, usa `git reset --soft` seguido de la reversión controlada del índice y árbol.
pub(crate) fn restaurar_head_y_rama(
    repo: &Path,
    head_inicial: &str,
    rama_inicial: Option<&str>,
) -> Result<(), String> {
    let rama_despues = rama_actual(repo)?;
    if rama_despues.as_deref() != rama_inicial {
        let cambiar = || -> Result<String, String> {
            match rama_inicial {
                Some(ref_rama) => {
                    let nombre = ref_rama.strip_prefix("refs/heads/").unwrap_or(ref_rama);
                    git_crudo(repo, &["checkout", nombre])
                }
                None => git_crudo(repo, &["checkout", "--detach", head_inicial]),
            }
        };
        if cambiar().is_err() {
            if let Ok(cambios) = estado_cambios(repo) {
                let _ = revertir_cambios(repo, &cambios);
            }
            cambiar()?;
        }
    }

    let head_despues = head_sha(repo)?;
    if head_despues != head_inicial {
        if git_crudo(repo, &["reset", "--keep", head_inicial]).is_err() {
            git_crudo(repo, &["reset", "--soft", head_inicial])?;
        }
    }

    let restantes = estado_cambios(repo)?;
    if !restantes.is_empty() {
        revertir_cambios(repo, &restantes)?;
    }

    let head_final = head_sha(repo)?;
    let rama_final = rama_actual(repo)?;
    if head_final != head_inicial || rama_final.as_deref() != rama_inicial {
        return Err(format!(
            "No se pudo restaurar HEAD ({head_inicial}) y la rama inicial."
        ));
    }
    Ok(())
}

pub(crate) fn confirmar_lockfiles(
    repo: &Path,
    lockfiles: &[String],
    mensaje: &str,
) -> Result<String, String> {
    if !lockfiles.is_empty() {
        let mut add_args = vec!["add", "--"];
        add_args.extend(lockfiles.iter().map(String::as_str));
        git_crudo(repo, &add_args)?;
    }

    let tiene_nombre = git_trim(repo, &["config", "--get", "user.name"])
        .is_ok_and(|v| !v.is_empty());
    let tiene_correo = git_trim(repo, &["config", "--get", "user.email"])
        .is_ok_and(|v| !v.is_empty());

    let mut cmd = comando_git(repo);
    if !tiene_nombre {
        cmd.args(["-c", "user.name=Quimera"]);
    }
    if !tiene_correo {
        cmd.args(["-c", "user.email=quimera@local"]);
    }
    cmd.args(["commit", "--allow-empty", "--no-verify", "-m", mensaje, "--"]);
    cmd.args(lockfiles);

    let salida = cmd
        .output()
        .map_err(|e| format!("No se pudo crear el commit de dependencias: {e}"))?;
    if !salida.status.success() {
        let stderr = String::from_utf8_lossy(&salida.stderr).trim().to_owned();
        return Err(if stderr.is_empty() {
            format!("git commit falló con estado {}", salida.status)
        } else {
            stderr
        });
    }
    head_sha(repo)
}
