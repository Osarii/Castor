//! Gestión de repositorios desechables y worktrees fijados por tarea
//! (port de `src/git-worktrees.mjs`). Reutiliza `safe_git.rs`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::safe_git::{es_sha_git, git_seguro, head_sha as safe_head_sha};
use crate::state_store::StateStore;

/// Como `std::fs::canonicalize`, pero sin el prefijo `\\?\` que Windows añade y que
/// Git no acepta al crear worktrees. En otros sistemas es idéntica.
pub fn canonica(ruta: impl AsRef<Path>) -> std::io::Result<PathBuf> {
    let real = std::fs::canonicalize(ruta)?;
    #[cfg(windows)]
    {
        let texto = real.to_string_lossy();
        if let Some(resto) = texto.strip_prefix(r"\\?\") {
            if !resto.starts_with("UNC\\") {
                return Ok(PathBuf::from(resto));
            }
        }
    }
    Ok(real)
}

pub const DISPOSABLE_MARKER: &str = "orchestor-disposable-v1\n";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IdentidadGitFijada {
    pub repo: String,
    pub worktree: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorktreeProvisionado {
    pub path: String,
    pub branch: String,
    pub base_sha: String,
    pub git_identity: IdentidadGitFijada,
}

#[derive(Debug, Clone)]
pub struct FronteraRepositorio {
    pub root: PathBuf,
    pub repository: PathBuf,
    pub worktrees: PathBuf,
}

fn es_interior(raiz: &Path, objetivo: &Path) -> bool {
    match objetivo.strip_prefix(raiz) {
        Ok(rel) => !rel.as_os_str().is_empty(),
        Err(_) => false,
    }
}

fn sin_symlinks_en_cadena(ruta: &Path) -> Result<(), String> {
    let mut actual = ruta;
    loop {
        if actual.exists() {
            let meta = std::fs::symlink_metadata(actual)
                .map_err(|_| "ORCH_M05B1_DISPOSABLE_BOUNDARY".to_string())?;
            if meta.file_type().is_symlink() {
                return Err("ORCH_M05B1_DISPOSABLE_BOUNDARY".into());
            }
        }
        match actual.parent() {
            Some(p) if p != actual => actual = p,
            _ => break,
        }
    }
    Ok(())
}

fn ruta_fisica(ruta: &Path, debe_existir: bool) -> Result<PathBuf, String> {
    let existente = if debe_existir || ruta.exists() {
        ruta.to_path_buf()
    } else {
        ruta.parent()
            .ok_or_else(|| "ORCH_M05B1_DISPOSABLE_BOUNDARY".to_string())?
            .to_path_buf()
    };
    if !existente.exists() {
        return Err("ORCH_M05B1_DISPOSABLE_BOUNDARY".into());
    }
    sin_symlinks_en_cadena(&existente)?;
    let canon = canonica(&existente)
        .map_err(|_| "ORCH_M05B1_DISPOSABLE_BOUNDARY".to_string())?;
    if debe_existir || ruta.exists() {
        Ok(canon)
    } else {
        let nombre = ruta
            .file_name()
            .ok_or_else(|| "ORCH_M05B1_DISPOSABLE_BOUNDARY".to_string())?;
        Ok(canon.join(nombre))
    }
}

/// Verifica que el repositorio sea desechable, limpio, sin remotos, en `base_sha`
/// y estrictamente contenido dentro de `disposable_root`.
pub fn assert_disposable_repository(
    repo: &Path,
    disposable_root: &Path,
    worktree_root: &Path,
    base_sha: &str,
    pinned: Option<&IdentidadGitFijada>,
) -> Result<FronteraRepositorio, String> {
    let root = ruta_fisica(disposable_root, true)?;
    let repository = ruta_fisica(repo, true)?;
    let worktrees = ruta_fisica(worktree_root, false)?;

    if let Some(pin) = pinned {
        if Path::new(&pin.repo) != repository {
            return Err("ORCH_M05B1_DISPOSABLE_BOUNDARY".into());
        }
    }

    let marker = std::fs::read_to_string(repository.join(".orchestor-disposable"))
        .map_err(|_| "ORCH_M05B1_DISPOSABLE_BOUNDARY".to_string())?;
    if marker != DISPOSABLE_MARKER
        || !es_interior(&root, &repository)
        || !es_interior(&root, &worktrees)
        || repository == worktrees
        || es_interior(&repository, &worktrees)
        || es_interior(&worktrees, &repository)
        || !es_sha_git(base_sha)
    {
        return Err("ORCH_M05B1_DISPOSABLE_BOUNDARY".into());
    }

    let toplevel = git_seguro(&repository, &["rev-parse", "--show-toplevel"])?;
    let toplevel_canon = canonica(&toplevel)
        .map_err(|_| "ORCH_M05B1_DISPOSABLE_BOUNDARY".to_string())?;
    let head = git_seguro(&repository, &["rev-parse", "HEAD"])?;
    let status = git_seguro(&repository, &["status", "--porcelain"])?;
    let remotes = git_seguro(&repository, &["remote"])?;

    if toplevel_canon != repository
        || head != base_sha
        || !status.is_empty()
        || !remotes.is_empty()
    {
        return Err("ORCH_M05B1_DISPOSABLE_BOUNDARY".into());
    }

    Ok(FronteraRepositorio {
        root,
        repository,
        worktrees,
    })
}

/// Verifica que `state_file` viva dentro de `disposable_root`, fuera de `repo` y `worktree_root`.
pub fn assert_state_file(
    state_file: &Path,
    disposable_root: &Path,
    repo: &Path,
    worktree_root: &Path,
    create: bool,
) -> Result<PathBuf, String> {
    let root = ruta_fisica(disposable_root, true)?;
    let repository = ruta_fisica(repo, true)?;
    let worktrees = ruta_fisica(worktree_root, false)?;

    let existe = state_file.exists();
    if !create && !existe {
        return Err("ORCH_M05B1_DISPOSABLE_BOUNDARY".into());
    }
    if existe {
        let meta = std::fs::symlink_metadata(state_file)
            .map_err(|_| "ORCH_M05B1_DISPOSABLE_BOUNDARY".to_string())?;
        if !meta.is_file() || meta.file_type().is_symlink() {
            return Err("ORCH_M05B1_DISPOSABLE_BOUNDARY".into());
        }
    }
    let archivo_canon = ruta_fisica(state_file, false)?;
    if !es_interior(&root, &archivo_canon)
        || es_interior(&repository, &archivo_canon)
        || es_interior(&worktrees, &archivo_canon)
    {
        return Err("ORCH_M05B1_DISPOSABLE_BOUNDARY".into());
    }
    if create {
        if let Some(padre) = archivo_canon.parent() {
            std::fs::create_dir_all(padre)
                .map_err(|_| "ORCH_M05B1_DISPOSABLE_BOUNDARY".to_string())?;
        }
    }
    Ok(archivo_canon)
}

/// Devuelve el SHA actual de `HEAD` (delegando a `safe_git::head_sha`).
pub fn head_sha(repo: &Path) -> Result<String, String> {
    safe_head_sha(repo).map_err(|_| "ORCH_M05B1_GIT_SHA".into())
}

/// Crea el worktree aislado de la tarea `task_id` en la rama `task/<task_id>` y fija su identidad.
pub fn provision_worktree(
    repo: &Path,
    disposable_root: &Path,
    worktree_root: &Path,
    task_id: &str,
    base_sha: &str,
    pinned: Option<&IdentidadGitFijada>,
) -> Result<WorktreeProvisionado, String> {
    let frontera = assert_disposable_repository(repo, disposable_root, worktree_root, base_sha, pinned)?;
    let id_ok = !task_id.is_empty()
        && task_id.as_bytes()[0].is_ascii_alphanumeric()
        && task_id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !id_ok {
        return Err("ORCH_M05B1_DISPOSABLE_BOUNDARY".into());
    }
    let destino = frontera.worktrees.join(task_id);
    if !es_interior(&frontera.worktrees, &destino) || destino.exists() {
        return Err("ORCH_M05B1_WORKTREE_EXISTS".into());
    }
    std::fs::create_dir_all(&frontera.worktrees)
        .map_err(|e| format!("ORCH_M05B1_MKDIR: {e}"))?;

    let branch = format!("task/{task_id}");
    let destino_str = destino.to_string_lossy().to_string();
    git_seguro(
        &frontera.repository,
        &["worktree", "add", "-b", &branch, &destino_str, base_sha],
    )?;

    let identity = IdentidadGitFijada {
        repo: frontera.repository.to_string_lossy().to_string(),
        worktree: destino_str.clone(),
        name: task_id.to_string(),
    };
    if let Some(pin) = pinned {
        if pin.repo != identity.repo {
            return Err("ORCH_M0S_GIT_IDENTITY_MISMATCH".into());
        }
    }

    Ok(WorktreeProvisionado {
        path: destino_str,
        branch,
        base_sha: base_sha.to_string(),
        git_identity: identity,
    })
}

/// Recupera la identidad fijada del worktree de `task_id` desde los recibos del `StateStore`.
pub fn pinned_worktree_identity(store: &StateStore, task_id: &str) -> Result<IdentidadGitFijada, String> {
    let snap = store
        .snapshot()
        .ok_or_else(|| "ORCH_M0S_GIT_IDENTITY_MISSING".to_string())?;
    let path = snap
        .tasks
        .get(task_id)
        .and_then(|t| t.worktree_path.as_deref())
        .ok_or_else(|| "ORCH_M0S_GIT_IDENTITY_MISSING".to_string())?;

    let mut encontrados = snap.receipts.iter().filter(|r| {
        r.kind == "EXECUTION_AWAITING_INFERENCE_APPROVAL"
            && r.payload.get("task_id").and_then(|v| v.as_str()) == Some(task_id)
    });
    let rec = encontrados
        .next()
        .ok_or_else(|| "ORCH_M0S_GIT_IDENTITY_MISSING".to_string())?;
    if encontrados.next().is_some() {
        return Err("ORCH_M0S_GIT_IDENTITY_MISSING".into());
    }
    let wt = rec
        .payload
        .get("worktree")
        .ok_or_else(|| "ORCH_M0S_GIT_IDENTITY_MISSING".to_string())?;
    if wt.get("path").and_then(|v| v.as_str()) != Some(path) {
        return Err("ORCH_M0S_GIT_IDENTITY_MISSING".into());
    }
    let id: IdentidadGitFijada = serde_json::from_value(
        wt.get("git_identity")
            .cloned()
            .ok_or_else(|| "ORCH_M0S_GIT_IDENTITY_MISSING".to_string())?,
    )
    .map_err(|_| "ORCH_M0S_GIT_IDENTITY_MISSING".to_string())?;
    Ok(id)
}

/// Devuelve la identidad fijada del repositorio tomada en el primer aprovisionamiento, o `None`.
pub fn pinned_repository_identity(store: &StateStore) -> Option<IdentidadGitFijada> {
    let snap = store.snapshot()?;
    let primero = snap
        .receipts
        .iter()
        .find(|r| r.kind == "EXECUTION_AWAITING_INFERENCE_APPROVAL")?;
    let tid = primero.payload.get("task_id")?.as_str()?;
    pinned_worktree_identity(store, tid).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::safe_git::inicializar_repo_desechable;
    use uuid::Uuid;

    #[test]
    fn valida_repo_desechable_y_provisiona_worktree_real() {
        let tmp = canonica(std::env::temp_dir()).unwrap();
        let root = tmp.join(format!("fiber-rs-gw-{}", Uuid::new_v4()));
        let repo = root.join("repo");
        let wts = root.join("worktrees");
        let _ = inicializar_repo_desechable(&repo).unwrap();

        // Sin marcador .orchestor-disposable debe fallar
        let sha_sin = head_sha(&repo).unwrap();
        assert!(assert_disposable_repository(&repo, &root, &wts, &sha_sin, None).is_err());

        // Con marcador commiteado debe pasar y provisionar worktree
        std::fs::write(repo.join(".orchestor-disposable"), DISPOSABLE_MARKER).unwrap();
        git_seguro(&repo, &["add", ".orchestor-disposable"]).unwrap();
        git_seguro(&repo, &["commit", "-m", "Marca desechable"]).unwrap();
        let sha = head_sha(&repo).unwrap();

        let prov = provision_worktree(&repo, &root, &wts, "tarea-1", &sha, None).unwrap();
        assert_eq!(prov.branch, "task/tarea-1");
        assert!(Path::new(&prov.path).exists());

        // State file fuera del repo y worktrees
        let sf = assert_state_file(&root.join("estado.json"), &root, &repo, &wts, true).unwrap();
        assert!(sf.ends_with("estado.json"));
        assert!(assert_state_file(&repo.join("estado.json"), &root, &repo, &wts, true).is_err());

        let _ = std::fs::remove_dir_all(&root);
    }
}
