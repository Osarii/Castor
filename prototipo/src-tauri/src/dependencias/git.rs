use dependencias_rs::Plan;
use fiber_rs::safe_git::{
    archivos_modificados, comando_git_local, commit_tree, git_seguro, git_seguro_crudo_con_indice,
    head_sha,
};
use std::{io::Write, path::Path, process::Stdio};

pub(super) fn confirmar(repo: &Path, base: &str, plan: &Plan) -> Result<String, String> {
    let castor = plan.castor_json()?;
    let entrada = git_seguro(repo, &["ls-tree", base, "--", ".gitignore", "castor.json"])?;
    if entrada
        .lines()
        .any(|l| !l.starts_with("100644 blob ") && !l.starts_with("100755 blob "))
    {
        return Err("castor.json y .gitignore deben ser archivos regulares.".into());
    }
    let ignore = if entrada.lines().any(|l| l.ends_with("\t.gitignore")) {
        fiber_rs::safe_git::git_seguro_crudo(repo, &["show", &format!("{base}:.gitignore")])?
    } else {
        String::new()
    };
    let gitignore = plan.gitignore(&ignore);
    let mismo_castor = entrada.lines().any(|l| l.ends_with("\tcastor.json"))
        && fiber_rs::safe_git::git_seguro_crudo(repo, &["show", &format!("{base}:castor.json")])?
            .as_bytes()
            == castor;
    if mismo_castor && gitignore == ignore {
        return Ok(base.into());
    }

    let attrs = git_seguro(
        repo,
        &[
            "check-attr",
            "filter",
            "working-tree-encoding",
            "--",
            "castor.json",
            ".gitignore",
        ],
    )?;
    if attrs
        .lines()
        .any(|l| !l.ends_with(": unspecified") && !l.ends_with(": unset"))
    {
        return Err(
            "Quita los filtros Git de castor.json y .gitignore para guardar la preparación.".into(),
        );
    }
    sin_filtros_externos(repo)?;
    if head_sha(repo)? != base || !archivos_modificados(repo)?.is_empty() {
        return Err("Guarda tus cambios en Git y vuelve a revisar el plan de instalación.".into());
    }
    git_seguro(repo, &["symbolic-ref", "HEAD"])
        .map_err(|_| "Abre una rama de Git para guardar el plan de instalación.")?;
    let indice = std::env::temp_dir().join(format!("quimera-indice-{}", uuid::Uuid::new_v4()));
    let resultado = (|| {
        let git = |args: &[&str]| {
            git_seguro_crudo_con_indice(repo, args, Some(&indice)).map(|s| s.trim().to_owned())
        };
        git(&["read-tree", base])?;
        for (archivo, bytes) in [
            ("castor.json", castor.as_slice()),
            (".gitignore", gitignore.as_bytes()),
        ] {
            let sha = guardar_blob(repo, bytes)?;
            git(&[
                "update-index",
                "--add",
                "--cacheinfo",
                &format!("100644,{sha},{archivo}"),
            ])?;
        }
        let arbol = git(&["write-tree"])?;
        let commit = commit_tree(repo, &arbol, base, "Quimera: preparación de dependencias")?;
        if head_sha(repo)? != base {
            return Err("La base cambió antes de guardar el plan.".into());
        }
        git_seguro(
            repo,
            &[
                "-c",
                "merge.autostash=false",
                "-c",
                "gc.auto=0",
                "merge",
                "--ff-only",
                "--no-edit",
                &commit,
            ],
        )?;
        Ok(commit)
    })();
    let _ = std::fs::remove_file(&indice);
    resultado
}

fn guardar_blob(repo: &Path, bytes: &[u8]) -> Result<String, String> {
    let mut git = comando_git_local(repo)
        .args(["hash-object", "-w", "--stdin", "--no-filters"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let escrito = git
        .stdin
        .take()
        .ok_or("No se pudo abrir la entrada de Git.")?
        .write_all(bytes)
        .map_err(|e| e.to_string());
    let salida = git.wait_with_output().map_err(|e| e.to_string())?;
    escrito?;
    let sha = String::from_utf8_lossy(&salida.stdout).trim().to_owned();
    if !salida.status.success() || !fiber_rs::safe_git::es_sha_git(&sha) {
        return Err("No se pudo guardar el archivo de preparación en Git.".into());
    }
    Ok(sha)
}

/// Git puede llamar filtros externos al inspeccionar cambios o actualizar el árbol.
pub(crate) fn sin_filtros_externos(repo: &Path) -> Result<(), String> {
    let claves =
        fiber_rs::safe_git::git_seguro_crudo(repo, &["config", "--null", "--name-only", "--list"])?;
    if claves.split_terminator('\0').any(|clave| {
        clave
            .strip_prefix("filter.")
            .and_then(|filtro| filtro.rsplit_once('.'))
            .is_some_and(|(_, operacion)| matches!(operacion, "clean" | "smudge" | "process"))
    }) {
        return Err("Desactiva los filtros externos de Git para preparar las dependencias.".into());
    }
    Ok(())
}
