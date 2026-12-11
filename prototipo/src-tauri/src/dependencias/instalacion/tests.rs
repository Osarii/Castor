use super::*;
use fiber_rs::{
    agents::ConfigAgentes,
    fases_git::FaseWorktree,
    isolation::{Aislamiento, SalidaAislada, SolicitudAislada},
    safe_git::inicializar_repo_desechable,
};
use std::sync::Mutex;

struct Simulado {
    autorizado: bool,
    lock_ilegible: bool,
    fallo: usize,
    eventos: Mutex<Vec<String>>,
}

impl Aislamiento for Simulado {
    fn nombre(&self) -> &'static str {
        "dependencias-simuladas"
    }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        let mut eventos = self.eventos.lock().unwrap();
        let mut salida = SalidaAislada {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
        };
        if sol.programa == "/bin/sh" && sol.args.iter().any(|a| a.contains("bun install")) {
            assert!(sol.permitir_red);
            assert!(sol.args[1].contains("--ignore-scripts"));
            assert!(!sol.args[1].contains("--frozen-lockfile"));
            assert!(sol.cwd.join("package.json").is_file());
            eventos.push("instalar".into());
            if self.fallo == eventos.iter().filter(|e| *e == "instalar").count() {
                salida.exit_code = 1;
                salida.stderr = "No hay conexión al registro de paquetes".into();
            } else {
                fs::create_dir_all(sol.cwd.join("node_modules/react")).unwrap();
                fs::write(
                    sol.cwd.join("bun.lock"),
                    "lock generado por el ejecutor simulado",
                )
                .unwrap();
            }
        } else if sol.programa == "bun" {
            assert!(!sol.permitir_red);
            assert_eq!(sol.cwd.join("node_modules/react").is_dir(), self.autorizado);
            eventos.push("pruebas".into());
            salida.stdout = "1 pass\n0 fail".into();
        } else {
            let prompt = sol.args.last().unwrap();
            if prompt.starts_with("Genera el plan") {
                salida.stdout = serde_json::json!({"result":r#"{"instrucciones_por_agente":{"uno":"Construir app"}}"#}).to_string();
            } else if sol.programa == "fake-codex" {
                eventos.push("implementar".into());
                assert_eq!(
                    prompt.contains("No escribas lockfiles a mano"),
                    self.autorizado
                );
                fs::write(
                    sol.cwd.join("package.json"),
                    r#"{"name":"mini","dependencies":{"react":"19.0.0"}}"#,
                )
                .unwrap();
                if self.lock_ilegible {
                    fs::write(sol.cwd.join("bun.lock"), "esto no es un lockfile").unwrap();
                }
                salida.stdout = r#"{"changed_files":["package.json"]}"#.into();
            } else {
                eventos.push("auditar".into());
                if self.autorizado {
                    assert!(sol.cwd.join("node_modules/react").is_dir());
                    assert_eq!(
                        fs::read_to_string(sol.cwd.join("bun.lock")).unwrap(),
                        "lock generado por el ejecutor simulado"
                    );
                }
                // Bloquear termina la prueba sin necesitar la lectura MCP de un auditor real.
                salida.stdout = serde_json::json!({"result":r#"{"verdict":"BLOCK","findings":[{"file":"package.json","message":"Fin de la simulación"}]}"#}).to_string();
            }
        }
        Ok(salida)
    }
}

fn correr(autorizado: bool, lock_ilegible: bool, fallo: usize) -> (EvidenciaCorrida, Vec<String>) {
    let tmp = std::env::temp_dir().join(format!("instalar-app-{}", uuid::Uuid::new_v4()));
    let repo = tmp.join("repo");
    let data = tmp.join("datos/fiber");
    let base = inicializar_repo_desechable(&repo).unwrap();
    fs::create_dir_all(&data).unwrap();
    let tmp = tmp.canonicalize().unwrap();
    let repo = repo.canonicalize().unwrap();
    let data = data.canonicalize().unwrap();
    let run = uuid::Uuid::new_v4().to_string();
    let fase = FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
    let ruta_fase = fase.ruta().canonicalize().unwrap();
    let permiso = crate::dependencias::ruta_permiso(&repo, &data).unwrap();
    crate::dependencias::guardar_permiso(
        &permiso,
        &crate::dependencias::Permiso {
            automatico: autorizado,
            hash_generado: None,
        },
    )
    .unwrap();
    let m: ManifiestoMision = serde_json::from_value(serde_json::json!({
        "schema":"orchestor.mission/v1", "project":{"id":"mini","repo":ruta_fase,"base_commit":base,"test_command":"bun test"},
        "objective":"Construir app", "assignments":[{"id":"uno","agent":"codex","write_scope":["**"]}],
        "authorized_files":["**"], "budget":{"max_provider_invocations":12,"max_repairs":4}
    })).unwrap();
    let config = ConfigAgentes {
        claude_bin: "fake-claude".into(),
        codex_bin: "fake-codex".into(),
        agy_bin: "fake-agy".into(),
        home_dir: tmp.clone(),
        codex_home: tmp.join("codex"),
        claude_config_dir: tmp.join("claude"),
        agy_home: tmp.join("agy"),
        worktree: ruta_fase.clone(),
        permitir_llavero_agy: false,
    };
    let simulado = Arc::new(Simulado {
        autorizado,
        lock_ilegible,
        fallo,
        eventos: Mutex::default(),
    });
    let usar = usar_preparador(&ruta_fase, &m.project.base_commit, &data).unwrap();
    assert_eq!(usar, autorizado);
    let aislamiento: Arc<dyn Aislamiento> = if usar {
        Arc::new(EntornoAutomatico {
            nativo: simulado.clone(),
            alcance: vec!["**".into()],
        })
    } else {
        simulado.clone()
    };
    let mut ejecutor = EjecutorAgentes::nuevo(
        config,
        m,
        vec!["bun".into(), "test".into()],
        false,
        aislamiento,
    );
    if usar {
        ejecutor = ejecutor.con_preparador_dependencias(Arc::new(preparar));
    }
    let evidencia = ejecutor
        .ejecutar(
            &run,
            "mini",
            "Construir app",
            &Arc::new(AtomicBool::new(false)),
        )
        .unwrap();
    let eventos = simulado.eventos.lock().unwrap().clone();
    if autorizado && fallo == 0 {
        assert!(fase.ruta().join("node_modules/react").is_dir());
        assert_eq!(
            fs::read_to_string(fase.ruta().join("bun.lock")).unwrap(),
            "lock generado por el ejecutor simulado"
        );
        assert!(evidencia.file_diffs.iter().any(|d| d.path == "bun.lock"));
    }
    fase.eliminar_todo(&data);
    fs::remove_dir_all(tmp).unwrap();
    (evidencia, eventos)
}

#[test]
fn instala_en_la_fase_y_el_candidato_antes_de_probar_y_auditar() {
    let (_, eventos) = correr(true, false, 0);
    assert_eq!(
        eventos,
        ["implementar", "instalar", "instalar", "pruebas", "auditar"]
    );
}

#[test]
fn sin_autorizacion_no_genera_plan_ni_instala() {
    let (_, eventos) = correr(false, false, 0);
    assert_eq!(eventos, ["implementar", "pruebas", "auditar"]);
}

#[test]
fn regenera_el_lock_ilegible_sin_reparaciones() {
    let (_, eventos) = correr(true, true, 0);
    assert_eq!(
        eventos,
        ["implementar", "instalar", "instalar", "pruebas", "auditar"]
    );
}

#[test]
fn falla_la_preparacion_sin_pruebas_auditoria_ni_reparaciones() {
    let (evidencia, eventos) = correr(true, false, 1);
    assert_eq!(eventos, ["implementar", "instalar"]);
    assert_eq!(evidencia.reason.as_deref(), Some("PREPARACION_FALLIDA"));
    let error = evidencia.error.unwrap();
    assert!(
        error.contains("No se pudieron instalar las dependencias:"),
        "{error}"
    );
    assert!(error.contains("No hay conexión"), "{error}");
}

#[test]
fn el_adaptador_automatico_reutiliza_la_cache_de_cargo_y_conserva_las_pruebas_sin_red() {
    let repo = std::env::temp_dir().join(format!("cache-pruebas-{}", uuid::Uuid::new_v4()));
    inicializar_repo_desechable(&repo).unwrap();
    fs::write(
        repo.join("Cargo.toml"),
        "[package]\nname='mini'\nversion='0.1.0'\n",
    )
    .unwrap();
    let sol = SolicitudAislada {
        programa: "cargo".into(),
        args: vec!["test".into()],
        cwd: repo.clone(),
        lectura_rx: vec![repo.clone()],
        escritura_rw: vec![repo.clone()],
        denegadas: vec![],
        permitir_red: false,
        permitir_llavero_agy: false,
        modo: ModoAislamiento::ContenedorEstricto,
        env: vec![(
            "TMPDIR".into(),
            repo.join(".fiber-tmp").to_string_lossy().into_owned(),
        )],
        timeout_ms: None,
        silence_timeout_ms: None,
    };
    let adaptador = EntornoAutomatico {
        nativo: Arc::from(aislamiento_nativo()),
        alcance: vec!["**".into()],
    };
    let adaptada = adaptador.solicitud(&sol).unwrap();
    assert_eq!(adaptada.programa, "cargo");
    assert_eq!(adaptada.args, ["test", "--offline"]);
    assert!(!adaptada.permitir_red);
    assert!(
        adaptada.env.contains(&(
            "CARGO_HOME".into(),
            repo.join(".quimera-deps/cargo")
                .to_string_lossy()
                .into_owned()
        ))
    );
    fs::remove_dir_all(repo).unwrap();
}

#[test]
fn el_fallo_al_instalar_en_el_candidato_tampoco_gasta_reparaciones() {
    let (evidencia, eventos) = correr(true, false, 2);
    assert_eq!(eventos, ["implementar", "instalar", "instalar"]);
    assert_eq!(evidencia.reason.as_deref(), Some("PREPARACION_FALLIDA"));
    assert!(
        evidencia
            .error
            .unwrap()
            .contains("No se pudieron instalar las dependencias:")
    );
}
