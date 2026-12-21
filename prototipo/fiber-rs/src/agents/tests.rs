use super::*;

#[test]
fn retomar_con_comando_invalido_audita_y_espera_aprobacion() {
    verificar_reanudacion_con_cupos(false);
}

#[test]
fn retomar_sin_cuota_del_auditor_espera_y_conserva_el_checkpoint() {
    verificar_reanudacion_con_cupos(true);
}

fn verificar_reanudacion_con_cupos(auditor_sin_cuota: bool) {
    use crate::cerebro::cupos;
    use crate::fases_git::FaseWorktree;
    use crate::objetivos::{EstadoTarea, NuevoObjetivo};
    use crate::objetivos_store::{ObjetivosStore, StorePorOperacion};
    use std::{fs, sync::atomic::{AtomicUsize, Ordering}};

    #[derive(Default)]
    struct SoloAuditor(AtomicUsize);
    impl Aislamiento for SoloAuditor {
        fn nombre(&self) -> &'static str { "prueba-reanudacion" }
        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            self.0.fetch_add(1, Ordering::SeqCst);
            assert_eq!(sol.programa, "fake-codex");
            let prompt = sol.args.last().unwrap();
            assert!(prompt.contains("Pruebas no ejecutables:") && prompt.contains("+contenido del candidato"), "{prompt}");
            Ok(SalidaAislada {
                exit_code: 0,
                stdout: json!({"verdict":"PASS", "comparacion_fase":"Diff revisado, pruebas pendientes",
                    "reviewed_files":["candidato.txt"], "findings":[]}).to_string(),
                stderr: String::new(),
            })
        }
    }

    let cfg = cfg_prueba();
    let raiz = cfg.home_dir.parent().unwrap().to_path_buf();
    let data = raiz.join("datos");
    let base = crate::safe_git::inicializar_repo_desechable(&cfg.worktree).unwrap();
    let run = Uuid::new_v4().to_string();
    let fase = FaseWorktree::crear(&data, &cfg.worktree, &run, &base).unwrap();
    fs::write(fase.ruta().join("candidato.txt"), "contenido del candidato\n").unwrap();
    let manifiesto: ManifiestoMision = serde_json::from_value(json!({
        "schema":"orchestor.mission/v1", "objective":"Crear candidato",
        "project":{"id":"p","repo":cfg.worktree,"base_commit":base,"test_command":"bun test && bun test"},
        "supervisor":"claude", "auditor":"codex",
        "assignments":[{"id":"a","agent":"claude","write_scope":["candidato.txt"]}],
        "authorized_files":["candidato.txt"],
        "datos_proyecto":{"plan_fase":{"id":"fase","titulo":"Crear candidato","area":"otro",
            "detalle":"Crear el archivo de la fase","archivos":["candidato.txt"]}}
    })).unwrap();
    let motivo = resolver_comando_pruebas_manifiesto(&manifiesto).unwrap_err();
    let mut m_fase = manifiesto.clone();
    m_fase.project.repo.clone_from(&fase.ruta);
    let (meta, _) = crate::fase_silencio::metadato_mision(&m_fase).unwrap().unwrap();
    let plan = crate::mission_orchestration::PlanSupervisor { instrucciones_por_agente: Default::default() };
    crate::fase_silencio::guardar(&meta, &fase, &m_fase, 0, &plan).unwrap();
    let checkpoint = crate::fase_silencio::checkpoint(&data, &fase).unwrap().unwrap();
    let entrada: NuevoObjetivo = serde_json::from_value(json!({
        "solicitud_id":Uuid::new_v4().to_string(), "titulo":"Prueba de reanudación",
        "tareas":[{"id":"fase","criterio":"Crear candidato","revision_manual":true,
            "variantes":[{"agente":"claude","manifiesto":manifiesto}]}]
    })).unwrap();
    let mut obj = entrada.construir();
    obj.tareas[0].estado = EstadoTarea::EsperandoAprobacion;
    obj.tareas[0].checkpoint = Some(checkpoint.clone());
    let mut store = StorePorOperacion::nuevo(data.clone());
    store.crear(&obj).unwrap();
    let datos_cupos = data.join("cerebro");
    cupos::comando(&datos_cupos, "cupos_guardar", json!({"config":{"recordar":true,"escalera":{}}})).unwrap();
    let agotada = json!({"datos":{"primary":{"usedPercent":100}}});
    cupos::confirmar_lectura(&datos_cupos, "claude", &cfg.claude_config_dir, &agotada).unwrap();
    if auditor_sin_cuota {
        cupos::confirmar_lectura(&datos_cupos, "codex", &cfg.codex_home, &agotada).unwrap();
    }
    let aislamiento = Arc::new(SoloAuditor::default());
    let ejecutor = Arc::new(EjecutorAgentes::nuevo(cfg, manifiesto, vec![], false, aislamiento.clone())
        .con_directorio_actividad(Some(data.clone())));
    crate::autonomia::comando(&data, ejecutor.clone(), "aprobar_tarea",
        json!({"id":obj.id,"tarea":"fase","confirmado":true})).unwrap();
    let misiones = crate::misiones_activas::MisionesActivas::nueva(1);
    assert!(crate::autonomia::paso_objetivo(&mut store, ejecutor.as_ref(), &data, &misiones, &obj.id).unwrap());
    let tarea = store.obtener(&obj.id).unwrap().tareas.remove(0);
    assert_eq!(tarea.estado, EstadoTarea::EsperandoAprobacion, "{}", tarea.motivo);
    let conservado = tarea.checkpoint.unwrap();
    assert_eq!(conservado.archivos_tocados, checkpoint.archivos_tocados);
    assert_eq!(conservado.base_commit, checkpoint.base_commit);
    let nueva_fase = crate::fases_git::listar_fases(&data).pop().unwrap();
    assert_eq!(nueva_fase.run_id, conservado.run_id);
    assert_eq!(fs::read_to_string(nueva_fase.ruta().join("candidato.txt")).unwrap(), "contenido del candidato\n");
    m_fase.project.repo.clone_from(&nueva_fase.ruta);
    let (meta, _) = crate::fase_silencio::metadato_mision(&m_fase).unwrap().unwrap();
    assert!(crate::fase_silencio::cargar(&meta, &nueva_fase, &m_fase).unwrap().is_some());
    let ruta = crate::objetivo_resultado::ruta_resultado(&data, tarea.mision.as_deref().unwrap()).unwrap();
    let evidencia: EvidenciaCorrida = serde_json::from_slice(&fs::read(ruta).unwrap()).unwrap();
    if auditor_sin_cuota {
        assert!(tarea.motivo.starts_with("CEREBRO_CUPOS_ESPERA: codex sin cuota"), "{}", tarea.motivo);
        assert_eq!(tarea.intentos, 0);
        assert_eq!(evidencia.provider_invocations, 0);
        assert_eq!(aislamiento.0.load(Ordering::SeqCst), 0);
    } else {
        assert_eq!(evidencia.reason.as_deref(), Some("TESTS_NOT_EXECUTABLE"));
        assert!(tarea.motivo.contains(&motivo) && tarea.motivo.contains("Auditoría: PASS"), "{}", tarea.motivo);
        assert_eq!(evidencia.provider_invocations, 1);
        assert_eq!(aislamiento.0.load(Ordering::SeqCst), 1);
    }
    nueva_fase.eliminar_todo(&data);
    fs::remove_dir_all(raiz).unwrap();
}

    #[test]
    fn aplicar_config_modelo_respeta_argumentos_de_cada_agente() {
        let cfg = ConfigModelo { modelo: Some("model-x".into()), esfuerzo: Some("high".into()) };
        for (agente, mut args, expected) in [
            ("claude", vec!["-p".into(), "prompt".into()], vec!["--model", "model-x", "--effort", "high", "-p", "prompt"]),
            ("antigravity", vec!["-p".into(), "prompt".into()], vec!["--model", "model-x", "--effort", "high", "-p", "prompt"]),
            ("codex", vec!["exec".into(), "prompt".into()], vec!["exec", "-m", "model-x", "-c", "model_reasoning_effort=high", "prompt"]),
        ] {
            let mut sol = SolicitudAislada { limpiar_descendientes: false, programa: agente.into(), args: std::mem::take(&mut args), cwd: PathBuf::new(), lectura_rx: vec![], escritura_rw: vec![], permitir_red: false, modo: ModoAislamiento::ContenedorEstricto, denegadas: vec![], permitir_llavero_agy: false, env: vec![], timeout_ms: None, silence_timeout_ms: None };
            aplicar_modelo(&mut sol, agente, &cfg);
            assert_eq!(sol.args, expected.iter().map(|s| s.to_string()).collect::<Vec<_>>());
            assert_eq!(sol.args.last().map(String::as_str), Some("prompt"));
        }
    }

    #[test]
    fn config_vacia_no_cambia_args() {
        let mut sol = SolicitudAislada { limpiar_descendientes: false, programa: "claude".into(), args: vec!["-p".into(), "prompt".into()], cwd: PathBuf::new(), lectura_rx: vec![], escritura_rw: vec![], permitir_red: false, modo: ModoAislamiento::ContenedorEstricto, denegadas: vec![], permitir_llavero_agy: false, env: vec![], timeout_ms: None, silence_timeout_ms: None };
        let args = sol.args.clone();
        aplicar_modelo(&mut sol, "claude", &ConfigModelo::default());
        assert_eq!(sol.args, args);
    }

    #[test]
    fn proveedor_usa_directorio_de_cuenta_en_entorno_y_permisos() {
        let mut cfg = cfg_prueba();
        cfg.claude_config_dir = PathBuf::from("/tmp/cuenta-claude");
        cfg.agy_home = PathBuf::from("/tmp/cuenta-agy");
        let claude = construir_solicitud_rol(&cfg, "claude", RolAgente::Revision, "p").unwrap();
        assert!(claude.env.contains(&("CLAUDE_CONFIG_DIR".into(), "/tmp/cuenta-claude".into())));
        assert!(claude.escritura_rw.contains(&cfg.claude_config_dir));
        let cache = std::env::temp_dir();
        let agy = construir_solicitud_rol_con_cache(&cfg, "agy", RolAgente::Revision, "p", Some(cache.to_str().unwrap())).unwrap();
        assert!(agy.env.contains(&("HOME".into(), "/tmp/cuenta-agy".into())));
        assert!(agy.env.iter().any(|(key, value)| key == "HOME" && value == "/tmp/cuenta-agy"));
        assert!(!agy.env.iter().any(|(key, _)| key == "GEMINI_CLI_HOME" || key.starts_with("ANTIGRAVITY_")));
        cfg.agy_home = crate::cuentas_agente::AlmacenCuentas::para(&cache, &cfg.home_dir, crate::cuentas_agente::Proveedor::Agy)
            .ruta(crate::cuentas_agente::PREDETERMINADA).unwrap();
        let predeterminada = construir_solicitud_rol_con_cache(&cfg, "agy", RolAgente::Revision, "p", Some(cache.to_str().unwrap())).unwrap();
        assert!(predeterminada.env.contains(&("HOME".into(), cfg.home_dir.to_string_lossy().into_owned())));
        assert!(predeterminada.lectura_rx.contains(&cfg.home_dir.join(".gemini")));
        assert!(!predeterminada.lectura_rx.contains(&cfg.home_dir.join(".gemini/.gemini")));
    }

    #[test]
    fn agy_puede_compilar_rust_con_las_crates_del_home_real() {
        let mut cfg = cfg_prueba();
        cfg.agy_home = PathBuf::from("/tmp/cuenta-agy");
        let agy = construir_solicitud_rol(&cfg, "agy", RolAgente::Implementacion, "p").unwrap();
        let ajustes: serde_json::Value = serde_json::from_str(&agy.args[agy.args.iter().position(|a| a == "--settings").unwrap() + 1]).unwrap();
        let permitidos = ajustes["permissions"]["allow"].as_array().unwrap();
        for comando in ["cargo test", "cargo check", "cargo build", "bun test"] {
            assert!(permitidos.contains(&format!("command({comando})").into()), "{comando}");
        }
        let valor = |clave: &str| agy.env.iter().find(|(k, _)| k == clave).map(|(_, v)| v.clone());
        assert_eq!(valor("HOME").as_deref(), Some("/tmp/cuenta-agy"));
        assert_eq!(valor("CARGO_HOME"), Some(cfg.home_dir.join(".cargo").to_string_lossy().into_owned()));
        assert_eq!(valor("RUSTUP_HOME"), Some(cfg.home_dir.join(".rustup").to_string_lossy().into_owned()));
        assert_eq!(valor("GIT_CONFIG_GLOBAL").as_deref(), Some("/dev/null"));
        assert!(!valor("XDG_CONFIG_HOME").unwrap().starts_with(&*cfg.home_dir.to_string_lossy()));
        for ruta in [".cargo/registry", ".rustup"] { assert!(agy.lectura_rx.contains(&cfg.home_dir.join(ruta))); }
        assert!(!agy.escritura_rw.contains(&cfg.home_dir.join(".cargo")));
    }

    #[test]
    fn claude_declara_sesion_por_archivo_en_macos_y_cuenta_propia() {
        let mut cfg = cfg_prueba();
        cfg.claude_config_dir = cfg.home_dir.join(".claude");
        let env = entorno_claude(&cfg);
        assert_eq!(env.iter().any(|(k, _)| k == "CLAUDE_CONFIG_DIR"), cfg!(target_os = "macos"));
        cfg.claude_config_dir = PathBuf::from("/tmp/cuenta-claude");
        assert!(entorno_claude(&cfg).contains(&("CLAUDE_CONFIG_DIR".to_string(), "/tmp/cuenta-claude".to_string())));
    }

    #[test]
    fn el_ejecutor_reutilizado_trabaja_en_el_repo_de_cada_manifiesto() {
        let cfg = cfg_prueba();
        let manifiesto: ManifiestoMision = serde_json::from_value(serde_json::json!({
            "schema":"orchestor.mission/v1",
            "project":{"id":"p","repo":"fase-propia","base_commit":"a".repeat(40),"test_command":"true"},
            "objective":"o", "supervisor":"codex", "auditor":"claude",
            "assignments":[{"id":"a","agent":"codex","write_scope":["src/a.rs"]}],
            "authorized_files":["src/a.rs"],
            "budget":{"max_provider_invocations":3,"max_repairs":0,"timeout_per_invocation_ms":1000}
        })).unwrap();
        assert_eq!(config_para_manifiesto(&cfg, &manifiesto).worktree, PathBuf::from("fase-propia"));
    }

    #[test]
    fn claude_nunca_solicita_llavero_y_gravity_solo_con_opt_in() {
        let cfg = cfg_prueba();
        assert!(!construir_solicitud_claude_con_cache(&cfg, "p", Some(std::env::temp_dir().to_str().unwrap())).unwrap().permitir_llavero_agy);
        let env = HashMap::from([("HOME".into(), "/tmp".into()), ("ORCHESTOR_AGY_KEYCHAIN_CLI".into(), "1".into())]);
        assert!(ConfigAgentes::desde_env(&env, PathBuf::from("/tmp")).unwrap().permitir_llavero_agy);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn claude_solo_carga_token_de_archivo_privado_regular() {
        use std::fs;
        use std::os::unix::fs::{symlink, PermissionsExt};

        let cfg = cfg_prueba();
        fs::create_dir_all(&cfg.claude_config_dir).unwrap();
        let ruta = cfg.claude_config_dir.join(claude_oauth::ARCHIVO);
        let real = cfg.claude_config_dir.join("archivo-real");
        let token = "token-sintetico-de-prueba";
        let leer = || entorno_claude(&cfg).into_iter().find(|(k, _)| k == CLAUDE_OAUTH);
        assert!(leer().is_none());
        fs::write(&real, format!("  {token}\n")).unwrap();
        fs::set_permissions(&real, fs::Permissions::from_mode(0o600)).unwrap();
        symlink(&real, &ruta).unwrap();
        assert!(leer().is_none());
        fs::remove_file(&ruta).unwrap();
        fs::rename(&real, &ruta).unwrap();
        fs::set_permissions(&ruta, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(leer().is_none());
        fs::set_permissions(&ruta, fs::Permissions::from_mode(0o600)).unwrap();
        assert!(leer().is_some_and(|(_, v)| v == token));

        let cache = cfg.claude_config_dir.to_str().unwrap();
        let sol = construir_solicitud_claude_con_cache(&cfg, "p", Some(cache)).unwrap();
        assert!(!format!("{sol:?}").contains(token));
        fs::remove_dir_all(cfg.home_dir.parent().unwrap()).unwrap();
    }
    use crate::isolation::{CanalSalida, SalidaAislada};
    use uuid::Uuid;

    fn cfg_prueba() -> ConfigAgentes {
        let base = std::env::temp_dir().join(format!("fiber-rs-ag-{}", Uuid::new_v4()));
        ConfigAgentes {
            claude_bin: "fake-claude".into(),
            codex_bin: "fake-codex".into(),
            agy_bin: "fake-agy".into(),
            home_dir: base.join("home"),
            codex_home: base.join("codex-home"),
            claude_config_dir: base.join("claude-config"),
            agy_home: base.join("agy-home"),
            worktree: base.join("wt"),
            permitir_llavero_agy: false,
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn claude_solo_puede_escribir_en_cache_darwin() {
        let cfg = cfg_prueba();
        let sol = match construir_solicitud_claude(&cfg, "Objetivo") {
            Ok(sol) => sol,
            Err(error) => {
                assert!(error.starts_with("CLAUDE_CACHE_UNAVAILABLE:"));
                return;
            }
        };
        assert_eq!(sol.escritura_rw[0], std::fs::canonicalize(std::env::var_os("HOME").unwrap()).unwrap().join("Library/Caches"));
        assert!(sol.escritura_rw.contains(&cfg.claude_config_dir));
        assert!(!sol.escritura_rw.contains(&cfg.home_dir));
        assert!(!sol.escritura_rw.contains(&cfg.home_dir.join(".claude")));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn claude_y_agy_solicitan_directorio_usuario_darwin_pero_codex_no() {
        let cfg = cfg_prueba();
        let ruta = directorio_usuario_darwin_rw().unwrap();
        let claude = construir_solicitud_claude(&cfg, "Objetivo").unwrap();
        let agy = construir_solicitud_agy(&cfg, "Objetivo").unwrap();
        let codex = construir_solicitud_codex(&cfg, "Objetivo").unwrap();
        assert!(claude.escritura_rw.contains(&ruta));
        assert!(claude.env.contains(&(CLAUDE_TMPDIR.into(), ruta.to_string_lossy().into_owned())));
        assert!(agy.escritura_rw.contains(&ruta));
        assert!(!codex.escritura_rw.contains(&ruta));
        assert!([agy, codex].iter().all(|sol| sol.env.iter().all(|(k, _)| k != CLAUDE_TMPDIR)));
    }

    #[test]
    fn construye_invocacion_codex_con_codex_home_y_auth_json_rw() {
        let cfg = cfg_prueba();
        let sol = construir_solicitud_codex(&cfg, "Objetivo").unwrap();
        assert_eq!(sol.modo, if cfg!(target_os = "macos") { ModoAislamiento::NativoDelAgente } else { ModoAislamiento::ContenedorEstricto });
        assert!(sol.args.windows(2).any(|a| a == ["-c", "skills.include_instructions=false"]));
        assert!(sol.args.windows(2).any(|a| a == ["--sandbox", sandbox_propio_codex()]));
        assert_eq!(sandbox_propio_codex(), if cfg!(target_os = "macos") { "danger-full-access" } else { "workspace-write" });
        assert!(sol.escritura_rw.contains(&cfg.codex_home));
        assert!(sol.escritura_rw.contains(&cfg.codex_home.join("auth.json")));
        assert!(sol.escritura_rw.contains(&cfg.worktree));
        assert!(sol.env.iter().any(|(k, _)| k == "CODEX_HOME"));
        assert!(sol.env.iter().any(|(k, _)| k == "HOME"));
    }

    #[test]
    fn codex_limita_la_salida_de_herramientas() {
        let sol = construir_solicitud_codex(&cfg_prueba(), "Objetivo").unwrap();
        assert!(sol.args.windows(2).any(|a| a == ["-c", "tool_output_token_limit=2000"]));
    }

    #[test]
    fn codex_recibe_ai_agent_en_el_entorno_aislado() {
        let sol = construir_solicitud_codex(&cfg_prueba(), "Objetivo").unwrap();
        assert!(sol.env.iter().any(|(clave, valor)| clave == "AI_AGENT" && valor == "1"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn codex_solicita_rutas_autorizadas_sin_cache_darwin() {
        let cfg = cfg_prueba();
        let sol = construir_solicitud_codex(&cfg, "Objetivo").unwrap();
        assert_eq!(sol.escritura_rw, vec![cfg.worktree, cfg.codex_home.clone(), cfg.codex_home.join("auth.json")]);
        assert!(!sol.escritura_rw.contains(&cfg.home_dir));
    }

    #[test]
    fn construye_invocacion_agy_con_token_restringido() {
        let cfg = cfg_prueba();
        let sol = match construir_solicitud_agy(&cfg, "Objetivo") {
            Ok(sol) => sol,
            Err(error) => {
                assert!(error.starts_with("AGY_CACHE_UNAVAILABLE:"));
                return;
            }
        };
        assert_eq!(sol.modo, ModoAislamiento::TokenRestringidoAgy);
        assert!(sol.args.contains(&"--mode".to_string()));
        assert!(sol.args.contains(&"accept-edits".to_string()));
    }

    #[test]
    fn agy_incluye_permisos_seguros_en_settings_json() {
        let cfg = cfg_prueba();
        let sol = construir_solicitud_agy_con_cache(&cfg, "Objetivo", None).unwrap();
        let indice = sol.args.iter().position(|arg| arg == "--settings").unwrap();
        let settings: serde_json::Value = serde_json::from_str(&sol.args[indice + 1]).unwrap();
        let permitidos = settings["permissions"]["allow"].as_array().unwrap();
        for comando in ["ls", "pwd", "cat", "head", "tail", "grep", "git status", "git diff", "git log", "sleep", "bun test", "bun run build"] {
            assert!(permitidos.contains(&serde_json::Value::String(format!("command({comando})"))));
        }
        assert!(!permitidos.contains(&serde_json::Value::String("command(find)".to_string())));
        assert!(!sol.args.iter().any(|arg| arg == "--dangerously-skip-permissions"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn agy_escribe_solo_en_worktree_gemini_cache_y_directorio_usuario_darwin() {
        let cfg = cfg_prueba();
        let cache = match cache_darwin_rw("AGY") {
            Ok(cache) => cache,
            Err(error) => {
                assert!(construir_solicitud_agy(&cfg, "Objetivo").unwrap_err().starts_with("AGY_CACHE_UNAVAILABLE:"));
                assert!(error.starts_with("AGY_CACHE_UNAVAILABLE:"));
                return;
            }
        };
        let sol = construir_solicitud_agy(&cfg, "Objetivo").unwrap();
        assert_eq!(sol.escritura_rw, vec![cfg.worktree, cfg.agy_home.join(".gemini"), cache[0].clone(), directorio_usuario_darwin_rw().unwrap(), std::env::temp_dir()]);
        assert!(!sol.escritura_rw.contains(&cfg.home_dir));
        assert!(!sol.escritura_rw.contains(&cfg.home_dir.join(".ssh")));
    }

    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "ejecuta agy real con el sandbox Seatbelt de la solicitud de producción"]
    fn diagnostico_agy_real_en_sandbox() {
        let mut cfg = ConfigAgentes::desde_env(&std::env::vars().collect(), std::env::current_dir().unwrap()).unwrap();
        cfg.permitir_llavero_agy = std::env::var("ORCHESTOR_AGY_KEYCHAIN_CLI").as_deref() == Ok("1");
        let mut sol = construir_solicitud_agy(&cfg, "Responde únicamente: sandbox-ok").unwrap();
        sol.timeout_ms = Some(120_000);
        let salida = crate::isolation::macos::AislamientoMacOs.ejecutar(&sol).unwrap_or_else(|e| panic!("falló aislamiento agy: {e}"));
        eprintln!("exit_code={}\nstderr={}\nstdout={}", salida.exit_code, salida.stderr, salida.stdout);
        assert_eq!(salida.exit_code, 0);
        assert!(!salida.stdout.trim().is_empty());
    }

    #[test]
    fn ejecuta_flujo_completo_con_agentes_falsos_y_propaga_fallos() {
        use crate::mission::{AsignacionMision, PresupuestoManifiesto, ProyectoManifiesto};

        struct AislamientoOrquestado {
            veredicto: String,
        }
        impl Aislamiento for AislamientoOrquestado {
            fn nombre(&self) -> &'static str {
                "falso-orquestado"
            }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                if sol.programa == "/bin/sh" {
                    return Ok(SalidaAislada {
                        exit_code: 0,
                        stdout: "READ_OK\nTMP_OK\nOUTSIDE_DENIED\nNET_TRIED\nORCHESTOR_CANARY_V1\n".into(),
                        stderr: String::new(),
                    });
                }
                let prompt = sol.args.last().cloned().unwrap_or_default();
                let respuesta_auditor = if self.veredicto.starts_with('{') {
                    self.veredicto.clone()
                } else {
                    format!(r#"{{"verdict":"{}","findings":[],"reviewed_files":["src/a.js","src/b.js"]}}"#, self.veredicto)
                };
                if sol.programa == "fake-claude" && prompt.starts_with("Genera el plan") {
                    return Ok(SalidaAislada {
                        exit_code: 0,
                        stdout: r#"{"result":"{\"instrucciones_por_agente\":{}}"}"#.into(),
                        stderr: String::new(),
                    });
                }
                if sol.programa == "fake-claude" {
                    if prompt.contains("Responde SOLO JSON") {
                        return Ok(SalidaAislada {
                            exit_code: 0,
                            stdout: json!({"result": respuesta_auditor}).to_string(),
                            stderr: String::new(),
                        });
                    }
                    std::fs::create_dir_all(sol.cwd.join("src")).unwrap();
                    std::fs::write(sol.cwd.join("src/a.js"), "cambio claude").unwrap();
                    return Ok(SalidaAislada {
                        exit_code: 0,
                        stdout: r#"{"changed_files":["src/a.js"]}"#.into(),
                        stderr: String::new(),
                    });
                }
                if sol.programa == "fake-codex" {
                    std::fs::create_dir_all(sol.cwd.join("src")).unwrap();
                    std::fs::write(sol.cwd.join("src/b.js"), "cambio codex").unwrap();
                    return Ok(SalidaAislada {
                        exit_code: 0,
                        stdout: r#"{"changed_files":["src/b.js"]}"#.into(),
                        stderr: String::new(),
                    });
                }
                if sol.programa == "fake-agy" {
                    return Ok(SalidaAislada {
                        exit_code: 0,
                        stdout: json!({"result": respuesta_auditor}).to_string(),
                        stderr: String::new(),
                    });
                }
                if sol.programa == "fake-test" {
                    return Ok(SalidaAislada {
                        exit_code: 0,
                        stdout: "ORCHESTOR_CANARY_V1 ok".into(),
                        stderr: String::new(),
                    });
                }
                Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: json!({"result": respuesta_auditor}).to_string(),
                    stderr: String::new(),
                })
            }

            fn ejecutar_cancelable(&self, sol: &SolicitudAislada, _cancelado: &AtomicBool) -> Result<SalidaAislada, String> {
                self.ejecutar(sol)
            }

            fn ejecutar_cancelable_con_lineas(&self, sol: &SolicitudAislada, _cancelado: &AtomicBool, al_linea: &(dyn Fn(CanalSalida, &str) + Send + Sync)) -> Result<SalidaAislada, String> {
                let salida = self.ejecutar(sol)?;
                for linea in salida.stdout.lines() { al_linea(CanalSalida::Stdout, linea); }
                Ok(salida)
            }
        }

        let cfg_real = cfg_prueba();
        let sha_repo = crate::safe_git::inicializar_repo_desechable(&cfg_real.worktree).unwrap();
        let manifiesto = ManifiestoMision { turno: Default::default(),
            schema: "orchestor.e2e-manifest/v1".into(),
            plantilla: None,
            datos_proyecto: None,
            supervisor: Some("claude".into()),
            auditor: Some("antigravity".into()),
            supervisor_config: None,
            auditor_config: None,
            name: Some("Test".into()),
            project: ProyectoManifiesto {
                id: "proj-1".into(),
                repo: cfg_real.worktree.to_string_lossy().to_string(),
                base_commit: sha_repo,
                test_command: Some("fake-test".into()),
            },
            objective: "Objetivo prueba".into(),
            assignments: vec![
                AsignacionMision {
                    id: "c1".into(),
                    agent: "claude".into(),
                    write_scope: vec!["src/a.js".into()],
                    config: None,
                },
                AsignacionMision {
                    id: "a1".into(),
                    agent: "codex".into(),
                    write_scope: vec!["src/b.js".into()],
                    config: None,
                },
            ],
            authorized_files: vec!["src/a.js".into(), "src/b.js".into()],
            budget: Some(PresupuestoManifiesto {
                max_provider_invocations: 10,
                max_repairs: Some(2),
                timeout_per_invocation_ms: Some(60_000), silence_timeout_ms: None,
            }),
        };

        let ejecutor_pass = EjecutorAgentes::nuevo(
            cfg_real.clone(),
            manifiesto.clone(),
            vec!["fake-test".into()],
            false,
            Arc::new(AislamientoOrquestado { veredicto: "PASS".into() }),
        );
        let ev = ejecutor_pass
            .ejecutar("run-1", "proj-1", "Objetivo prueba", &Arc::new(AtomicBool::new(false)))
            .unwrap();
        assert_eq!(ev.status, "VERIFIED");
        assert_eq!(ev.audit_verdict.as_deref(), Some("PASS"));
        assert_eq!(ev.changed_files, vec!["src/a.js", "src/b.js"]);
        assert_eq!(ev.receipts.len(), 4);

        let ejecutor_block = EjecutorAgentes::nuevo(
            cfg_real.clone(),
            manifiesto.clone(),
            vec!["fake-test".into()],
            false,
            Arc::new(AislamientoOrquestado { veredicto: "BLOCK".into() }),
        );
        let ev_b = ejecutor_block
            .ejecutar("run-2", "proj-1", "Objetivo prueba", &Arc::new(AtomicBool::new(false)))
            .unwrap();
        assert_eq!(ev_b.status, "BLOCKED");
        assert_ne!(ev_b.status, "VERIFIED");
        let cfg_hallazgos = cfg_prueba();
        let sha_hallazgos = crate::safe_git::inicializar_repo_desechable(&cfg_hallazgos.worktree).unwrap();
        let mut manifiesto_hallazgos = manifiesto.clone();
        manifiesto_hallazgos.project.repo = cfg_hallazgos.worktree.to_string_lossy().into();
        manifiesto_hallazgos.project.base_commit = sha_hallazgos;
        manifiesto_hallazgos.budget.as_mut().unwrap().max_repairs = Some(0);
        let secreto = "sk-secreto-prueba-123";
        let respuesta = json!({"verdict":"REPAIR","findings":[{
            "severity":"HIGH", "file":format!("src/a.js/{secreto}"),
            "message":format!("Falta validar; Bearer abc.def.ghi; api_key=oculto; {secreto}")
        }]}).to_string();
        let ejecutor_hallazgos = EjecutorAgentes::nuevo(
            cfg_hallazgos.clone(), manifiesto_hallazgos, vec!["fake-test".into()], false,
            Arc::new(AislamientoOrquestado { veredicto: respuesta }),
        );
        let ev_h = ejecutor_hallazgos.ejecutar("run-3", "proj-1", "Objetivo prueba", &Arc::new(AtomicBool::new(false))).unwrap();
        assert_eq!(ev_h.reason.as_deref(), Some("MAX_REPAIRS_EXCEEDED"));
        assert_eq!(ev_h.extra["audit_raw_verdict"], "REPAIR");
        assert_eq!(ev_h.extra["audit_findings"][0]["severity"], "high");
        assert!(ev_h.error.as_deref().unwrap().contains("Falta validar"));
        assert!(ev_h.error.as_deref().unwrap().contains("[high] src/a.js"));
        let serializado = serde_json::to_string(&ev_h).unwrap();
        assert!(!serializado.contains(secreto));
        assert!(!serializado.contains("abc.def.ghi"));
        assert!(!serializado.contains("oculto"));
        let _ = std::fs::remove_dir_all(&cfg_hallazgos.worktree);
        let _ = std::fs::remove_dir_all(&cfg_real.worktree);
    }

    #[test]
    fn argumentos_claude_mcp_solo_autorizan_servidores_activos() {
        use crate::biblioteca::ajustar_args_mcp;
        let base = [
            "--disallowedTools", "Bash", "--permission-mode", "acceptEdits", "--restricted",
            "--safe-mode", "--disable-slash-commands", "--strict-mcp-config",
            "--output-format", "json", "-p", "--safe-mode",
        ].map(String::from).to_vec();
        let ruta = std::path::Path::new("/tmp/con espacios/mcp.json");
        let nombres = ["eco_local".into(), "docs-2".into()];
        let mut args = base.clone();
        ajustar_args_mcp(&mut args, None).unwrap();
        assert_eq!(args, base);

        ajustar_args_mcp(&mut args, Some((ruta, &nombres))).unwrap();
        assert_eq!(args, [
            "--disallowedTools", "Bash", "--permission-mode", "acceptEdits", "--restricted",
            "--disable-slash-commands", "--strict-mcp-config", "--output-format", "json",
            "--mcp-config", "/tmp/con espacios/mcp.json", "--setting-sources", "",
            "--allowedTools", "mcp__eco_local", "mcp__docs-2", "-p", "--safe-mode",
        ]);

        for invalido in ["", "eco Bash", "eco\"Bash", "eco,Bash", "*", " eco"] {
            let mut args = base.clone();
            assert!(ajustar_args_mcp(&mut args, Some((ruta, &[invalido.into()]))).is_err());
            assert_eq!(args, base);
        }
        let mut revision = base;
        revision[3] = "plan".into();
        let original = revision.clone();
        assert!(ajustar_args_mcp(&mut revision, Some((ruta, &nombres))).is_err());
        assert_eq!(revision, original);
    }


#[test]
fn fase_automatica_prefiere_castor_aprobado_y_respeta_su_hash() {
    if crate::dependencias_stack::probar_compatibilidad() { return; }
    use crate::{fases_git::FaseWorktree, preparacion, safe_git::git_seguro};
    use std::fs;

    struct CapturarPreparacion;
    impl Aislamiento for CapturarPreparacion {
        fn nombre(&self) -> &'static str { "capturar-preparacion" }
        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            Err(format!("Comando de prueba: {}", sol.args.last().unwrap()))
        }
    }

    let cfg = cfg_prueba();
    let repo = &cfg.worktree;
    let data = cfg.home_dir.parent().unwrap().join("datos");
    fs::create_dir_all(&data).unwrap();
    crate::safe_git::inicializar_repo_desechable(repo).unwrap();
    let confirmar = |archivos: &[&str]| {
        let mut add = vec!["add", "--"];
        add.extend_from_slice(archivos);
        git_seguro(repo, &add).unwrap();
        git_seguro(repo, &["-c", "user.name=Prueba", "-c", "user.email=test@local.invalid", "commit", "-m", "Base"]).unwrap();
        head_sha(repo).unwrap()
    };
    let ejecutar = |commit: &str| {
        let run = Uuid::new_v4().to_string();
        let fase = FaseWorktree::crear(&data, repo, &run, commit).unwrap();
        let mut cfg = cfg.clone();
        cfg.worktree = fase.ruta().to_path_buf();
        let mut m: ManifiestoMision = serde_json::from_value(json!({
            "schema":"orchestor.mission/v1", "objective":"Probar preparación",
            "project":{"id":"p","repo":fase.ruta(),"base_commit":commit},
            "assignments":[{"id":"a","agent":"claude","write_scope":["candidato.txt"]}],
            "authorized_files":["candidato.txt"]
        })).unwrap();
        m.turno.preparacion_automatica = true;
        let resultado = EjecutorAgentes::nuevo(cfg, m, vec![], false, Arc::new(CapturarPreparacion))
            .con_directorio_actividad(Some(data.clone()))
            .ejecutar(&run, "p", "", &Arc::new(AtomicBool::new(false))).unwrap_err();
        fase.eliminar_todo(&data);
        resultado
    };

    fs::write(repo.join("package.json"), r#"{"dependencies":{"vite":"7.2.2"}}"#).unwrap();
    fs::write(repo.join("bun.lock"), "{}").unwrap();
    let base = confirmar(&["package.json", "bun.lock"]);
    assert!(ejecutar(&base).contains("Comando de prueba: bun install --frozen-lockfile --ignore-scripts"));
    fs::write(repo.join("castor.json"), r#"{"preparacion":["echo aprobado"],"red":true}"#).unwrap();
    let base = confirmar(&["castor.json"]);
    assert!(ejecutar(&base).contains("PREPARACION_AUTOMATICA: castor.json"));
    let hash = preparacion::estado(repo, &base, Some(&data)).unwrap().hash.unwrap();
    preparacion::aprobar(repo, &base, &hash, &data).unwrap();
    assert!(ejecutar(&base).contains("Comando de prueba: echo aprobado"));
    fs::write(repo.join("castor.json"), r#"{"preparacion":["echo distinto"],"red":true}"#).unwrap();
    let nueva = confirmar(&["castor.json"]);
    assert!(ejecutar(&nueva).contains("PREPARACION_AUTOMATICA: castor.json"));
    fs::remove_dir_all(cfg.home_dir.parent().unwrap()).unwrap();
}
