    use super::*;
    use crate::isolation::{CanalSalida, SalidaAislada};
    use crate::mission::{PresupuestoManifiesto, ProyectoManifiesto};
    use crate::mission_orchestration::ejecutar_mision_s0;
    use crate::scope_audit::auditar_alcance;
    use crate::safe_git::inicializar_repo_desechable;
    use std::path::PathBuf;
    use uuid::Uuid;

#[path = "tests/salida.rs"]
mod salida;

#[path = "tests/lotes.rs"]
mod lotes;

#[path = "../../tests/banco_auditor/mod.rs"]
mod banco_auditor;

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
                timeout_per_invocation_ms: Some(60_000), silence_timeout_ms: None,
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
                assert!(prompt.contains("Usa cada valor de id como clave exacta."));
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"result":"{\"instrucciones_por_agente\":{\"codex-1\":\"haz a\",\"agy-1\":\"haz b\"}}"}"#.into(),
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
                r#"{"verdict":"PASS","findings":[],"reviewed_files":["src/nuevo.html"]}"#.into(),
                r#"{"verdict":"REPAIR","findings":[]}"#.into(),
                r#"{"verdict":"REPAIR","findings":[{"file":"src/nuevo.html","message":"Defecto","severity":"medium"}]}"#.into(),
                r#"{"verdict":"REPAIR","findings":[{"file":"src/nuevo.html","message":"Defecto","severity":"high"}]}"#.into(),
                r#"{"verdict":"REPAIR","findings":[{"file":"src/nuevo.html","message":"Nombre","severity":" LOW "}],"reviewed_files":["src/nuevo.html"]}"#.into(),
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

#[path = "tests/candidato.rs"]
mod candidato;

#[path = "tests/correccion.rs"]
mod correccion;

#[path = "tests/fase_node_e2e.rs"]
mod fase_node_e2e;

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
                auditor_stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[],\"reviewed_files\":[\"src/a.js\",\"src/b.js\"]}"}"#.into(),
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
                auditor_stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[],\"reviewed_files\":[\"src/a.js\",\"src/b.js\"]}"}"#.into(),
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
        assert_eq!(res_mal.status, "AUDIT_INCOMPLETE");
        assert_eq!(res_mal.reason, "AUDIT_INCOMPLETE");
        assert!(prov_mal.ultimo_dictamen().unwrap()["audit_response_excerpt"].as_str().unwrap().contains("texto libre sin json"));

        // Caso 4: Codex toca archivo fuera de su write_scope -> BLOCKED (SCOPE_VIOLATION)
        let (cfg_scope, sha_scope, dir_scope) = cfg_con_repo();
        let prov_scope = ProveedorMisionReal::nuevo(
            cfg_scope,
            Arc::new(AislamientoGuion {
                auditor_stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[],\"reviewed_files\":[\"src/a.js\",\"src/b.js\"]}"}"#.into(),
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
                let actividad = crate::actividad_corrida::leer(&sol.cwd, "fake", 0).unwrap();
                assert_eq!(actividad.pasos.len(), 1);
                assert_eq!(actividad.pasos[0].tipo, "invocacion_inicio");
                let viva = actividad.paso_vivo.unwrap();
                assert_eq!(viva.agente.as_deref(), Some("codex"));
                assert_eq!(viva.rol.as_deref(), Some("implementer"));
                fs::write(sol.cwd.join("nuevo.txt"), "hola\n".repeat(2000)).unwrap();
                std::thread::sleep(std::time::Duration::from_millis(1100));
                Ok(SalidaAislada { exit_code: 0, stdout: "listo".into(), stderr: String::new() })
            }
        }
        let (cfg, base, dir) = cfg_con_repo();
        let proveedor = ProveedorMisionReal::nuevo(cfg.clone(), Arc::new(Escritor), vec![], false, Arc::new(AtomicBool::new(false)))
            .con_contexto_auditoria(base, vec![]).con_registro_actividad(dir.clone(), "fake".into());
        let mut sol = construir_solicitud_rol(&cfg, "codex", RolAgente::Revision, "prueba").unwrap();
        proveedor.ejecutar_agente(&mut sol, "codex", "implementer").unwrap();
        let actividad = crate::actividad_corrida::leer(&dir, "fake", 0).unwrap();
        assert!(actividad.paso_vivo.is_none());
        let diff = actividad.pasos.iter().find(|p| p.ruta.as_deref() == Some("nuevo.txt")).unwrap();
        assert_eq!(diff.cuerpo_tipo.as_deref(), Some("diff"));
        assert!(diff.en_curso);
        assert!(diff.cuerpo.as_ref().unwrap().len() > 4096);
        assert!(diff.cuerpo.as_ref().unwrap().contains("+hola"));
        assert_eq!(actividad.pasos.last().unwrap().tipo, "fin");
        assert!(actividad.pasos.last().unwrap().duracion_ms.unwrap() >= 1000);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn codex_registra_los_recortes_como_pasos_de_actividad() {
        struct CodexConSalida;
        impl Aislamiento for CodexConSalida {
            fn nombre(&self) -> &'static str { "codex-con-salida" }
            fn ejecutar(&self, _: &SolicitudAislada) -> Result<SalidaAislada, String> { unreachable!() }
            fn ejecutar_cancelable_con_lineas(&self, _: &SolicitudAislada, _: &AtomicBool, linea: &(dyn Fn(CanalSalida, &str) + Send + Sync)) -> Result<SalidaAislada, String> {
                let emitir = |tipo, id, salida: &str| {
                    let evento = serde_json::json!({
                        "type": tipo,
                        "item": {"id": id, "type": "command_execution", "command": "bun test",
                                 "aggregated_output": salida, "exit_code": 0, "status": "completed"}
                    });
                    linea(CanalSalida::Stdout, &evento.to_string());
                };
                emitir("item.completed", "breve", "\n... 123 bytes omitted ...\n");
                emitir("item.completed", "mediano", &"x".repeat(5000));
                emitir("item.updated", "largo", "");
                emitir("item.completed", "largo", &"á\n".repeat(3000));
                let extremo = "x".repeat(512 * 1024);
                emitir("item.completed", "nativo", &format!("{extremo}\n... 151424 bytes omitted ...\n{extremo}"));
                Ok(SalidaAislada { exit_code: 0, stdout: r#"{"type":"turn.completed"}"#.into(), stderr: String::new() })
            }
        }
        let (cfg, _, dir) = cfg_con_repo();
        let proveedor = ProveedorMisionReal::nuevo(cfg.clone(), Arc::new(CodexConSalida), vec![], false, Arc::new(AtomicBool::new(false)))
            .con_registro_actividad(dir.clone(), "recortes".into());
        let mut sol = construir_solicitud_rol(&cfg, "codex", RolAgente::Implementacion, "prueba").unwrap();
        proveedor.ejecutar_agente(&mut sol, "codex", "implementer").unwrap();
        let actividad = crate::actividad_corrida::leer(&dir, "recortes", 0).unwrap();
        let avisos: Vec<_> = actividad.pasos.iter().filter(|p| p.tipo == "recorte_salida").collect();
        assert_eq!(avisos.len(), 2);
        assert!(avisos.iter().all(|p| p.truncado && p.comando.as_deref() == Some("bun test")));
        assert!(avisos[0].subtitulo.as_deref().unwrap().contains("pesó 9 KB"));
        assert_eq!(avisos[1].subtitulo.as_deref(), Some("Codex omitió 151424 bytes al capturar la salida."));
        let eventos: Vec<Value> = actividad.pasos.iter().filter(|p| p.tipo == "salida")
            .map(|p| serde_json::from_str(p.cuerpo.as_deref().unwrap()).unwrap()).collect();
        assert_eq!(eventos.len(), 5);
        assert_eq!(eventos[3]["item"]["id"], "largo");
        assert_eq!(eventos[3]["item"]["exit_code"], 0);
        assert!(eventos[3]["item"]["aggregated_output"].as_str().unwrap().starts_with("á\n"));
        let resumen = crate::actividad_corrida::leer_resumen(&dir, "recortes").unwrap();
        assert!(resumen.pasos.contains(avisos[1]));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn chat_nuevo_registra_el_contexto_original_y_el_uso_real_en_el_recibo() {
        struct CodexFalso;
        impl Aislamiento for CodexFalso {
            fn nombre(&self) -> &'static str { "codex-falso" }
            fn ejecutar(&self, _: &SolicitudAislada) -> Result<SalidaAislada, String> {
                unreachable!("Codex entrega eventos durante la sesión")
            }
            fn ejecutar_cancelable_con_lineas(
                &self, sol: &SolicitudAislada, _: &AtomicBool, emitir: &(dyn Fn(CanalSalida, &str) + Send + Sync),
            ) -> Result<SalidaAislada, String> {
                assert!(sol.args.iter().any(|arg| arg == "--ephemeral"));
                let senal = sol.cwd.join(".quimera/cerrar-sesion");
                assert!(!senal.exists());
                let evento = |tipo| serde_json::json!({
                    "type": tipo, "item": {"type": "command_execution", "command": "cargo test",
                        "aggregated_output": "x".repeat(64_000)}
                }).to_string();
                emitir(CanalSalida::Stdout, &evento("item.updated"));
                assert!(!senal.exists());
                emitir(CanalSalida::Stdout, &evento("item.completed"));
                assert!(senal.exists());
                let stdout = serde_json::json!({"type": "turn.completed",
                    "usage": {"input_tokens": 150_000, "cached_input_tokens": 120_000, "output_tokens": 5_000}
                }).to_string();
                emitir(CanalSalida::Stdout, &stdout);
                Ok(SalidaAislada { exit_code: 0, stdout, stderr: String::new() })
            }
        }
        let (cfg, _, dir) = cfg_con_repo();
        let proveedor = ProveedorMisionReal::nuevo(cfg.clone(), Arc::new(CodexFalso), vec![], false, Arc::new(AtomicBool::new(false)))
            .con_registro_actividad(dir.clone(), "chat".into());
        // El contenido previo queda justo por debajo del umbral. Solo el evento final real lo supera.
        let anterior = crate::chat_nuevo::Reanudacion { tokens: 105_000, por_api: false };
        let chat = crate::chat_nuevo::Sesion::nueva(&cfg.worktree, Some(anterior), true);
        let prompt = "x".repeat(394_000);
        chat.comenzar(&prompt);
        let mut sol = construir_solicitud_rol(&cfg, "codex", RolAgente::Implementacion, &prompt).unwrap();
        proveedor.ejecutar_agente_con_chat(&mut sol, "codex", "implementer", Some(&chat)).unwrap();
        let recibos = proveedor.recibos();
        assert_eq!(recibos.len(), 1);
        let medida = recibos[0].contexto_codex.unwrap();
        assert_eq!(medida.llamadas_herramientas, 1);
        assert_eq!(medida.tokens_reales, Some(155_000));
        assert!((100_000..101_000).contains(&medida.tokens_estimados));
        let actividad = crate::actividad_corrida::leer(&dir, "chat", 0).unwrap();
        let nueva = actividad.pasos.iter().find(|p| p.titulo == "Siguió en un chat nuevo para gastar menos").unwrap();
        assert!(nueva.subtitulo.as_deref().unwrap().contains("105000"));
        assert!(actividad.pasos.iter().any(|p| p.tipo == "recorte_salida"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn las_consignas_de_codex_comparten_las_reglas_de_salida() {
        let (cfg, sha, dir) = cfg_con_repo();
        let manifiesto = manifiesto_prueba(sha);
        let implementador = prompt_implementador(&manifiesto.assignments[0], &manifiesto.objective, "Edita el módulo.");
        let pruebas = ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: "1 passed".into() };
        let auditor = prompt_auditor(&manifiesto.objective, &[], &[], &pruebas, "", 1, true);
        for (rol, prompt) in [(RolAgente::Implementacion, implementador), (RolAgente::Revision, auditor)] {
            let sol = construir_solicitud_rol(&cfg, "codex", rol, &prompt).unwrap();
            let consigna = sol.args.last().unwrap();
            assert_eq!(consigna.matches(REGLAS_SALIDA_HERRAMIENTAS).count(), 1);
            assert!(consigna.contains("`bun test <archivo>`, `cargo test <nombre>`"));
            assert!(consigna.contains("conteos, claves o una vista previa con `head`"));
            assert!(consigna.contains("Redirige a un archivo"));
        }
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
        let mut sol = construir_solicitud_rol(&cfg, "agy", RolAgente::Revision, "prueba").unwrap();
        let error = proveedor.ejecutar_agente(&mut sol, "agy", "supervisor").unwrap_err();
        assert!(error.starts_with("AGY_AUTH_REQUIRED:"), "{error}");
        assert!(!cancelado.load(Ordering::SeqCst));
        let jsonl = fs::read_to_string(dir.join("objetivos-actividad/agy-login-test.jsonl")).unwrap();
        assert!(!jsonl.contains("oauth-callback") && !jsonl.contains("code=secreto"));
        assert!(jsonl.contains("AGY_AUTH_REQUIRED"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn denegacion_se_clasifica_antes_del_json() {
        let s = |stdout: &str, stderr: &str| SalidaAislada {
            exit_code: 0,
            stdout: stdout.into(),
            stderr: stderr.into(),
        };
        assert!(matches!(
            evento_terminal::analizar("claude", &s("{\"error\":\"permission_denied\"}", "")),
            EstadoTerminal::Permiso { .. }
        ));
        assert!(matches!(
            evento_terminal::analizar("claude", &s("", "Tool permission denied: command")),
            EstadoTerminal::Permiso { .. }
        ));
        assert_eq!(
            evento_terminal::analizar("claude", &s("{\"verdict\":\"PASS\"}", "")),
            EstadoTerminal::Exito
        );
    }

    #[test]
    fn auth_sin_actividad_conserva_cancelacion_del_operador_y_registra_duracion() {
        struct Login { operador: Arc<AtomicBool>, cancelar: bool }
        impl Aislamiento for Login {
            fn nombre(&self) -> &'static str { "prueba-auth" }
            fn ejecutar(&self, _: &SolicitudAislada) -> Result<SalidaAislada, String> { unreachable!() }
            fn ejecutar_cancelable_con_lineas(&self, _: &SolicitudAislada, aborto: &AtomicBool, linea: &(dyn Fn(CanalSalida, &str) + Send + Sync)) -> Result<SalidaAislada, String> {
                std::thread::sleep(std::time::Duration::from_millis(10));
                linea(CanalSalida::Stderr, "AGY_AUTH_REQUIRED");
                assert!(aborto.load(Ordering::SeqCst));
                assert!(!self.operador.load(Ordering::SeqCst));
                if self.cancelar { self.operador.store(true, Ordering::SeqCst); }
                Err("CANCELLED".into())
            }
        }
        for cancelar in [false, true] {
            let (cfg, _, dir) = cfg_con_repo();
            let operador = Arc::new(AtomicBool::new(false));
            let proveedor = ProveedorMisionReal::nuevo(cfg.clone(), Arc::new(Login { operador: operador.clone(), cancelar }), vec![], false, operador.clone());
            let mut sol = construir_solicitud_rol(&cfg, "agy", RolAgente::Revision, "prueba").unwrap();
            let err = proveedor.ejecutar_agente(&mut sol, "agy", "supervisor").unwrap_err();
            assert!(err.starts_with(if cancelar { "RUN_CANCELLED:" } else { "AGY_AUTH_REQUIRED:" }), "{err}");
            assert_eq!(operador.load(Ordering::SeqCst), cancelar);
            assert!(proveedor.vivo.activa.lock().unwrap().is_none());
            let recibos = proveedor.vivo.recibos.lock().unwrap();
            assert_eq!(recibos.len(), 1);
            assert_eq!(recibos[0].exit_code, -1);
            assert!(recibos[0].end_ms.unwrap() > recibos[0].start_ms.unwrap());
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn supervisor_indexa_instrucciones_por_id_de_asignacion() {
        let (cfg, sha, dir) = cfg_con_repo();
        let manifiesto = manifiesto_prueba(sha);
        let proveedor = ProveedorMisionReal::nuevo(
            cfg,
            Arc::new(AislamientoGuion {
                auditor_stdout: String::new(),
                codex_archivos: vec!["src/a.js".into()],
                prompts_auditor: Arc::new(Mutex::new(Vec::new())),
                comandos_pruebas_vistos: Arc::new(Mutex::new(Vec::new())),
            }),
            vec!["fake-test".into()],
            true,
            Arc::new(AtomicBool::new(false)),
        );
        let plan = proveedor.supervisar(&manifiesto).unwrap();
        assert_eq!(plan.instrucciones_por_agente["codex-1"], "haz a");
        assert_eq!(plan.instrucciones_por_agente["agy-1"], "haz b");
        drop(proveedor);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn implementador_con_turn_failed_y_codigo_cero_falla() {
        struct TurnoFallido;
        impl Aislamiento for TurnoFallido {
            fn nombre(&self) -> &'static str { "turno-fallido" }
            fn ejecutar(&self, _: &SolicitudAislada) -> Result<SalidaAislada, String> {
                Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: "{\"type\":\"thread.started\"}\n{\"type\":\"turn.failed\",\"error\":{\"message\":\"limite alcanzado\"}}".into(),
                    stderr: String::new(),
                })
            }
        }
        let (cfg, sha, dir) = cfg_con_repo();
        let proveedor = ProveedorMisionReal::nuevo(
            cfg,
            Arc::new(TurnoFallido),
            vec!["true".into()],
            false,
            Arc::new(AtomicBool::new(false)),
        )
        .con_contexto_auditoria(sha, vec!["src/a.js".into()]);
        let asignacion = AsignacionMision {
            id: "codex-1".into(),
            agent: "codex".into(),
            write_scope: vec!["src/a.js".into()],
            config: None,
        };
        let err = proveedor.implementar(&asignacion, "objetivo", "hazlo", 0).unwrap_err();
        assert!(err.contains("IMPLEMENTER_EXIT_NONZERO") && err.contains("limite alcanzado"), "{err}");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn auditor_pass_que_menciona_permission_denied_en_su_texto_no_es_incompleto() {
        let (cfg, sha, dir) = cfg_con_repo();
        fs::write(cfg.worktree.join("src/a.js"), "export const x = 2;\n").unwrap();
        let auditor_stdout = r#"{"type":"result","is_error":false,"result":"{\"verdict\":\"PASS\",\"reviewed_files\":[\"src/a.js\"],\"findings\":[{\"file\":\"src/a.js\",\"message\":\"Maneja permission_denied en los casos de borde\",\"severity\":\"low\"}]}"}"#;
        let proveedor = ProveedorMisionReal::nuevo(
            cfg,
            Arc::new(AislamientoGuion {
                auditor_stdout: auditor_stdout.into(),
                codex_archivos: vec![],
                prompts_auditor: Arc::new(Mutex::new(Vec::new())),
                comandos_pruebas_vistos: Arc::new(Mutex::new(Vec::new())),
            }),
            vec!["true".into()],
            false,
            Arc::new(AtomicBool::new(false)),
        )
        .con_contexto_auditoria(sha, vec!["src/a.js".into()])
        .con_auditor("claude");
        let pruebas = ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: "1 passed; 0 failed;".into() };
        let res = proveedor.auditar(&["src/a.js".into()], &pruebas, 0).unwrap();
        assert_eq!(res.verdict, VeredictoAuditoria::Pass);
        let _ = fs::remove_dir_all(dir);
    }


#[test]
fn auditor_final_hereda_modelo_y_solo_lee_la_copia_y_las_skills_externas() {
    struct AuditorFinal(PathBuf);
    impl Aislamiento for AuditorFinal {
        fn nombre(&self) -> &'static str {
            "auditor-final"
        }
        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            assert!(sol.permitir_red);
            assert_eq!(sol.modo, ModoAislamiento::ContenedorEstricto);
            assert!(sol.programa.ends_with("fake-claude"));
            assert!(sol.lectura_rx.contains(&self.0));
            assert!(sol.lectura_rx.contains(&sol.cwd));
            assert!(
                !sol.escritura_rw
                    .iter()
                    .any(|d| sol.cwd.starts_with(d) || self.0.starts_with(d))
            );
            assert!(sol.denegadas.contains(&PathBuf::from("/origen")));
            assert!(sol.args.iter().any(|a| a == "modelo-configurado"));
            assert!(sol.args.iter().any(|a| a == "high"));
            Ok(SalidaAislada{exit_code:0,stdout:serde_json::json!({"type":"result","result":"respuesta","usage":{"input_tokens":19,"output_tokens":8}}).to_string(),stderr:String::new()})
        }
    }
    let (cfg, base, repo) = cfg_con_repo();
    let dir = repo.with_extension("skills");
    fs::create_dir(&dir).unwrap();
    let mut m = manifiesto_prueba(base);
    m.auditor = Some("claude".into());
    m.auditor_config = Some(ConfigModelo {
        modelo: Some("modelo-configurado".into()),
        esfuerzo: Some("high".into()),
    });
    let proveedor = ProveedorMisionReal::nuevo(
        cfg,
        Arc::new(AuditorFinal(dir.clone())),
        vec![],
        false,
        Arc::new(AtomicBool::new(false)),
    );
    assert_eq!(
        proveedor
            .auditar_cierre("auditar", &m, &dir, Path::new("/origen"))
            .unwrap(),
        "respuesta"
    );
    let recibos = proveedor.recibos();
    assert_eq!(recibos.len(), 1);
    assert_eq!(recibos[0].uso.as_ref().unwrap().entrada, Some(19));
    fs::remove_dir_all(repo).unwrap();
    fs::remove_dir(dir).unwrap();
}
