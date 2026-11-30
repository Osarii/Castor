//! Solo crea repositorios en carpetas nuevas, propias y exclusivas del proyecto.
use std::{fs, path::Path};
use crate::{contexto_proyecto::{detectar_contexto, ContextoProyecto}, safe_git::git_seguro};

pub fn preparar(root: &Path, id: &str, carpeta: Option<&Path>) -> Result<ContextoProyecto, String> {
    if id.is_empty() || id.len() > 100 || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        return Err("No se pudo identificar el proyecto. Vuelve a seleccionarlo.".into());
    }
    if let Some(carpeta) = carpeta.filter(|p| p.join(".git").exists()) {
        // Un repositorio existente nunca recibe init ni commits, tampoco si no tiene HEAD.
        return detectar_contexto(carpeta);
    }
    if carpeta.is_some_and(|p| p.is_dir() && git_seguro(p, &["rev-parse", "--show-toplevel"]).is_ok()) {
        return Err("Esta carpeta está dentro de otro repositorio. ¿Qué carpeta raíz del proyecto quieres usar? Indícala en Avanzado.".into());
    }
    fs::create_dir_all(root).map_err(|e| format!("No pude crear la carpeta de proyectos: {e}"))?;
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let repo = root.join(id);
    match fs::create_dir(&repo) {
        Ok(()) => {
            git_seguro(&repo, &["init", "--template=", "--object-format=sha1", "-b", "main"])?;
            git_seguro(&repo, &["-c", "core.hooksPath=", "-c", "core.fsmonitor=false", "-c", "user.name=Quimera", "-c", "user.email=quimera@local.invalid", "commit", "--no-gpg-sign", "--allow-empty", "-m", "Base inicial del proyecto"])?;
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            if fs::symlink_metadata(&repo).map_err(|e| e.to_string())?.file_type().is_symlink()
                || !repo.join(".git").is_dir() {
                return Err("La carpeta reservada ya existe y no es un repositorio propio. Elige otra carpeta en Avanzado.".into());
            }
            // Una preparación interrumpida o una carpeta con datos no se confirma automáticamente.
        }
        Err(e) => return Err(format!("No pude crear la carpeta del proyecto: {e}")),
    }
    detectar_contexto(&repo)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn temporal() -> std::path::PathBuf { std::env::temp_dir().join(format!("quimera-preparar-{}", uuid::Uuid::new_v4())) }

    #[test]
    fn proyecto_sin_carpeta_se_prepara_y_reutiliza_sin_commit_nuevo() {
        let root = temporal();
        let c = preparar(&root, "hackathon-nasa", None).unwrap();
        assert_eq!(c.base_commit.len(), 40);
        assert!(c.archivos_codigo.is_empty());
        assert!(c.comando_pruebas.is_none());
        assert_eq!(preparar(&root, "hackathon-nasa", None).unwrap(), c);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn carpeta_ajena_sin_git_queda_intacta_y_usa_otra_dedicada() {
        let root = temporal(); let ajena = temporal();
        fs::create_dir(&ajena).unwrap(); fs::write(ajena.join("trabajo.txt"), "sin confirmar").unwrap();
        let c = preparar(&root, "p", Some(&ajena)).unwrap();
        assert_ne!(Path::new(&c.repo), ajena);
        assert!(!ajena.join(".git").exists());
        assert_eq!(fs::read_to_string(ajena.join("trabajo.txt")).unwrap(), "sin confirmar");
        fs::remove_dir_all(root).unwrap(); fs::remove_dir_all(ajena).unwrap();
    }

    #[test]
    fn no_confirma_datos_en_repo_existente_ni_inicializa_carpeta_ocupada() {
        let root = temporal();
        let c = preparar(&root, "p", None).unwrap(); let repo = Path::new(&c.repo);
        fs::write(repo.join("usuario.txt"), "datos").unwrap();
        assert_eq!(preparar(&root, "p", Some(repo)).unwrap().base_commit, c.base_commit);
        assert_eq!(git_seguro(repo, &["status", "--porcelain"]).unwrap(), "?? usuario.txt");
        fs::create_dir(repo.join("subproyecto")).unwrap();
        assert!(preparar(&root, "sub", Some(&repo.join("subproyecto"))).is_err());
        assert!(!root.join("sub").exists());
        fs::create_dir(root.join("ocupada")).unwrap();
        assert!(preparar(&root, "ocupada", None).is_err());
        assert!(!root.join("ocupada/.git").exists());
        assert!(preparar(&root, "../escape", None).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(test)]
mod repos_sin_head {
    use super::*;
    #[test]
    fn nunca_confirma_en_git_preexistente_aunque_no_tenga_commits() {
        let root = std::env::temp_dir().join(format!("sin-head-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(root.join("ajena")).unwrap();
        git_seguro(&root.join("ajena"), &["init", "--template="]).unwrap();
        fs::write(root.join("ajena/usuario.txt"), "pendiente").unwrap();
        assert!(preparar(&root.join("propios"), "p", Some(&root.join("ajena"))).is_err());
        assert!(crate::safe_git::head_sha(&root.join("ajena")).is_err());
        assert_eq!(fs::read_to_string(root.join("ajena/usuario.txt")).unwrap(), "pendiente");
        fs::remove_dir_all(root).unwrap();
    }
}
