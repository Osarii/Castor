//! Conserva el worktree parcial y lo entrega al siguiente intento autorizado.
use std::path::Path;
use crate::{fases_git::{listar_fases, FaseWorktree}, objetivos::CheckpointTarea};

pub fn retomar(data: &Path, repo: &Path, checkpoint: &CheckpointTarea, run: &str) -> Result<Option<FaseWorktree>, String> {
    uuid::Uuid::parse_str(&checkpoint.run_id).map_err(|e| e.to_string())?;
    uuid::Uuid::parse_str(run).map_err(|e| e.to_string())?;
    let Some(anterior) = listar_fases(data).into_iter().find(|f| f.run_id == checkpoint.run_id) else { return Ok(None) };
    let repo_real = repo.canonicalize().map_err(|e| e.to_string())?;
    if Path::new(&anterior.repo).canonicalize().map_err(|e| e.to_string())? != repo_real
        || anterior.base_commit != checkpoint.base_commit
        || anterior.rama != crate::fases_git::nombre_rama(&checkpoint.run_id) {
        return Err("El checkpoint pertenece a otro repositorio o base".into());
    }
    let vieja = crate::scope_audit::ruta_segura(data, &format!("fases-worktrees/{}", checkpoint.run_id))?;
    if anterior.ruta() != vieja || !vieja.is_dir() {
        return Err("Ruta de checkpoint inválida".into());
    }
    let nueva = crate::scope_audit::ruta_segura(data, &format!("fases-worktrees/{run}"))?;
    crate::safe_git::git_seguro(repo, &["worktree", "move", &anterior.ruta, &nueva.to_string_lossy()])?;
    let rama = crate::fases_git::nombre_rama(run);
    if let Err(e) = crate::safe_git::git_seguro(&nueva, &["branch", "-m", &rama]) {
        let revertir = crate::safe_git::git_seguro(repo, &["worktree", "move", &nueva.to_string_lossy(), &anterior.ruta]);
        return Err(format!("No se pudo retomar la rama: {e}; reversión: {revertir:?}"));
    }
    let fase = FaseWorktree { run_id: run.into(), ruta: nueva.to_string_lossy().into_owned(),
        rama, pid: Some(std::process::id()), ..anterior.clone() };
    let guardar = serde_json::to_vec_pretty(&fase).map_err(|e| e.to_string())
        .and_then(|b| std::fs::write(data.join("fases-meta").join(format!("{run}.json")), b).map_err(|e| e.to_string()));
    if let Err(e) = guardar {
        let rama = crate::safe_git::git_seguro(fase.ruta(), &["branch", "-m", &anterior.rama]);
        let revertir = crate::safe_git::git_seguro(repo, &["worktree", "move", &fase.ruta, &anterior.ruta]);
        return Err(format!("No se pudo guardar el checkpoint retomado: {e}; rama: {rama:?}; reversión: {revertir:?}"));
    }
    anterior.olvidar(data);
    Ok(Some(fase))
}

/// Si no se logró despachar, devuelve el parcial al checkpoint que aún guarda la tarea.
pub fn devolver(data: &Path, fase: &FaseWorktree, checkpoint: Option<&CheckpointTarea>) -> Result<(), String> {
    let Some(c) = checkpoint else { fase.eliminar_todo(data); return Ok(()) };
    let ruta = data.join("fases-worktrees").join(&c.run_id);
    let rama = crate::fases_git::nombre_rama(&c.run_id);
    crate::safe_git::git_seguro(fase.ruta(), &["branch", "-m", &rama])?;
    let anterior = FaseWorktree { run_id: c.run_id.clone(), ruta: ruta.to_string_lossy().into_owned(), rama, ..fase.clone() };
    crate::safe_git::git_seguro(Path::new(&fase.repo), &["worktree", "move", &fase.ruta, &anterior.ruta])?;
    std::fs::write(data.join("fases-meta").join(format!("{}.json", c.run_id)),
        serde_json::to_vec_pretty(&anterior).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    fase.olvidar(data);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn despacho_fallido_devuelve_el_worktree_sin_perder_el_parcial() {
        let data = std::env::temp_dir().join(format!("fase-silencio-{}", uuid::Uuid::new_v4()));
        let repo = data.join("repo");
        let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let run = uuid::Uuid::new_v4().to_string();
        let anterior = FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
        std::fs::write(anterior.ruta().join("parcial.txt"), "sin perder").unwrap();
        let c = CheckpointTarea { run_id: run.clone(), base_commit: base, base_rama: None, archivos_tocados: vec!["parcial.txt".into()] };
        let nuevo = uuid::Uuid::new_v4().to_string();
        let fase = retomar(&data, &repo, &c, &nuevo).unwrap().unwrap();
        assert_eq!(crate::safe_git::git_seguro(fase.ruta(), &["branch", "--show-current"]).unwrap(), crate::fases_git::nombre_rama(&nuevo));
        devolver(&data, &fase, Some(&c)).unwrap();
        assert_eq!(std::fs::read_to_string(anterior.ruta().join("parcial.txt")).unwrap(), "sin perder");
        assert_eq!(listar_fases(&data)[0].run_id, run);
        assert!(!fase.ruta().exists());
        anterior.eliminar_todo(&data);
        std::fs::remove_dir_all(data).unwrap();
    }
}
