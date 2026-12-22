//! Deja cada edición de Diseño en el historial del proyecto. Sin esto, un archivo a medio
//! guardar detendría la integración de la siguiente fase.
use fiber_rs::safe_git::{archivos_modificados, git_seguro};
use std::path::Path;

/// Archivos que ya tenían cambios de la persona: esos nunca se guardan por ella.
pub(crate) fn pendientes(repo: &Path) -> Vec<String> {
    archivos_modificados(repo).unwrap_or_else(|_| vec![])
}

/// Verdadero si quedó guardado. Con trabajo previo en esos archivos o una fusión abierta no hace nada.
pub(crate) fn guardar(repo: &Path, antes: &[String], archivos: &[String], mensaje: &str) -> bool {
    let intentar = || -> Result<bool, String> {
        if archivos.is_empty() || archivos.iter().any(|a| antes.contains(a)) {
            return Ok(false);
        }
        git_seguro(repo, &["symbolic-ref", "--quiet", "HEAD"])?;
        if git_seguro(repo, &["rev-parse", "--verify", "--quiet", "MERGE_HEAD"]).is_ok() {
            return Ok(false);
        }
        let mut args = vec![
            "-c", "user.name=Quimera Fiber", "-c", "user.email=fiber@local.invalid",
            "commit", "--no-verify", "--quiet", "--only", "-m", mensaje, "--",
        ];
        args.extend(archivos.iter().map(String::as_str));
        git_seguro(repo, &args).map(|_| true)
    };
    intentar().unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guarda_solo_lo_editado_y_respeta_el_trabajo_previo() {
        let dir = std::env::temp_dir().join(format!("quimera-guardado-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        fiber_rs::safe_git::inicializar_repo_desechable(&dir).unwrap();
        std::fs::write(dir.join("a.css"), "a{}").unwrap();
        std::fs::write(dir.join("b.css"), "b{}").unwrap();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["-c", "user.name=x", "-c", "user.email=x@x.invalid", "commit", "-qm", "base"]).unwrap();
        std::fs::write(dir.join("b.css"), "b{color:red}").unwrap();
        let antes = pendientes(&dir);
        std::fs::write(dir.join("a.css"), "a{color:red}").unwrap();
        assert!(!guardar(&dir, &antes, &["b.css".into()], "no"));
        assert!(guardar(&dir, &antes, &["a.css".into()], "Diseño: a"));
        assert_eq!(pendientes(&dir), ["b.css"]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
