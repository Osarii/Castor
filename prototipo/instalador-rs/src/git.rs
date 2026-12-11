use std::{
    fs,
    path::{Component, Path, PathBuf},
    process::Command,
};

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

pub(crate) fn actualizar_info_exclude(repo: &Path, patrones: &[String]) -> Result<(), String> {
    let common = git_trim(
        repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    let common_canon = Path::new(&common)
        .canonicalize()
        .map_err(|e| format!("No se pudo resolver el directorio común de Git: {e}"))?;
    let exclude = ruta_sin_enlaces(&common_canon, "info/exclude")?;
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
            let _origen = partes.next();
        }
        cambios.push(CambioGit {
            ruta: ruta.to_owned(),
            es_nuevo: xy == "??",
        });
    }
    Ok(cambios)
}

pub(crate) fn revertir_cambios(repo: &Path, cambios: &[CambioGit]) -> Result<(), String> {
    if cambios.is_empty() {
        return Ok(());
    }
    let _ = git_crudo(repo, &["reset", "-q", "HEAD", "--"]);
    let mut rastreados: Vec<&str> = Vec::new();
    for cambio in cambios {
        if cambio.es_nuevo {
            let destino = repo.join(&cambio.ruta);
            if let Ok(meta) = fs::symlink_metadata(&destino) {
                if meta.file_type().is_dir() {
                    fs::remove_dir_all(&destino)
                        .map_err(|e| format!("No se pudo limpiar {}: {e}", cambio.ruta))?;
                } else {
                    fs::remove_file(&destino)
                        .map_err(|e| format!("No se pudo limpiar {}: {e}", cambio.ruta))?;
                }
            }
        } else {
            rastreados.push(cambio.ruta.as_str());
        }
    }
    if !rastreados.is_empty() {
        let mut args = vec!["checkout", "HEAD", "--"];
        args.extend(rastreados);
        git_crudo(repo, &args)?;
    }
    Ok(())
}

pub(crate) fn confirmar_lockfiles(
    repo: &Path,
    lockfiles: &[String],
    mensaje: &str,
) -> Result<String, String> {
    let mut add_args = vec!["add", "--"];
    add_args.extend(lockfiles.iter().map(String::as_str));
    git_crudo(repo, &add_args)?;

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
    cmd.args(["commit", "--no-verify", "-m", mensaje, "--"]);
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
