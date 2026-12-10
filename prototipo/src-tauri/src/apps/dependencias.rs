use fiber_rs::{
    isolation::{Aislamiento, SalidaAislada, SolicitudAislada, aislamiento_nativo},
    preparacion,
    safe_git::{archivos_modificados, git_seguro, head_sha},
};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

pub(super) fn preparar(repo: &Path, head: &str, data: &Path) -> Result<Value, String> {
    let repo = crate::dependencias::repositorio(
        repo.to_str()
            .ok_or("La ruta del repositorio debe ser texto.")?,
    )?;
    crate::dependencias::pruebas::plan_aprobado(&repo, head, data)?;
    let plan = preparacion::plan_aprobado(&repo, head, Some(data))?
        .ok_or("Vuelve a aprobar el plan de instalación.")?;
    crate::dependencias::git::sin_filtros_externos(&repo)?;
    if head_sha(&repo)? != head || !archivos_modificados(&repo)?.is_empty() {
        return Err("Guarda tus cambios en Git antes de preparar las dependencias.".into());
    }
    let comun = git_seguro(
        &repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    let aislamiento = ProtegerGit {
        nativo: aislamiento_nativo(),
        denegadas: vec![repo.join(".git"), PathBuf::from(comun)],
    };
    preparacion::ejecutar(
        &plan,
        &repo,
        &aislamiento,
        &AtomicBool::new(false),
        false,
        &|_, _| Ok(()),
    )?;
    if head_sha(&repo)? != head || !archivos_modificados(&repo)?.is_empty() {
        return Err("La preparación cambió archivos de Git. Revisa el plan y .gitignore.".into());
    }
    Ok(
        json!({"preparados":plan.preparacion.len(),"mensaje":"Dependencias preparadas con el plan aprobado."}),
    )
}

// El perfil nativo ya protege el Git común de un worktree registrado. Apps también
// prepara repositorios principales, que usan un directorio .git dentro del proyecto.
struct ProtegerGit {
    nativo: Box<dyn Aislamiento>,
    denegadas: Vec<PathBuf>,
}
impl Aislamiento for ProtegerGit {
    fn nombre(&self) -> &'static str {
        self.nativo.nombre()
    }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        self.ejecutar_cancelable(sol, &AtomicBool::new(false))
    }
    fn ejecutar_cancelable(
        &self,
        sol: &SolicitudAislada,
        cancelar: &AtomicBool,
    ) -> Result<SalidaAislada, String> {
        let mut sol = sol.clone();
        sol.denegadas.extend(self.denegadas.iter().cloned());
        self.nativo.ejecutar_cancelable(&sol, cancelar)
    }
}

pub(super) fn entorno(
    app: &tauri::AppHandle,
    repo: &Path,
    head: &str,
    argv: &mut Vec<String>,
) -> Result<Vec<(String, String)>, String> {
    let data = crate::vista_fases::directorio_datos(app)?;
    let Some(plan) = crate::dependencias::pruebas::plan_aprobado(repo, head, &data)? else {
        return Ok(Vec::new());
    };
    let mut entorno = crate::dependencias::pruebas::entorno(&plan.pasos, repo, repo);
    let mut binarios = Vec::new();
    for paso in &plan.pasos {
        let paquete = repo.join(&paso.carpeta);
        match paso.ecosistema {
            "Flutter" => binarios.push(paquete.join(".quimera-deps/flutter/sdk/bin")),
            "uv" | "Poetry" => binarios.push(paquete.join(".venv/bin")),
            "Maven" if argv.first().is_some_and(|p| p == "mvn") => {
                argv.retain(|a| !a.starts_with("-Dmaven.repo.local="));
                argv.push(format!(
                    "-Dmaven.repo.local={}",
                    paquete.join(".quimera-deps/maven/repo").display()
                ));
            }
            _ => {}
        }
    }
    binarios.retain(|p| p.is_dir());
    if !binarios.is_empty() {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let path = std::env::join_paths(binarios.into_iter().chain(std::env::split_paths(&path)))
            .map_err(|e| e.to_string())?;
        entorno.push(("PATH".into(), path.to_string_lossy().into_owned()));
    }
    Ok(entorno)
}
