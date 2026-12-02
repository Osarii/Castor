//! Política de repositorios en las fronteras de creación y ejecución MCP.
use std::{fs, path::{Path, PathBuf}};
use serde_json::Value;

pub(super) fn validar_repo(repo: &str) -> Result<PathBuf, String> {
    let ruta = fs::canonicalize(repo)
        .map_err(|e| format!("No se pudo resolver el repo permitido: {e}"))?;
    let permitidos = std::env::var_os("CASTOR_MCP_REPOS_PERMITIDOS").unwrap_or_default();
    let permitido = std::env::split_paths(&permitidos)
        .filter(|p| p.is_absolute())
        .filter_map(|p| fs::canonicalize(p).ok())
        .any(|p| ruta.starts_with(p));
    if !permitido {
        return Err(format!("Repo no permitido para modo real: {repo}"));
    }
    Ok(ruta)
}

pub(super) fn validar_objetivo(objetivo: &crate::objetivos::Objetivo) -> Result<(), String> {
    for tarea in &objetivo.tareas {
        for variante in &tarea.entrada.variantes {
            let repo = variante.manifiesto.pointer("/project/repo")
                .and_then(Value::as_str).ok_or("La tarea no declara project.repo")?;
            validar_repo(repo)?;
        }
    }
    Ok(())
}

/// Los worktrees de fases están fuera del repo: deben pertenecer a un repo autorizado.
pub(super) fn validar_despacho(repo: &str, data: &Path, run: &str) -> Result<PathBuf, String> {
    let error = match validar_repo(repo) {
        Ok(ruta) => return Ok(ruta),
        Err(error) => error,
    };
    uuid::Uuid::parse_str(run).map_err(|_| error.clone())?;
    let ruta = fs::canonicalize(repo).map_err(|_| error.clone())?;
    let esperada = fs::canonicalize(data.join("fases-worktrees").join(run))
        .map_err(|_| error.clone())?;
    if ruta != esperada { return Err(error); }
    let fase: crate::fases_git::FaseWorktree = serde_json::from_slice(
        &fs::read(data.join("fases-meta").join(format!("{run}.json"))).map_err(|_| error.clone())?
    ).map_err(|_| error.clone())?;
    let original = validar_repo(&fase.repo)?;
    if fase.run_id != run || fs::canonicalize(&fase.ruta).ok().as_ref() != Some(&ruta) {
        return Err(error);
    }
    let comun = |repo: &Path| -> Result<PathBuf, String> {
        let dir = crate::safe_git::git_seguro(repo, &["rev-parse", "--git-common-dir"])?;
        fs::canonicalize(repo.join(dir)).map_err(|e| e.to_string())
    };
    if comun(&ruta)? != comun(&original)? { return Err(error); }
    Ok(ruta)
}
