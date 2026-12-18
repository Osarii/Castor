//! Acceso de Git a los metadatos de un worktree registrado, sin escritura en el repositorio.
use std::{fs, path::{Path, PathBuf}};

fn leer_ruta(archivo: &Path) -> Option<String> {
    let meta = fs::symlink_metadata(archivo).ok()?;
    if !meta.is_file() || meta.len() > 8192 { return None; }
    Some(fs::read_to_string(archivo).ok()?.trim_end_matches(['\r', '\n']).to_owned())
}

pub(crate) fn directorio_comun(cwd: &Path) -> Option<PathBuf> {
    let archivo = cwd.canonicalize().ok()?.join(".git");
    let enlace = leer_ruta(&archivo)?;
    let admin = cwd.join(enlace.strip_prefix("gitdir: ")?).canonicalize().ok()?;
    let worktrees = admin.parent()?;
    if !worktrees.ends_with("worktrees") { return None; }
    let comun = admin.join(leer_ruta(&admin.join("commondir"))?).canonicalize().ok()?;
    if worktrees.parent()? != comun || !comun.join("objects").is_dir() { return None; }
    let retorno = admin.join(leer_ruta(&admin.join("gitdir"))?).canonicalize().ok()?;
    (retorno == archivo).then_some(comun)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_admite_el_worktree_registrado() {
        let raiz = std::env::temp_dir().join(format!("quimera-git-{}", uuid::Uuid::new_v4()));
        let repo = raiz.join("repo");
        let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let fase = crate::fases_git::FaseWorktree::crear(&raiz.join("datos"), &repo, &uuid::Uuid::new_v4().to_string(), &base).unwrap();
        let comun = repo.canonicalize().unwrap().join(".git");
        assert_eq!(directorio_comun(fase.ruta()), Some(comun));
        let ajeno = raiz.join("ajeno");
        fs::create_dir(&ajeno).unwrap();
        fs::copy(fase.ruta().join(".git"), ajeno.join(".git")).unwrap();
        assert_eq!(directorio_comun(&ajeno), None);
        fase.eliminar_todo(&raiz.join("datos"));
        fs::remove_dir_all(raiz).unwrap();
    }

    #[test]
    #[ignore = "requiere sandbox-exec fuera del sandbox anfitrión"]
    fn git_status_aislado_en_worktree_de_fase() {
        use crate::isolation::{Aislamiento, ModoAislamiento, SolicitudAislada, macos::AislamientoMacOs};
        let raiz = std::env::temp_dir().join(format!("quimera-git-{}", uuid::Uuid::new_v4()));
        let _limpieza = crate::permisos_proceso::Temporal(raiz.clone());
        let repo = raiz.join("repo");
        let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let datos = raiz.join("datos");
        let fase = crate::fases_git::FaseWorktree::crear(&datos, &repo, &uuid::Uuid::new_v4().to_string(), &base).unwrap();
        for implementador in [true, false] {
            let sol = SolicitudAislada {
                limpiar_descendientes: false,
                programa: "/bin/sh".into(),
                args: vec!["-c".into(), "test -f \"$GIT_CONFIG_GLOBAL\" && touch \"$TMPDIR/cache\" && git status --short --branch".into()],
                cwd: fase.ruta().into(), lectura_rx: vec![],
                escritura_rw: implementador.then(|| fase.ruta().into()).into_iter().collect(),
                denegadas: vec![], permitir_red: false, permitir_llavero_agy: false,
                modo: ModoAislamiento::ContenedorEstricto, env: vec![],
                timeout_ms: Some(10_000), silence_timeout_ms: None,
            };
            let salida = AislamientoMacOs.ejecutar(&sol).unwrap();
            assert_eq!(salida.exit_code, 0, "{}", salida.stderr);
            assert!(salida.stdout.contains(&fase.rama), "{}", salida.stdout);
        }
        fase.eliminar_todo(&datos);
    }
}
