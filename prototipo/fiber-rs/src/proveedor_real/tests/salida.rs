use super::*;

    #[test]
    fn fase0_vacia_conserva_prompt_y_resultado_y_no_entrega_aportes_al_auditor() {
        struct Captura;
        impl Aislamiento for Captura {
            fn nombre(&self) -> &'static str { "contratos-vacios" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                let stdout = if sol.programa == "fake-codex" {
                    let asig = AsignacionMision { id: "tarea".into(), agent: "codex".into(), write_scope: vec!["src/a.js".into()], config: None };
                    assert_eq!(sol.args.last().unwrap(), &prompt_implementador(&asig, "objetivo", "hazlo"));
                    fs::write(sol.cwd.join("src/a.js"), "cambio\n").unwrap();
                    fs::create_dir_all(sol.cwd.join(".quimera/aportes")).unwrap();
                    fs::write(sol.cwd.join(".quimera/aportes/nota"), "dato-privado-del-modulo").unwrap();
                    "ok"
                } else if sol.programa == "fake-test" {
                    assert!(!sol.cwd.join(".quimera").exists());
                    "passed=1 failed=0"
                } else {
                    let prompt = sol.args.last().unwrap();
                    assert!(!prompt.contains("dato-privado-del-modulo"));
                    assert!(!prompt.contains(".quimera/aportes"));
                    assert!(!sol.cwd.join(".quimera").exists());
                    assert!(sol.denegadas.iter().any(|p| p.ends_with(".quimera")));
                    r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}"#
                };
                Ok(SalidaAislada { exit_code: 0, stdout: stdout.into(), stderr: String::new() })
            }
        }
        let (cfg, base, dir) = cfg_con_repo();
        let proveedor = ProveedorMisionReal::nuevo(cfg, Arc::new(Captura), vec!["fake-test".into()], false, Arc::new(AtomicBool::new(false)))
            .con_contexto_auditoria(base, vec!["**".into()]);
        let asig = AsignacionMision { id: "tarea".into(), agent: "codex".into(), write_scope: vec!["src/a.js".into()], config: None };
        let salida = proveedor.implementar(&asig, "objetivo", "hazlo", 0).unwrap();
        assert_eq!(salida.archivos_modificados, ["src/a.js"]); assert_eq!(salida.exit_code, 0);
        let pruebas = proveedor.correr_pruebas(&salida.archivos_modificados).unwrap();
        assert!(pruebas.ok); assert_eq!((pruebas.passed, pruebas.failed), (1, 0));
        assert_eq!(proveedor.auditar(&salida.archivos_modificados, &pruebas, 0).unwrap().verdict, VeredictoAuditoria::Pass);
        drop(proveedor); fs::remove_dir_all(dir).unwrap();
    }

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

