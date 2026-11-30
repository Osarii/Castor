    use super::*;
    use crate::isolation::SalidaAislada;
    use crate::mission::{PresupuestoManifiesto, ProyectoManifiesto};
    use crate::mission_orchestration::ejecutar_mision_s0;
    use crate::scope_audit::auditar_alcance;
    use crate::safe_git::inicializar_repo_desechable;
    use std::path::PathBuf;
    use uuid::Uuid;

    #[test]
    fn textos_jsonl_conserva_prioridad_inversa_y_arma_deltas() {
        let stdout = concat!(
            "{\"item\":{\"text\":\"primero\"}}\n",
            "basura\n{\"text\":\"  \"}\n",
            "{\"result\":{\"response\":\"ultimo\"}}\n",
            "{\"step_update\":{\"step_type\":\"agent_response\",\"step_index\":1,\"text_delta\":\"uno\"}}\n",
            "{\"step_update\":{\"step_type\":\"agent_response\",\"step_index\":1,\"text_delta\":\"dos\"}}\n"
        );
        assert_eq!(textos_jsonl(stdout).rev().collect::<Vec<_>>(), ["unodos", "ultimo", "primero"]);
    }

    #[test]
    fn notas_solo_llegan_a_supervisor_e_implementador() {
        struct Captura(Mutex<Vec<String>>);
        impl Aislamiento for Captura {
            fn nombre(&self) -> &'static str { "captura" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                self.0.lock().unwrap().push(sol.args.last().cloned().unwrap_or_default());
                Err("capturado".into())
            }
        }
        let (cfg, base, dir) = cfg_con_repo();
        let captura = Arc::new(Captura(Mutex::new(Vec::new())));
        let proveedor = ProveedorMisionReal::nuevo(cfg, captura.clone(), vec![], false, Arc::new(AtomicBool::new(false)))
            .con_turno(crate::turno_operador::TurnoOperador { permisos: None, notas: vec!["detalle del operador".into()], secretos: vec![] })
            .con_contexto_auditoria(base.clone(), vec!["src/a.js".into()]);
        let manifiesto = manifiesto_prueba(base);
        let _ = proveedor.supervisar(&manifiesto);
        let _ = proveedor.implementar(&manifiesto.assignments[0], &manifiesto.objective, "hazlo", 0);
        let _ = proveedor.auditar(&[], &ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: String::new() }, 0);
        let prompts = captura.0.lock().unwrap();
        assert_eq!(prompts.len(), 3);
        assert!(prompts[0].contains("detalle del operador"));
        assert!(prompts[1].contains("detalle del operador"));
        assert!(!prompts[2].contains("detalle del operador"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn clave_solo_va_al_entorno_aprobado_y_la_salida_se_redacta() {
        struct CapturaClave { llamadas: Mutex<Vec<SolicitudAislada>>, valor: String }
        impl Aislamiento for CapturaClave {
            fn nombre(&self) -> &'static str { "clave-falsa" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                self.llamadas.lock().unwrap().push(sol.clone());
                if sol.programa == "fake-codex" { fs::write(sol.cwd.join("src/a.js"), "cambio inocuo").unwrap(); }
                Ok(SalidaAislada { exit_code: 0, stdout: format!("salida {}", self.valor), stderr: format!("error {}", self.valor) })
            }
        }
        let (cfg, base, dir) = cfg_con_repo();
        let valor = "falsa-clave-987654";
        crate::secretos::guardar("CLAVE_PRUEBA_A", valor).unwrap();
        crate::secretos::aprobar("CLAVE_PRUEBA_A", "obj", "tarea", "implementador", true).unwrap();
        let prestados = crate::secretos::tomar("obj", "tarea", "m-prueba");
        let mut manifiesto = manifiesto_prueba(base.clone());
        manifiesto.turno.secretos = prestados.clone();
        assert!(!format!("{manifiesto:?}").contains(valor));
        let captura = Arc::new(CapturaClave { llamadas: Mutex::new(vec![]), valor: valor.into() });
        let proveedor = ProveedorMisionReal::nuevo(cfg, captura.clone(), vec!["fake-test".into()], false, Arc::new(AtomicBool::new(false)))
            .con_contexto_auditoria(base, vec!["src/a.js".into()])
            .con_turno(crate::turno_operador::TurnoOperador { permisos: None, notas: vec![], secretos: prestados });
        let asig = AsignacionMision { id: "tarea".into(), agent: "codex".into(), write_scope: vec!["src/a.js".into()], config: None };
        let salida = proveedor.implementar(&asig, "objetivo", "hazlo", 0).unwrap();
        let pruebas = proveedor.correr_pruebas(&salida.archivos_modificados).unwrap();
        assert!(!pruebas.output.contains(valor));
        let llamadas = captura.llamadas.lock().unwrap();
        assert_eq!(llamadas.len(), 2);
        assert!(llamadas[0].env.iter().any(|(n, v)| n == "CLAVE_PRUEBA_A" && v == valor));
        assert!(!llamadas[1].env.iter().any(|(n, _)| n == "CLAVE_PRUEBA_A"));
        assert!(llamadas.iter().all(|sol| !sol.args.iter().any(|a| a.contains(valor))));
        drop(llamadas);
        crate::secretos::terminar("m-prueba"); crate::secretos::borrar("CLAVE_PRUEBA_A");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn archivo_con_clave_detiene_mision_antes_del_auditor() {
        struct Fuga { valor: String, auditor: std::sync::atomic::AtomicBool }
        impl Aislamiento for Fuga {
            fn nombre(&self) -> &'static str { "fuga-falsa" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                if sol.programa == "fake-codex" { fs::write(sol.cwd.join("src/a.js"), &self.valor).unwrap(); }
                if sol.args.iter().any(|a| a.contains("Audita ciclo")) { self.auditor.store(true, Ordering::SeqCst); }
                let stdout = if sol.programa == "fake-claude" { serde_json::json!({"result": r#"{"instrucciones_por_agente":{"codex":"hazlo"}}"#}).to_string() } else { "ok".into() };
                Ok(SalidaAislada { exit_code: 0, stdout, stderr: String::new() })
            }
        }
        let (cfg, base, dir) = cfg_con_repo();
        let valor = "fuga-falsa-987654";
        crate::secretos::guardar("CLAVE_FUGA_FALSA", valor).unwrap();
        let falso = Arc::new(Fuga { valor: valor.into(), auditor: AtomicBool::new(false) });
        let proveedor = ProveedorMisionReal::nuevo(cfg, falso.clone(), vec!["fake-test".into()], false, Arc::new(AtomicBool::new(false)))
            .con_contexto_auditoria(base.clone(), vec!["src/a.js".into()]);
        let mut manifiesto = manifiesto_prueba(base);
        manifiesto.assignments.truncate(1);
        manifiesto.authorized_files = vec!["src/a.js".into()];
        let r = ejecutar_mision_s0(&manifiesto, &proveedor);
        assert_eq!(r.status, "FAILED");
        assert!(r.error.as_deref().unwrap_or_default().contains("SECRETO_EN_ARCHIVO"), "{r:?}");
        assert!(!falso.auditor.load(Ordering::SeqCst));
        crate::secretos::borrar("CLAVE_FUGA_FALSA");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn instruccion_de_edicion_de_archivos_solo_para_agy() {
        let asignacion = |agent: &str| AsignacionMision {
            id: "tarea-1".into(),
            agent: agent.into(),
            write_scope: vec!["src/lib.rs".into()],
            config: None,
        };
        let instruccion = "Para crear o modificar archivos usa solo write_file/edit_file. No ejecutes comandos ni uses run_workflow ni scripts.";
        assert!(prompt_implementador(&asignacion("agy"), "objetivo", "hazlo").contains(instruccion));
        assert!(!prompt_implementador(&asignacion("codex"), "objetivo", "hazlo").contains(instruccion));
    }

    #[test]
    fn diagnostico_supervisor_incluye_stdout_json_y_limita_salida() {
        let error = super::error_supervisor(1, r#"{"result":"Error JSON"}"#, "");
        assert!(error.starts_with("SUPERVISOR_EXIT_NONZERO: 1:"));
        assert!(error.contains("stdout:") && error.contains("Error JSON"));
        assert!(error.contains("respuesta: Error JSON"));
        let error = super::error_supervisor(1, r#"{"is_error":true,"result":"Failed to authenticate: OAuth session expired and could not be refreshed","error":"exit 1"}"#, "");
        assert!(error.contains("respuesta: Failed to authenticate: OAuth session expired and could not be refreshed"));
        assert_eq!(super::diagnostico_sin_secretos(&"x".repeat(1500), 1024).chars().count(), 1024);
        assert!(super::diagnostico_sin_secretos("", 1024).is_empty());
    }

    #[test]
    fn diff_truncado_bloquea_un_pass_del_auditor() {
        let respuesta = super::bloquear_pass_diff_truncado(VeredictoAuditoria::Pass, true, 45_001).unwrap();
        assert_eq!(respuesta.verdict, VeredictoAuditoria::Block);
        assert!(respuesta.findings[0].message.contains("AUDIT_DIFF_TRUNCADO"));
        assert!(respuesta.findings[0].message.contains("45001"));
        assert!(super::bloquear_pass_diff_truncado(VeredictoAuditoria::Pass, false, 100).is_none());
    }

    #[test]
    fn extrae_respuestas_reales_sin_aceptar_basura() {
        let casos = [
            r#"{"verdict":"PASS","findings":[]}"#.to_string(),
            "```json\n{\"verdict\":\"PASS\",\"findings\":[]}\n```".into(),
            "Informe:\n{\"verdict\":\"PASS\",\"findings\":[]}\nFin.".into(),
        ];
        for caso in casos {
            let sobre = serde_json::json!({"result": caso}).to_string();
            let parsed: AuditorJson = extraer_json(&claude_final_text(&sobre)).unwrap();
            assert_eq!(parsed.verdict, "PASS");
        }
        let plan: PlanSupervisorJson =
            extraer_json("```json\n{\"instrucciones_por_agente\":{\"codex\":\"hazlo\"}}\n```")
                .unwrap();
        assert_eq!(plan.instrucciones_por_agente["codex"], "hazlo");
        assert!(extraer_json::<AuditorJson>("basura {json inválido}").is_err());
        assert!(extraer_json::<AuditorJson>("{\"verdict\":").is_err());
    }

    #[test]
    fn redactor_usa_claude_aislado_y_exige_objeto() {
        struct RedactorFalso(&'static str);
        impl Aislamiento for RedactorFalso {
            fn nombre(&self) -> &'static str { "redactor-falso" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                assert_eq!(sol.programa, "fake-claude");
                assert_eq!(sol.timeout_ms, Some(1234));
                assert!(sol.args.last().unwrap().contains("hero.titulo"));
                assert_eq!(sol.modo, ModoAislamiento::ContenedorEstricto);
                Ok(SalidaAislada { exit_code: 0, stdout: self.0.into(), stderr: String::new() })
            }
        }
        let (cfg, _, dir) = cfg_con_repo();
        for (salida, valido) in [(r#"{"result":"{\"hero.titulo\":\"Hola\"}"}"#, true), (r#"{"result":"[]"}"#, false), (r#"{"result":"texto {\"hero.titulo\":\"Hola\"}"}"#, false), ("basura", false)] {
            let proveedor = ProveedorMisionReal::nuevo(cfg.clone(), Arc::new(RedactorFalso(salida)), vec![], false, Arc::new(AtomicBool::new(false))).con_timeout(Some(1234));
            let resultado = proveedor.redactar("hero.titulo");
            assert_eq!(resultado.is_ok(), valido, "{resultado:?}");
            assert_eq!(proveedor.recibos().len(), 1);
        }
        let cancelado = Arc::new(AtomicBool::new(true));
        let proveedor = ProveedorMisionReal::nuevo(cfg, Arc::new(RedactorFalso("{}")), vec![], false, cancelado);
        assert!(proveedor.redactar("hero.titulo").unwrap_err().contains("RUN_CANCELLED"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn plantilla_audita_diff_del_candidato_sin_escribir_en_repo() {
        struct Doble(Mutex<Vec<String>>);
        impl Aislamiento for Doble {
            fn nombre(&self) -> &'static str { "doble-plantilla" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                if sol.programa == "fake-test" {
                    assert!(sol.cwd.join("src/nuevo.html").exists());
                    return Ok(SalidaAislada { exit_code: 0, stdout: "passed=1 failed=0".into(), stderr: String::new() });
                }
                let prompt = sol.args.last().unwrap().clone();
                assert!(prompt.starts_with("NO uses ninguna herramienta: ni comandos, ni lectura de archivos, ni navegador. Todo lo necesario (diff, salida de pruebas y alcance) ya viene en este mensaje. Responde de inmediato solo con el JSON solicitado."));
                assert!(prompt.contains("+<h1>Hola</h1>"));
                self.0.lock().unwrap().push(prompt);
                Ok(SalidaAislada { exit_code: 0, stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}"#.into(), stderr: String::new() })
            }
        }
        let (cfg, base, dir) = cfg_con_repo();
        let doble = Arc::new(Doble(Mutex::new(Vec::new())));
        let proveedor = ProveedorMisionReal::nuevo(cfg, doble.clone(), vec!["fake-test".into()], false, Arc::new(AtomicBool::new(false)))
            .con_contexto_auditoria(base, vec!["src/nuevo.html".into()])
            .con_objetivo_auditoria("Crear un saludo; no hacen falta pruebas.");
        let changed = proveedor.preparar_plantilla(&[("src/nuevo.html".into(), b"<h1>Hola</h1>\n".to_vec())]).unwrap();
        assert_eq!(changed, vec!["src/nuevo.html"]);
        let candidato = proveedor.candidato_plantilla.lock().unwrap();
        let diff = git_seguro(&candidato.as_ref().unwrap().ruta, &["diff", "HEAD"]).unwrap();
        assert!(diff.contains("+<h1>Hola</h1>"));
        drop(candidato);
        assert!(!dir.join("src/nuevo.html").exists());
        let pruebas = proveedor.correr_pruebas(&changed).unwrap();
        assert!(pruebas.ok);
        assert_eq!(proveedor.auditar(&changed, &pruebas, 0).unwrap().verdict, VeredictoAuditoria::Pass);
        assert_eq!(doble.0.lock().unwrap().len(), 1);
        let prompts = doble.0.lock().unwrap();
        let prompt = &prompts[0];
        assert!(prompt.contains("<objetivo_mision>\nCrear un saludo; no hacen falta pruebas.\n</objetivo_mision>"));
        assert!(prompt.contains("Pruebas: éxito (passed=1, failed=0)"));
        drop(prompts);
        assert!(!dir.join("src/nuevo.html").exists());
        drop(proveedor);
        assert_eq!(git_seguro(&dir, &["worktree", "list"]).unwrap().lines().count(), 1);
        let _ = fs::remove_dir_all(dir);
    }

    fn cfg_con_repo() -> (ConfigAgentes, String, PathBuf) {
        let dir = std::env::temp_dir().join(format!("fiber-rs-pr-{}", Uuid::new_v4()));
        let sha = inicializar_repo_desechable(&dir).unwrap();
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/a.js"), "export const a = 1;\n").unwrap();
        let cfg = ConfigAgentes {
            claude_bin: "fake-claude".into(),
            codex_bin: "fake-codex".into(),
            agy_bin: "fake-agy".into(),
            home_dir: PathBuf::from("/tmp"),
            codex_home: PathBuf::from("/tmp/codex-home"),
            claude_config_dir: PathBuf::from("/tmp/claude-config"),
            agy_home: PathBuf::from("/tmp/agy-home"),
            worktree: dir.clone(),
            permitir_llavero_agy: false,
            permitir_llavero_claude: false,
        };
        (cfg, sha, dir)
    }

    fn manifiesto_prueba(base_commit: String) -> ManifiestoMision {
        ManifiestoMision { turno: Default::default(),
            schema: "orchestor.e2e-manifest/v1".into(),
            plantilla: None,
            datos_proyecto: None,
            supervisor: None,
            auditor: None,
            supervisor_config: None,
            auditor_config: None,
            name: Some("Prueba real".into()),
            project: ProyectoManifiesto {
                id: "p1".into(),
                repo: "/tmp/repo".into(),
                base_commit,
                test_command: Some("comando-no-confiable-del-manifiesto".into()),
            },
            objective: "Construir módulo con verificación real.".into(),
            assignments: vec![
                AsignacionMision {
                    id: "codex-1".into(),
                    agent: "codex".into(),
                    write_scope: vec!["src/a.js".into()],
                    config: None,
                },
                AsignacionMision {
                    id: "agy-1".into(),
                    agent: "antigravity".into(),
                    write_scope: vec!["src/b.js".into()],
                    config: None,
                },
            ],
            authorized_files: vec!["src/a.js".into(), "src/b.js".into()],
            budget: Some(PresupuestoManifiesto {
                max_provider_invocations: 10,
                max_repairs: Some(2),
                timeout_per_invocation_ms: Some(60_000),
            }),
        }
    }

    struct AislamientoGuion {
        auditor_stdout: String,
        codex_archivos: Vec<String>,
        prompts_auditor: Arc<Mutex<Vec<String>>>,
        comandos_pruebas_vistos: Arc<Mutex<Vec<String>>>,
    }

    impl Aislamiento for AislamientoGuion {
        fn nombre(&self) -> &'static str {
            "guion-prueba"
        }

        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            if sol.programa == "/bin/sh" {
                return Ok(SalidaAislada { exit_code: 0, stdout: "READ_OK\nTMP_OK\nOUTSIDE_DENIED\nNET_TRIED\nORCHESTOR_CANARY_V1\n".into(), stderr: String::new() });
            }
            let prompt = sol.args.last().cloned().unwrap_or_default();
            if sol.programa == "fake-claude" && prompt.starts_with("Genera el plan") {
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"result":"{\"instrucciones_por_agente\":{\"codex\":\"haz a\",\"antigravity\":\"haz b\"}}"}"#.into(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-codex" {
                for archivo in &self.codex_archivos {
                    fs::write(sol.cwd.join(archivo), "cambio codex").unwrap();
                }
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: serde_json::json!({ "changed_files": self.codex_archivos }).to_string(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-agy" {
                fs::write(sol.cwd.join("src/b.js"), "cambio agy").unwrap();
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"changed_files":["src/b.js"]}"#.into(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-test" {
                self.comandos_pruebas_vistos
                    .lock()
                    .unwrap()
                    .push(sol.programa.clone());
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: "test result: ok. 3 passed; 0 failed;".into(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-claude" && prompt.contains("Audita ciclo") {
                self.prompts_auditor.lock().unwrap().push(prompt);
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: self.auditor_stdout.clone(),
                    stderr: String::new(),
                });
            }
            Err(format!("programa inesperado: {}", sol.programa))
        }
    }

    struct EscrituraGuion(Mutex<Vec<(&'static str, &'static str)>>);

    impl Aislamiento for EscrituraGuion {
        fn nombre(&self) -> &'static str { "escritura-guion" }

        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            let (ruta, contenido) = self.0.lock().unwrap().remove(0);
            fs::write(sol.cwd.join(ruta), contenido).unwrap();
            Ok(SalidaAislada { exit_code: 0, stdout: r#"{"changed_files":["src/texto.rs"]}"#.into(), stderr: String::new() })
        }
    }

    #[test]
    fn atribuye_solo_cambios_de_cada_implementador() {
        let (cfg, _, dir) = cfg_con_repo();
        let aislamiento = Arc::new(EscrituraGuion(Mutex::new(vec![
            ("src/texto.rs", "agy"),
            ("src/aritmetica.rs", "codex"),
            ("src/aritmetica.rs", "codex reparado"),
            ("src/texto.rs", "fuera de alcance"),
        ])));
        let proveedor = ProveedorMisionReal::nuevo(cfg, aislamiento, vec![], false, Arc::new(AtomicBool::new(false)));
        let agy = AsignacionMision { id: "agy".into(), agent: "antigravity".into(), write_scope: vec!["src/texto.rs".into()], config: None };
        let codex = AsignacionMision { id: "codex".into(), agent: "codex".into(), write_scope: vec!["src/aritmetica.rs".into()], config: None };
        let primera = proveedor.implementar(&agy, "", "", 1).unwrap();
        assert!(auditar_alcance(&primera.archivos_modificados, &agy.write_scope).ok);
        let segunda = proveedor.implementar(&codex, "", "", 1).unwrap();
        assert_eq!(segunda.archivos_modificados, vec!["src/aritmetica.rs"]);
        assert!(auditar_alcance(&segunda.archivos_modificados, &codex.write_scope).ok);
        let reparacion = proveedor.implementar(&codex, "", "", 2).unwrap();
        assert_eq!(reparacion.archivos_modificados, vec!["src/aritmetica.rs"]);
        let infraccion = proveedor.implementar(&codex, "", "", 3).unwrap();
        assert_eq!(infraccion.archivos_modificados, vec!["src/texto.rs"]);
        assert!(!auditar_alcance(&infraccion.archivos_modificados, &codex.write_scope).ok);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn parsea_conteos_de_pruebas_sin_inventar_valores() {
        assert_eq!(
            parsear_conteo_pruebas("test result: ok. 12 passed; 0 failed; 0 ignored;"),
            Some((12, 0))
        );
        assert_eq!(
            parsear_conteo_pruebas("resumen passed=4 failed=1"),
            Some((4, 1))
        );
        assert_eq!(parsear_conteo_pruebas("salida libre sin conteo"), None);
        assert_eq!(parsear_conteo_pruebas("test result: ok. 0 passed; 0 failed;"), Some((0, 0)));
    }

    #[test]
    fn auditor_ve_objetivo_y_salida_vacia_sin_conteo_inventado() {
        struct AuditorFalso {
            prompts: Mutex<Vec<String>>,
            respuestas: Mutex<Vec<String>>,
        }
        impl Aislamiento for AuditorFalso {
            fn nombre(&self) -> &'static str { "auditor-falso" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                self.prompts.lock().unwrap().push(sol.args.last().unwrap().clone());
                let respuesta = self.respuestas.lock().unwrap().remove(0);
                Ok(SalidaAislada { exit_code: 0, stdout: serde_json::json!({ "result": respuesta }).to_string(), stderr: String::new() })
            }
        }
        let (cfg, base, dir) = cfg_con_repo();
        let falso = Arc::new(AuditorFalso {
            prompts: Mutex::new(Vec::new()),
            respuestas: Mutex::new(vec![
                r#"{"verdict":"PASS","findings":[]}"#.into(),
                r#"{"verdict":"REPAIR","findings":[]}"#.into(),
                r#"{"verdict":"REPAIR","findings":[{"file":"src/nuevo.html","message":"Defecto","severity":"medium"}]}"#.into(),
                r#"{"verdict":"REPAIR","findings":[{"file":"src/nuevo.html","message":"Defecto","severity":"high"}]}"#.into(),
                r#"{"verdict":"REPAIR","findings":[{"file":"src/nuevo.html","message":"Nombre","severity":" LOW "}]}"#.into(),
                r#"{"verdict":"BLOCK","findings":[{"file":"src/nuevo.html","message":"Nombre","severity":"low"}]}"#.into(),
            ]),
        });
        let proveedor = ProveedorMisionReal::nuevo(cfg, falso.clone(), vec![], false, Arc::new(AtomicBool::new(false)))
            .con_contexto_auditoria(base, vec!["src/nuevo.html".into()])
            .con_objetivo_auditoria("Una línea basta; no hacen falta pruebas.");
        let changed = proveedor.preparar_plantilla(&[("src/nuevo.html".into(), b"hola\n".to_vec())]).unwrap();
        let pruebas = ResultadoPruebasAisladas { ok: true, passed: 0, failed: 0, output: String::new() };
        assert_eq!(proveedor.auditar(&changed, &pruebas, 0).unwrap().verdict, VeredictoAuditoria::Pass);
        for esperado in [VeredictoAuditoria::Repair, VeredictoAuditoria::Repair, VeredictoAuditoria::Repair, VeredictoAuditoria::Pass, VeredictoAuditoria::Block] {
            assert_eq!(proveedor.auditar(&changed, &pruebas, 0).unwrap().verdict, esperado);
        }
        let prompts = falso.prompts.lock().unwrap();
        let prompt = &prompts[0];
        assert!(prompt.contains("Una línea basta; no hacen falta pruebas."));
        assert!(prompt.contains("Pruebas: éxito (conteo no disponible)"));
        assert!(prompt.contains("Salida pruebas:\n(sin salida)"));
        assert!(!prompt.contains("passed=0"));
        drop(prompts);
        drop(proveedor);
        let _ = fs::remove_dir_all(dir);
    }

    struct CargoLocal {
        cancelar: bool,
    }

    #[test]
    fn preparacion_antes_de_copia_y_limpieza_tras_pruebas_fallidas() {
        struct Orden(Mutex<Vec<&'static str>>, bool);
        impl Aislamiento for Orden {
            fn nombre(&self) -> &'static str { "orden" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                let (paso, codigo) = if sol.programa == "/bin/sh" && sol.args[1] == "preparar" {
                    assert_eq!(fs::read_to_string(sol.cwd.join("src/a.js")).unwrap(), "base");
                    assert!(sol.permitir_red);
                    fs::create_dir_all(sol.cwd.join("node_modules")).unwrap();
                    fs::write(sol.cwd.join("node_modules/listo"), "ok").unwrap();
                    ("preparacion", 0)
                } else if sol.programa == "fake-test" {
                    assert_eq!(fs::read_to_string(sol.cwd.join("src/a.js")).unwrap(), "agente");
                    assert!(sol.cwd.join("node_modules/listo").exists());
                    assert!(!sol.permitir_red);
                    if self.1 {
                        self.0.lock().unwrap().push("pruebas");
                        return Err("CANCELLED".into());
                    }
                    ("pruebas", 1)
                } else {
                    assert_eq!(sol.args[1], "limpiar");
                    assert!(!sol.permitir_red);
                    fs::remove_file(sol.cwd.join("node_modules/listo")).unwrap();
                    ("limpieza", 0)
                };
                self.0.lock().unwrap().push(paso);
                Ok(SalidaAislada { exit_code: codigo, stdout: String::new(), stderr: String::new() })
            }
        }
        let (cfg, _, dir) = cfg_con_repo();
        fs::write(dir.join("src/a.js"), "base").unwrap();
        fs::write(dir.join(".gitignore"), "node_modules/\n").unwrap();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["commit", "-m", "base"] ).unwrap();
        let base = git_seguro(&dir, &["rev-parse", "HEAD"]).unwrap();
        fs::write(dir.join("src/a.js"), "agente").unwrap();
        for cancelar in [false, true] {
            let orden = Arc::new(Orden(Mutex::new(vec![]), cancelar));
            let proveedor = ProveedorMisionReal::nuevo(cfg.clone(), orden.clone(), vec!["fake-test".into()], false, Arc::new(AtomicBool::new(false)))
                .con_contexto_auditoria(base.clone(), vec!["src/a.js".into()])
                .con_preparacion(Some(crate::preparacion::Plan { preparacion: vec!["preparar".into()], limpieza: vec!["limpiar".into()], red: true, timeout_segundos: 10 }));
            let resultado = proveedor.correr_pruebas(&["src/a.js".into()]);
            if cancelar { assert!(resultado.unwrap_err().contains("CANCELLED")); }
            else { assert!(!resultado.unwrap().ok); }
            assert_eq!(*orden.0.lock().unwrap(), vec!["preparacion", "pruebas", "limpieza"]);
        }
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn preparacion_que_ensucia_candidato_falla_y_limpia() {
        struct Ensucia(Mutex<Vec<&'static str>>, bool);
        impl Aislamiento for Ensucia {
            fn nombre(&self) -> &'static str { "ensucia" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                if sol.args.get(1).map(String::as_str) == Some("preparar") {
                    if self.1 { fs::write(sol.cwd.join(".git"), "indebido").unwrap(); }
                    else { fs::write(sol.cwd.join("src/a.js"), "indebido").unwrap(); }
                    self.0.lock().unwrap().push("preparacion");
                } else {
                    assert_eq!(sol.args.get(1).map(String::as_str), Some("limpiar"));
                    self.0.lock().unwrap().push("limpieza");
                }
                Ok(SalidaAislada { exit_code: 0, stdout: String::new(), stderr: String::new() })
            }
        }
        let (cfg, _, dir) = cfg_con_repo();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["commit", "-m", "base"]).unwrap();
        let base = git_seguro(&dir, &["rev-parse", "HEAD"]).unwrap();
        for cambia_git in [false, true] {
            let iso = Arc::new(Ensucia(Mutex::new(vec![]), cambia_git));
            let proveedor = ProveedorMisionReal::nuevo(cfg.clone(), iso.clone(), vec!["fake-test".into()], false, Arc::new(AtomicBool::new(false)))
                .con_contexto_auditoria(base.clone(), vec!["src/a.js".into()])
                .con_preparacion(Some(crate::preparacion::Plan { preparacion: vec!["preparar".into()], limpieza: vec!["limpiar".into()], red: false, timeout_segundos: 10 }));
            assert!(proveedor.correr_pruebas(&["src/a.js".into()]).unwrap_err().contains("PREPARACION_INTEGRIDAD"));
            assert_eq!(*iso.0.lock().unwrap(), vec!["preparacion", "limpieza"]);
        }
        let _ = fs::remove_dir_all(dir);
    }

    impl Aislamiento for CargoLocal {
        fn nombre(&self) -> &'static str {
            "cargo-local"
        }
        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            assert_ne!(sol.cwd, std::env::current_dir().unwrap());
            assert_eq!(sol.escritura_rw, vec![sol.cwd.clone()]);
            assert!(!sol.permitir_red);
            if self.cancelar {
                return Err("CANCELLED".into());
            }
            let output = std::process::Command::new(&sol.programa)
                .args(&sol.args)
                .current_dir(&sol.cwd)
                .envs(sol.env.iter().cloned())
                .output()
                .map_err(|e| e.to_string())?;
            Ok(SalidaAislada {
                exit_code: output.status.code().unwrap_or(-1),
                stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            })
        }
    }

    #[test]
    fn cargo_prueba_candidato_sin_ensuciar_implementador_y_limpia_en_fallo_y_cancelacion() {
        let (cfg, _, dir) = cfg_con_repo();
        fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname=\"candidato-test\"\nversion=\"0.1.0\"\nedition=\"2021\"\n",
        )
        .unwrap();
        fs::write(
            dir.join("src/lib.rs"),
            "/// ```\n/// assert_eq!(2 + 2, 4);\n/// ```\npub fn ejemplo() {}\n#[test] fn prueba() { assert!(true); }\n",
        )
        .unwrap();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["commit", "-m", "crate base"]).unwrap();
        let base = git_seguro(&dir, &["rev-parse", "HEAD"]).unwrap();
        let lista_inicial = git_seguro(&dir, &["worktree", "list"]).unwrap();
        for (codigo, cancelar) in [
            ("assert!(true)", false),
            ("assert!(false)", false),
            ("assert!(true)", true),
        ] {
            fs::write(
                dir.join("src/lib.rs"),
                format!("/// ```\n/// assert_eq!(2 + 2, 4);\n/// ```\npub fn ejemplo() {{}}\n#[test] fn prueba() {{ {codigo}; }}\n"),
            )
            .unwrap();
            let proveedor = ProveedorMisionReal::nuevo(
                cfg.clone(),
                Arc::new(CargoLocal { cancelar }),
                vec!["cargo".into(), "test".into(), "--offline".into()],
                false,
                Arc::new(AtomicBool::new(false)),
            )
            .con_contexto_auditoria(base.clone(), vec!["src/lib.rs".into()]);
            let resultado = proveedor.correr_pruebas(&["src/lib.rs".into()]);
            if cancelar {
                assert!(resultado.unwrap_err().contains("CANCELLED"));
            } else {
                assert_eq!(resultado.unwrap().ok, codigo == "assert!(true)");
            }
            assert!(!dir.join("target").exists());
            assert!(!dir.join("Cargo.lock").exists());
            assert_eq!(
                git_seguro(&dir, &["worktree", "list"]).unwrap(),
                lista_inicial
            );
        }
        let _ = fs::remove_dir_all(dir);
    }

    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "requiere sandbox-exec fuera del sandbox anfitrión"]
    fn canario_detecta_perfil_laxo() {
        use crate::isolation::macos::AislamientoMacOs;
        let (cfg, _, dir) = cfg_con_repo();
        let dir = dir.canonicalize().unwrap();
        let tmp = dir.join(".fiber-tmp");
        fs::create_dir(&tmp).unwrap();
        let tmp = tmp.canonicalize().unwrap();
        let proveedor = ProveedorMisionReal::nuevo(cfg, Arc::new(AislamientoMacOs), vec![], true, Arc::new(AtomicBool::new(false)));
        let mut solicitud = SolicitudAislada {
            programa: String::new(), args: vec![], cwd: dir.clone(),
            lectura_rx: vec![dir.clone()], escritura_rw: vec![dir.clone()],
            permitir_red: false, modo: ModoAislamiento::ContenedorEstricto,
            denegadas: vec![], permitir_llavero_agy: false, env: vec![("TMPDIR".into(), tmp.to_string_lossy().into_owned())], timeout_ms: Some(10_000),
        };
        proveedor.sonda_canario(&dir, &tmp, &solicitud).unwrap();
        solicitud.escritura_rw.push(dir.parent().unwrap().to_path_buf());
        let error = proveedor.sonda_canario(&dir, &tmp, &solicitud).unwrap_err();
        assert!(error.contains("OUTSIDE_ALLOWED"), "{error}");
        solicitud.escritura_rw.pop();
        solicitud.permitir_red = true;
        let error = proveedor.sonda_canario(&dir, &tmp, &solicitud).unwrap_err();
        assert!(error.contains("network allowed"), "{error}");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn canario_rechaza_escritura_exterior_observada() {
        struct PerfilLaxo;
        impl Aislamiento for PerfilLaxo {
            fn nombre(&self) -> &'static str { "perfil-laxo" }
            fn ejecutar(&self, _: &SolicitudAislada) -> Result<SalidaAislada, String> {
                Ok(SalidaAislada { exit_code: 0, stdout: "READ_OK\nTMP_OK\nOUTSIDE_ALLOWED\nNET_TRIED\nORCHESTOR_CANARY_V1\n".into(), stderr: String::new() })
            }
        }
        let (cfg, _, dir) = cfg_con_repo();
        let tmp = dir.join(".fiber-tmp");
        fs::create_dir(&tmp).unwrap();
        let proveedor = ProveedorMisionReal::nuevo(cfg, Arc::new(PerfilLaxo), vec![], true, Arc::new(AtomicBool::new(false)));
        let solicitud = SolicitudAislada {
            programa: String::new(), args: vec![], cwd: dir.clone(), lectura_rx: vec![dir.clone()],
            escritura_rw: vec![dir.parent().unwrap().to_path_buf()], permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto, denegadas: vec![], permitir_llavero_agy: false,
            env: vec![("TMPDIR".into(), tmp.to_string_lossy().into_owned())], timeout_ms: None,
        };
        assert!(proveedor.sonda_canario(&dir, &tmp, &solicitud).unwrap_err().contains("TEST_SANDBOX_CANARY_FAILED"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn canario_rechaza_red_permitida_simulada() {
        if TcpListener::bind("127.0.0.1:0").is_err() { return; }
        struct RedAbierta;
        impl Aislamiento for RedAbierta {
            fn nombre(&self) -> &'static str { "red-abierta" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                let puerto = sol.args.last().unwrap();
                std::net::TcpStream::connect(("127.0.0.1", puerto.parse::<u16>().unwrap())).unwrap();
                Ok(SalidaAislada { exit_code: 0, stdout: "READ_OK\nTMP_OK\nOUTSIDE_DENIED\nNET_TRIED\nORCHESTOR_CANARY_V1\n".into(), stderr: String::new() })
            }
        }
        let (cfg, _, dir) = cfg_con_repo();
        let tmp = dir.join(".fiber-tmp");
        fs::create_dir(&tmp).unwrap();
        let proveedor = ProveedorMisionReal::nuevo(cfg, Arc::new(RedAbierta), vec![], true, Arc::new(AtomicBool::new(false)));
        let solicitud = SolicitudAislada {
            programa: String::new(), args: vec![], cwd: dir.clone(), lectura_rx: vec![dir.clone()],
            escritura_rw: vec![dir.clone()], permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto, denegadas: vec![], permitir_llavero_agy: false,
            env: vec![], timeout_ms: None,
        };
        assert!(proveedor.sonda_canario(&dir, &tmp, &solicitud).unwrap_err().contains("network allowed"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn veredicto_se_deriva_de_la_salida_real_del_auditor_y_falla_cerrado_si_es_invalida() {
        let (cfg, sha, dir) = cfg_con_repo();
        let manifiesto = manifiesto_prueba(sha.clone());
        let prompts = Arc::new(Mutex::new(Vec::new()));
        let cmds_pruebas = Arc::new(Mutex::new(Vec::new()));

        // Caso 1: Auditor devuelve PASS real y recibe diff + alcance + salida de pruebas
        let prov_ok = ProveedorMisionReal::nuevo(
            cfg.clone(),
            Arc::new(AislamientoGuion {
                auditor_stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}"#.into(),
                codex_archivos: vec!["src/a.js".into()],
                prompts_auditor: prompts.clone(),
                comandos_pruebas_vistos: cmds_pruebas.clone(),
            }),
            vec!["fake-test".into()],
            true,
            Arc::new(AtomicBool::new(false)),
        )
        .con_contexto_auditoria(sha.clone(), manifiesto.authorized_files.clone());

        let res_ok = ejecutar_mision_s0(&manifiesto, &prov_ok);
        assert_eq!(res_ok.status, "VERIFIED", "{res_ok:?}");
        assert_eq!(res_ok.audit_verdict, Some(VeredictoAuditoria::Pass));
        assert_eq!(prov_ok.recibos().len(), 4);
        // Verifica que Fiber corrió solo su comando de confianza, no el del manifiesto
        assert_eq!(*cmds_pruebas.lock().unwrap(), vec!["fake-test".to_string()]);
        // Verifica que el auditor recibió alcance autorizado, salida de pruebas y sección Diff real
        let p_aud = prompts.lock().unwrap()[0].clone();
        assert!(p_aud.contains("Alcance autorizado: src/a.js, src/b.js"));
        assert!(p_aud.contains("Diff real:"));
        assert!(p_aud.contains("passed=3, failed=0"));

        // Caso 2: Sin base_commit (no se puede obtener diff) -> fallo cerrado
        let prov_sin_diff = ProveedorMisionReal::nuevo(
            cfg.clone(),
            Arc::new(AislamientoGuion {
                auditor_stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}"#.into(),
                codex_archivos: vec!["src/a.js".into()],
                prompts_auditor: Arc::new(Mutex::new(Vec::new())),
                comandos_pruebas_vistos: Arc::new(Mutex::new(Vec::new())),
            }),
            vec!["fake-test".into()],
            true,
            Arc::new(AtomicBool::new(false)),
        );
        let res_sin_diff = ejecutar_mision_s0(&manifiesto, &prov_sin_diff);
        assert_ne!(res_sin_diff.status, "VERIFIED");
        assert_eq!(res_sin_diff.status, "BLOCKED");

        // Caso 3: Auditor devuelve salida inválida -> fallo cerrado
        let (cfg_mal, sha_mal, dir_mal) = cfg_con_repo();
        let prov_mal = ProveedorMisionReal::nuevo(
            cfg_mal,
            Arc::new(AislamientoGuion {
                auditor_stdout: "texto libre sin json".into(),
                codex_archivos: vec!["src/a.js".into()],
                prompts_auditor: Arc::new(Mutex::new(Vec::new())),
                comandos_pruebas_vistos: Arc::new(Mutex::new(Vec::new())),
            }),
            vec!["fake-test".into()],
            true,
            Arc::new(AtomicBool::new(false)),
        )
        .con_contexto_auditoria(sha_mal, manifiesto.authorized_files.clone());
        let res_mal = ejecutar_mision_s0(&manifiesto, &prov_mal);
        assert_eq!(res_mal.status, "BLOCKED");
        assert_eq!(res_mal.reason, "AUDIT_UNPARSEABLE");
        assert!(prov_mal.ultimo_dictamen().unwrap()["audit_response_excerpt"].as_str().unwrap().contains("texto libre sin json"));

        // Caso 4: Codex toca archivo fuera de su write_scope -> BLOCKED (SCOPE_VIOLATION)
        let (cfg_scope, sha_scope, dir_scope) = cfg_con_repo();
        let prov_scope = ProveedorMisionReal::nuevo(
            cfg_scope,
            Arc::new(AislamientoGuion {
                auditor_stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}"#.into(),
                codex_archivos: vec!["src/b.js".into()],
                prompts_auditor: Arc::new(Mutex::new(Vec::new())),
                comandos_pruebas_vistos: Arc::new(Mutex::new(Vec::new())),
            }),
            vec!["fake-test".into()],
            true,
            Arc::new(AtomicBool::new(false)),
        )
        .con_contexto_auditoria(sha_scope, manifiesto.authorized_files.clone());
        let res_scope = ejecutar_mision_s0(&manifiesto, &prov_scope);
        assert_eq!(res_scope.status, "BLOCKED");
        assert_eq!(res_scope.reason, "SCOPE_VIOLATION");

        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&dir_mal);
        let _ = std::fs::remove_dir_all(&dir_scope);
    }

    #[test]
    fn actividad_emite_diff_con_agente_falso() {
        struct Escritor;
        impl Aislamiento for Escritor {
            fn nombre(&self) -> &'static str { "falso" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                fs::write(sol.cwd.join("nuevo.txt"), "hola\n".repeat(2000)).unwrap();
                std::thread::sleep(std::time::Duration::from_millis(1100));
                Ok(SalidaAislada { exit_code: 0, stdout: "listo".into(), stderr: String::new() })
            }
        }
        let (cfg, base, dir) = cfg_con_repo();
        let proveedor = ProveedorMisionReal::nuevo(cfg.clone(), Arc::new(Escritor), vec![], false, Arc::new(AtomicBool::new(false)))
            .con_contexto_auditoria(base, vec![]).con_registro_actividad(dir.clone(), "fake".into());
        let sol = construir_solicitud_rol(&cfg, "codex", RolAgente::Revision, "prueba").unwrap();
        proveedor.ejecutar_agente(&sol, "codex", "implementer").unwrap();
        let actividad = crate::actividad_corrida::leer(&dir, "fake", 0).unwrap();
        let diff = actividad.pasos.iter().find(|p| p.ruta.as_deref() == Some("nuevo.txt")).unwrap();
        assert_eq!(diff.cuerpo_tipo.as_deref(), Some("diff"));
        assert!(diff.en_curso);
        assert!(diff.cuerpo.as_ref().unwrap().len() > 4096);
        assert!(diff.cuerpo.as_ref().unwrap().contains("+hola"));
        assert_eq!(actividad.pasos.last().unwrap().tipo, "fin");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn agy_sin_sesion_cancela_y_no_registra_url_oauth() {
        struct LoginPendiente;
        impl Aislamiento for LoginPendiente {
            fn nombre(&self) -> &'static str { "agy-login-falso" }
            fn ejecutar(&self, _: &SolicitudAislada) -> Result<SalidaAislada, String> { unreachable!() }
            fn ejecutar_cancelable_con_lineas(&self, _: &SolicitudAislada, cancelado: &AtomicBool, linea: &(dyn Fn(CanalSalida, &str) + Send + Sync)) -> Result<SalidaAislada, String> {
                for l in ["Authentication required. Please visit the URL to log in:", "https://antigravity.google/oauth-callback?code=secreto", "Waiting for authentication (timeout 60s)...", "Or, paste the authorization code here and press Enter:"] {
                    linea(CanalSalida::Stdout, l);
                    if cancelado.load(Ordering::SeqCst) { break; }
                }
                assert!(cancelado.load(Ordering::SeqCst));
                Err("CANCELLED".into())
            }
        }
        let (cfg, _, dir) = cfg_con_repo();
        let cancelado = Arc::new(AtomicBool::new(false));
        let proveedor = ProveedorMisionReal::nuevo(cfg.clone(), Arc::new(LoginPendiente), vec![], false, cancelado.clone())
            .con_registro_actividad(dir.clone(), "agy-login-test".into());
        let sol = construir_solicitud_rol(&cfg, "agy", RolAgente::Revision, "prueba").unwrap();
        let error = proveedor.ejecutar_agente(&sol, "agy", "supervisor").unwrap_err();
        assert!(error.starts_with("AGY_AUTH_REQUIRED:"), "{error}");
        assert!(!cancelado.load(Ordering::SeqCst));
        let jsonl = fs::read_to_string(dir.join("objetivos-actividad/agy-login-test.jsonl")).unwrap();
        assert!(!jsonl.contains("oauth-callback") && !jsonl.contains("code=secreto"));
        assert!(jsonl.contains("AGY_AUTH_REQUIRED"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn denegacion_se_clasifica_antes_del_json() {
        assert!(clasificar_denegacion_auditor("{\"error\":\"permission_denied\"}", "").unwrap_err().starts_with("AUDITOR_TOOL_DENIED"));
        assert!(clasificar_denegacion_auditor("", "Tool permission denied: command").is_err());
        assert!(clasificar_denegacion_auditor("{\"verdict\":\"PASS\"}", "").is_ok());
    }
