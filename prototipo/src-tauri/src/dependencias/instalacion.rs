//! Preparación del contenido recién implementado, con el permiso de Nueva app.
use fiber_rs::{
    agents::{ConfigAgentes, EjecutorAgentes, ejecutor_desde_env},
    evidence::EvidenciaCorrida,
    isolation::{
        Aislamiento, CanalSalida, ModoAislamiento, SalidaAislada, SolicitudAislada,
        aislamiento_nativo,
    },
    mission::ManifiestoMision,
    preparacion,
    runner::EjecutorMision,
    safe_git::git_seguro_crudo,
};
use std::{
    collections::HashMap,
    fs,
    path::Path,
    sync::{Arc, atomic::AtomicBool},
};

pub(super) fn usar_preparador(repo: &Path, commit: &str, data: &Path) -> Result<bool, String> {
    let permiso = super::leer_permiso(&super::ruta_permiso(repo, data)?)?;
    if !permiso.automatico {
        return Ok(false);
    }
    if let Ok(estado) = preparacion::estado(repo, commit, Some(data)) {
        if estado.presente {
            // Los planes personalizados y los que ya autorizaron código conservan su ruta.
            let con_codigo = estado.aprobado
                && super::planificar(repo, commit)
                    .is_ok_and(|p| p.pasos.iter().any(|paso| paso.ejecuta_codigo_al_instalar));
            if estado.hash != permiso.hash_generado || con_codigo {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn plan(repo: &Path) -> Result<dependencias_rs::Plan, String> {
    // Incluye archivos aún sin commit; omite enlaces y artefactos de instalaciones anteriores.
    let archivos = git_seguro_crudo(
        repo,
        &[
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ],
    )?;
    let rutas: Vec<_> = archivos
        .split_terminator('\0')
        .filter(|ruta| {
            fiber_rs::scope_audit::ruta_sin_enlaces(repo, ruta).is_ok_and(|p| p.is_file())
        })
        .collect();
    dependencias_rs::planificar_app(
        rutas,
        |dir| {
            fs::read_to_string(repo.join(dir).join("pubspec.yaml")).is_ok_and(|yaml| {
                yaml.lines()
                    .any(|l| l.trim() == "sdk: flutter" || l.trim() == "flutter:")
            })
        },
        std::env::var_os("PATH").as_deref(),
    )
}

fn preparar(repo: &Path) -> Result<Option<preparacion::InstalacionAutorizada>, String> {
    let plan = plan(repo)?;
    if plan.pasos.is_empty() {
        return Ok(None);
    }
    if !plan.faltantes.is_empty() {
        return Err(plan.faltantes.join(" "));
    }
    if plan.pasos.iter().any(|p| p.ejecuta_codigo_al_instalar) {
        return Err("El plan requiere revisión porque puede ejecutar código al instalar. Revisa el plan en Apps y permite la instalación.".into());
    }
    // La autorización cubre el catálogo sin scripts, nunca comandos escritos por el agente.
    // info/exclude pertenece al directorio común de Git también en los worktrees.
    // Las exclusiones de artefactos no cambian el .gitignore del proyecto.
    let _cambio = super::CAMBIO.lock().unwrap_or_else(|e| e.into_inner());
    let common = git_seguro_crudo(
        repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    let ignore = fiber_rs::scope_audit::ruta_sin_enlaces(
        Path::new(common.trim()),
        "info/exclude",
    )?;
    let anterior = match fs::read_to_string(&ignore) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e.to_string()),
    };
    let actualizado = plan.gitignore(&anterior);
    if actualizado != anterior {
        fs::create_dir_all(ignore.parent().ok_or("Git no tiene directorio info")?)
            .map_err(|e| e.to_string())?;
        fs::write(ignore, actualizado).map_err(|e| e.to_string())?;
    }
    Ok(Some(preparacion::InstalacionAutorizada {
        plan: serde_json::from_slice(&plan.castor_json()?).map_err(|e| e.to_string())?,
        archivos: plan.archivos_instalacion(),
    }))
}

pub(super) fn ejecutar_fase(
    m: &ManifiestoMision,
    run_id: &str,
    cancelar: &Arc<AtomicBool>,
    env: &HashMap<String, String>,
    data: &Path,
) -> Result<EvidenciaCorrida, String> {
    let repo = Path::new(&m.project.repo);
    if !super::es_copia_fase(repo, data, run_id)? {
        return Err(
            "PREPARACION_FALLIDA: la instalación requiere una copia de fase de Quimera".into(),
        );
    }
    ejecutor_desde_env(m.clone(), env)?;
    let config = ConfigAgentes::desde_env(env, repo.to_path_buf())?;
    let comando = m
        .project
        .test_command
        .clone()
        .filter(|c| !c.trim().is_empty())
        .or_else(|| fiber_rs::evidencia_fase::plan(m).and_then(|f| f.comando_pruebas));
    let argv = comando
        .map(|c| fiber_rs::trusted_runner::argv_pruebas(&c))
        .transpose()?
        .unwrap_or_default();
    let aislamiento = EntornoAutomatico {
        nativo: Arc::from(aislamiento_nativo()),
        alcance: m.authorized_files.clone(),
    };
    EjecutorAgentes::nuevo(config, m.clone(), argv, true, Arc::new(aislamiento))
        .con_preparador_dependencias(Arc::new(preparar))
        .con_plantillas(
            env.get("ORCHESTOR_PLANTILLAS_DIR")
                .filter(|s| !s.is_empty())
                .map(Into::into),
        )
        .con_directorio_actividad(Some(data.to_path_buf()))
        .ejecutar(run_id, &m.project.id, &m.objective, cancelar)
}

struct EntornoAutomatico {
    nativo: Arc<dyn Aislamiento>,
    alcance: Vec<String>,
}

impl EntornoAutomatico {
    fn solicitud(&self, sol: &SolicitudAislada) -> Result<SolicitudAislada, String> {
        let [raiz] = sol.lectura_rx.as_slice() else {
            return Ok(sol.clone());
        };
        if sol.permitir_red
            || sol.modo != ModoAislamiento::ContenedorEstricto
            || !sol
                .env
                .iter()
                .any(|(k, v)| k == "TMPDIR" && Path::new(v) == raiz.join(".fiber-tmp"))
        {
            return Ok(sol.clone());
        }
        let plan = plan(raiz)?;
        if plan.pasos.is_empty() {
            return Ok(sol.clone());
        }
        let mut argv = vec![sol.programa.clone()];
        argv.extend(sol.args.clone());
        let (paso, sustituir, comando) =
            super::pruebas::preparar_comando(&plan, &self.alcance, argv);
        let mut adaptada = sol.clone();
        let es_canario =
            sol.programa == "/bin/sh" && sol.args.get(2).is_some_and(|a| a == "canary");
        if !es_canario {
            let (programa, args) = comando.split_first().ok_or("No hay comando de pruebas")?;
            adaptada.programa = programa.clone();
            adaptada.args = args.to_vec();
        }
        Ok(super::pruebas::EntornoPruebas {
            nativo: aislamiento_nativo(),
            paso,
            sustituir,
        }
        .solicitud(&adaptada))
    }
}

impl Aislamiento for EntornoAutomatico {
    fn nombre(&self) -> &'static str {
        self.nativo.nombre()
    }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        self.nativo.ejecutar(&self.solicitud(sol)?)
    }
    fn ejecutar_cancelable(
        &self,
        sol: &SolicitudAislada,
        cancelar: &AtomicBool,
    ) -> Result<SalidaAislada, String> {
        self.nativo
            .ejecutar_cancelable(&self.solicitud(sol)?, cancelar)
    }
    fn ejecutar_cancelable_con_lineas(
        &self,
        sol: &SolicitudAislada,
        cancelar: &AtomicBool,
        linea: &(dyn Fn(CanalSalida, &str) + Send + Sync),
    ) -> Result<SalidaAislada, String> {
        self.nativo
            .ejecutar_cancelable_con_lineas(&self.solicitud(sol)?, cancelar, linea)
    }
}

#[cfg(test)]
mod tests;
