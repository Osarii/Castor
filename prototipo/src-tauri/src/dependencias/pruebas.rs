//! Conserva el sandbox de Fiber y ubica la caché en la copia que ejecuta cada prueba.
use dependencias_rs::{Paso, Plan};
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
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, atomic::AtomicBool},
};

pub(crate) fn plan_aprobado(
    repo: &Path,
    commit: &str,
    data: &Path,
) -> Result<Option<Plan>, String> {
    // Los errores de un castor.json sin aprobar siguen su camino habitual en Fiber.
    let Ok(estado) = preparacion::estado(repo, commit, Some(data)) else {
        return Ok(None);
    };
    if !estado.presente || !estado.aprobado {
        return Ok(None);
    }
    let Ok(plan) = super::planificar(repo, commit) else {
        return Ok(None);
    };
    if !estado
        .preparacion
        .iter()
        .map(String::as_str)
        .eq(plan.pasos.iter().map(|p| p.instalar.as_str()))
    {
        return Ok(None);
    }
    if !plan.faltantes.is_empty() {
        return Err(plan.faltantes.join(" "));
    }
    Ok(Some(plan))
}

pub(crate) fn entorno(pasos: &[Paso], cwd: &Path, raiz: &Path) -> Vec<(String, String)> {
    let mut vars = std::collections::BTreeMap::new();
    let mut pasos: Vec<_> = pasos.iter().collect();
    pasos.sort_by_key(|p| (cwd.starts_with(raiz.join(&p.carpeta)), p.carpeta.len()));
    for paso in pasos {
        for &(clave, ruta) in &paso.entorno_pruebas {
            let valor = match ruta.strip_prefix('!') {
                Some(literal) => literal.to_owned(),
                None => raiz
                    .join(&paso.carpeta)
                    .join(ruta)
                    .to_string_lossy()
                    .into_owned(),
            };
            vars.insert(clave.to_owned(), valor);
        }
    }
    vars.into_iter().collect()
}

pub(crate) fn ejecutar_fase(
    m: &ManifiestoMision,
    run_id: &str,
    cancelar: &Arc<AtomicBool>,
    env: &HashMap<String, String>,
    data: &Path,
) -> Result<EvidenciaCorrida, String> {
    if !fiber_rs::dependencias_stack::instalacion_en_fase() {
        fiber_rs::dependencias_stack::reutilizar_modulos_principal(Path::new(&m.project.repo))?;
        return fiber_rs::despacho_real::ejecutar_manifiesto_real(m.clone(), run_id, cancelar, env);
    }
    let repo = Path::new(&m.project.repo);
    let data = env
        .get("ORCHESTOR_DATA_DIR")
        .filter(|s| !s.is_empty())
        .map(Path::new)
        .unwrap_or(data);
    if super::instalacion::usar_preparador(repo, &m.project.base_commit, data)? {
        return super::instalacion::ejecutar_fase(m, run_id, cancelar, env, data);
    }
    let Some(plan) = plan_aprobado(repo, &m.project.base_commit, data)? else {
        return fiber_rs::despacho_real::ejecutar_manifiesto_real(m.clone(), run_id, cancelar, env);
    };
    if plan.pasos.is_empty() {
        return fiber_rs::despacho_real::ejecutar_manifiesto_real(m.clone(), run_id, cancelar, env);
    }
    ejecutor_desde_env(m.clone(), env)?;
    let config = ConfigAgentes::desde_env(env, repo.to_path_buf())?;
    let declarado = m
        .project
        .test_command
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            fiber_rs::evidencia_fase::plan(m)
                .and_then(|f| f.comando_pruebas)
                .filter(|s| !s.trim().is_empty())
        });
    let argv = match declarado.as_deref() {
        Some(comando) => fiber_rs::trusted_runner::argv_pruebas(comando)?,
        None => fiber_rs::contexto_proyecto::comando_pruebas(repo)
            .and_then(|c| fiber_rs::trusted_runner::argv_pruebas(&c).ok())
            .unwrap_or_default(),
    };
    let (paso, sustituir, comando) = preparar_comando(&plan, &m.authorized_files, argv);
    let aislamiento = EntornoPruebas {
        nativo: aislamiento_nativo(),
        paso,
        sustituir,
    };
    // Fiber reserva este argv para el cuerpo de pruebas. El adaptador cambia el ejecutable
    // solo en esa solicitud y deja que Fiber valide la huella y ejecute su canario habitual.
    EjecutorAgentes::nuevo(config, m.clone(), comando, true, Arc::new(aislamiento))
        .con_plantillas(
            env.get("ORCHESTOR_PLANTILLAS_DIR")
                .filter(|s| !s.is_empty())
                .map(PathBuf::from),
        )
        .con_directorio_actividad(Some(data.to_path_buf()))
        .ejecutar(run_id, &m.project.id, &m.objective, cancelar)
}

pub(super) fn preparar_comando(plan: &Plan, alcance: &[String], mut argv: Vec<String>) -> (Paso, bool, Vec<String>) {
    let mut paso = elegir_paso(&plan.pasos, alcance, &argv);
    let python = argv.first().is_some_and(|bin| bin == "python3")
        && matches!(paso.ecosistema, "uv" | "Poetry");
    if python {
        if let Some(i) = paso.argv_pruebas.iter().position(|a| a == "python") {
            paso.argv_pruebas.truncate(i + 1);
            paso.argv_pruebas.extend(argv.iter().skip(1).cloned());
        }
    }
    let mantener = mismo_ejecutor(&paso, &argv)
        && !python
        && !(paso.ecosistema == "npm" && argv.first().is_some_and(|a| a == "npm"));
    if mantener {
        match paso.ecosistema {
            "Cargo" | "Gradle" if !argv.iter().any(|a| a == "--offline") => {
                argv.push("--offline".into())
            }
            ".NET" if !argv.iter().any(|a| a == "--no-restore") => argv.push("--no-restore".into()),
            "Maven" => {
                if !argv.iter().any(|a| a == "-o" || a == "--offline") {
                    argv.push("-o".into());
                }
                argv.retain(|a| !a.starts_with("-Dmaven.repo.local="));
                argv.push("-Dmaven.repo.local=.quimera-deps/maven/repo".into());
            }
            _ => {}
        }
    }
    let comando = if mantener { argv } else { vec!["false".into()] };
    (paso, !mantener, comando)
}

fn mismo_ejecutor(paso: &Paso, argv: &[String]) -> bool {
    let bin = argv.first().map(String::as_str);
    match paso.ecosistema {
        "npm" => matches!(bin, Some("npm" | "node")),
        "uv" | "Poetry" => {
            matches!(bin, Some("python3")) || paso.argv_pruebas.first() == argv.first()
        }
        _ => paso.argv_pruebas.first().is_some() && paso.argv_pruebas.first() == argv.first(),
    }
}

fn elegir_paso(pasos: &[Paso], alcance: &[String], argv: &[String]) -> Paso {
    pasos
        .iter()
        .max_by_key(|p| {
            let coincide = alcance.iter().any(|r| {
                !p.carpeta.is_empty()
                    && (r == &p.carpeta
                        || r.strip_prefix(&p.carpeta)
                            .is_some_and(|s| s.starts_with('/')))
            });
            (
                coincide,
                mismo_ejecutor(p, argv),
                coincide.then_some(p.carpeta.len()),
                p.carpeta.is_empty(),
            )
        })
        .expect("se comprobó que el plan tiene pasos")
        .clone()
}

pub(super) struct EntornoPruebas {
    pub(super) nativo: Box<dyn Aislamiento>,
    pub(super) paso: Paso,
    pub(super) sustituir: bool,
}

impl EntornoPruebas {
    pub(super) fn solicitud(&self, sol: &SolicitudAislada) -> SolicitudAislada {
        let mut sol = sol.clone();
        let [raiz] = sol.lectura_rx.as_slice() else {
            return sol;
        };
        let tmp = raiz.join(".fiber-tmp");
        if sol.modo == ModoAislamiento::ContenedorEstricto
            && !sol.permitir_red
            && sol
                .env
                .iter()
                .any(|(k, v)| k == "TMPDIR" && Path::new(v) == tmp)
        {
            let cwd = if self.sustituir || sol.cwd == *raiz {
                raiz.join(&self.paso.carpeta)
            } else {
                sol.cwd.clone()
            };
            sol.env
                .extend(entorno(std::slice::from_ref(&self.paso), &cwd, raiz));
            if self.sustituir && sol.programa == "false" && sol.args.is_empty() {
                if let Some((programa, args)) = self.paso.argv_pruebas.split_first() {
                    sol.programa = programa.clone();
                    sol.args = args.to_vec();
                }
            }
            // El aislamiento nativo encuentra y protege el Git común desde la raíz.
            // Los argumentos del comando quedan como datos, incluso al cambiar de carpeta.
            sol.cwd = raiz.clone();
            let es_canario =
                sol.programa == "/bin/sh" && sol.args.get(2).is_some_and(|a| a == "canary");
            if cwd != *raiz && !es_canario {
                let mut args = vec![
                    "-c".into(),
                    r#"cd "$1" && shift && exec "$@""#.into(),
                    "quimera-pruebas".into(),
                    cwd.to_string_lossy().into_owned(),
                    sol.programa,
                ];
                args.append(&mut sol.args);
                sol.programa = "/bin/sh".into();
                sol.args = args;
            }
        }
        sol
    }
}

impl Aislamiento for EntornoPruebas {
    fn nombre(&self) -> &'static str {
        self.nativo.nombre()
    }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        self.nativo.ejecutar(&self.solicitud(sol))
    }
    fn ejecutar_cancelable(
        &self,
        sol: &SolicitudAislada,
        cancelar: &AtomicBool,
    ) -> Result<SalidaAislada, String> {
        self.nativo
            .ejecutar_cancelable(&self.solicitud(sol), cancelar)
    }
    fn ejecutar_cancelable_con_lineas(
        &self,
        sol: &SolicitudAislada,
        cancelar: &AtomicBool,
        linea: &(dyn Fn(CanalSalida, &str) + Send + Sync),
    ) -> Result<SalidaAislada, String> {
        self.nativo
            .ejecutar_cancelable_con_lineas(&self.solicitud(sol), cancelar, linea)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_pruebas_reutilizan_la_cache_del_candidato_y_mantienen_su_aislamiento() {
        let plan = dependencias_rs::planificar(["backend/Cargo.lock"], |_| false, None).unwrap();
        let adaptador = EntornoPruebas {
            nativo: aislamiento_nativo(),
            paso: plan.pasos[0].clone(),
            sustituir: true,
        };
        let raiz = PathBuf::from("/candidato");
        let sol = SolicitudAislada {
            limpiar_descendientes: false,
            programa: "false".into(),
            args: vec![],
            cwd: raiz.clone(),
            lectura_rx: vec![raiz.clone()],
            escritura_rw: vec![raiz.clone()],
            denegadas: vec![],
            permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto,
            permitir_llavero_agy: false,
            env: vec![("TMPDIR".into(), "/candidato/.fiber-tmp".into())],
            timeout_ms: None,
            silence_timeout_ms: None,
        };
        let prueba = adaptador.solicitud(&sol);
        assert!(!prueba.permitir_red);
        assert_eq!(prueba.cwd, raiz);
        assert_eq!(prueba.escritura_rw, sol.escritura_rw);
        assert_eq!(
            &prueba.args[3..],
            ["/candidato/backend", "cargo", "test", "--offline"]
        );
        assert!(prueba.env.contains(&(
            "CARGO_HOME".into(),
            "/candidato/backend/.quimera-deps/cargo".into()
        )));
        let mut instalacion = sol;
        instalacion.permitir_red = true;
        assert_eq!(adaptador.solicitud(&instalacion).args, Vec::<String>::new());
    }
}
