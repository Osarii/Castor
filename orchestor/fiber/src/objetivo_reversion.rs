//! Build a reviewable inverse commit when the verified candidate is exactly HEAD.
use crate::{
    contracts::is_git_sha,
    objetivos::CandidatoReversion,
    safe_git::{GitRunOptions, SafeGit},
};

pub(crate) fn preparar(
    git: &SafeGit,
    base: &str,
    candidato: &str,
    mision: &str,
) -> Result<CandidatoReversion, String> {
    if !is_git_sha(base) || !is_git_sha(candidato) || uuid::Uuid::parse_str(mision).is_err() {
        return Err("Identidad de la misión o del candidato inválida".into());
    }
    let ejecutar = |args: &[&str]| {
        git.run(args)
            .map(|s| s.trim().to_owned())
            .map_err(|e| e.to_string())
    };
    if ejecutar(&["rev-parse", "HEAD"])? != candidato
        || !ejecutar(&["status", "--porcelain"])?.is_empty()
        || ejecutar(&["log", "-1", "--format=%P", candidato, "--"])? != base
    {
        return Err("La reversión requiere un proyecto limpio con el candidato en HEAD y un único padre verificado".into());
    }
    let arbol = ejecutar(&["rev-parse", &format!("{base}^{{tree}}")])?;
    if !is_git_sha(&arbol) {
        return Err("El árbol de la base verificada no está disponible".into());
    }
    let referencia = format!("refs/weir/reversiones/{mision}");
    let commit = match ejecutar(&["rev-parse", "--verify", &referencia]) {
        Ok(commit) => commit,
        Err(_) => {
            let opciones = GitRunOptions {
                config: [
                    ("user.name".into(), "Weir".into()),
                    ("user.email".into(), "weir@local.invalid".into()),
                ]
                .into(),
                ..Default::default()
            };
            let commit = git
                .run_with_options(
                    &[
                        "commit-tree",
                        &arbol,
                        "-p",
                        candidato,
                        "-m",
                        "Weir: revertir candidato verificado",
                    ],
                    &opciones,
                )
                .map_err(|e| e.to_string())?
                .trim()
                .to_owned();
            if !is_git_sha(&commit) {
                return Err("Git no devolvió un commit candidato válido".into());
            }
            ejecutar(&[
                "update-ref",
                &referencia,
                &commit,
                "0000000000000000000000000000000000000000",
            ])?;
            commit
        }
    };
    if !is_git_sha(&commit)
        || ejecutar(&["log", "-1", "--format=%P", &commit, "--"])? != candidato
        || ejecutar(&["rev-parse", &format!("{commit}^{{tree}}")])? != arbol
    {
        return Err("La referencia de reversión no coincide con el árbol y padre esperados".into());
    }
    Ok(CandidatoReversion { commit, referencia })
}
