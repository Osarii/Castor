use super::*;

    #[test]
    fn reinstalar_refresca_manifiesto_registrado_aunque_el_gestor_no_lo_reescriba() {
    if crate::dependencias_stack::probar_compatibilidad() { return; }
        struct NormalizaUnaVez(Mutex<bool>);
        impl Aislamiento for NormalizaUnaVez {
            fn nombre(&self) -> &'static str { "normaliza-una-vez" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                let mut primera = self.0.lock().unwrap();
                if *primera {
                    fs::write(sol.cwd.join("package.json"), r#"{"name":"normalizado"}"#).unwrap();
                    *primera = false;
                }
                Ok(SalidaAislada { exit_code: 0, stdout: String::new(), stderr: String::new() })
            }
        }
        let (mut cfg, base, repo) = cfg_con_repo();
        let data = repo.with_extension("data");
        let fase = crate::fases_git::FaseWorktree::crear(&data, &repo, &Uuid::new_v4().to_string(), &base).unwrap();
        let dir = fase.ruta();
        cfg.worktree = dir.to_path_buf();
        fs::write(dir.join("package.json"), "{}").unwrap();
        let mut proveedor = ProveedorMisionReal::nuevo(cfg, Arc::new(NormalizaUnaVez(Mutex::new(true))), vec![], false, Arc::new(AtomicBool::new(false)));
        proveedor.preparador_dependencias = Some(Arc::new(|_| Ok(Some(crate::preparacion::InstalacionAutorizada {
            plan: crate::preparacion::Plan { preparacion: vec!["instalar".into()], limpieza: vec![], red: true, timeout_segundos: 10 },
            archivos: vec!["package.json".into()],
        }))));
        proveedor.preparar_dependencias(&dir, true).unwrap();
        assert_eq!(proveedor.archivos_instalados(), ["package.json"]);
        fs::write(dir.join("package.json"), r#"{"name":"reparado"}"#).unwrap();
        assert!(proveedor.exigir_instalacion(&dir).is_err());
        proveedor.preparar_dependencias(&dir, true).unwrap();
        proveedor.exigir_instalacion(&dir).unwrap();
        assert_eq!(proveedor.archivos_instalados(), ["package.json"]);
        fs::write(dir.join("package.json"), "edición después de instalar").unwrap();
        assert!(proveedor.exigir_instalacion(&dir).is_err());
        fase.eliminar_todo(&data);
        fs::remove_dir_all(repo).unwrap();
        fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn preparacion_antes_de_copia_y_limpieza_tras_pruebas_fallidas() {
        if crate::dependencias_stack::probar_compatibilidad() { return; }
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
        if crate::dependencias_stack::probar_compatibilidad() { return; }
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
            limpiar_descendientes: false,
            programa: String::new(), args: vec![], cwd: dir.clone(),
            lectura_rx: vec![dir.clone()], escritura_rw: vec![dir.clone()],
            permitir_red: false, modo: ModoAislamiento::ContenedorEstricto,
            denegadas: vec![], permitir_llavero_agy: false, env: vec![("TMPDIR".into(), tmp.to_string_lossy().into_owned())], timeout_ms: Some(10_000), silence_timeout_ms: None,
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
            limpiar_descendientes: false,
            programa: String::new(), args: vec![], cwd: dir.clone(), lectura_rx: vec![dir.clone()],
            escritura_rw: vec![dir.parent().unwrap().to_path_buf()], permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto, denegadas: vec![], permitir_llavero_agy: false,
            env: vec![("TMPDIR".into(), tmp.to_string_lossy().into_owned())], timeout_ms: None, silence_timeout_ms: None,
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
            limpiar_descendientes: false,
            programa: String::new(), args: vec![], cwd: dir.clone(), lectura_rx: vec![dir.clone()],
            escritura_rw: vec![dir.clone()], permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto, denegadas: vec![], permitir_llavero_agy: false,
            env: vec![], timeout_ms: None, silence_timeout_ms: None,
        };
        assert!(proveedor.sonda_canario(&dir, &tmp, &solicitud).unwrap_err().contains("network allowed"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn candidato_con_archivo_protegido_rastreado_corre_pruebas_y_vigila_integridad() {
        struct PruebasConProtegido(bool);
        impl Aislamiento for PruebasConProtegido {
            fn nombre(&self) -> &'static str { "pruebas-protegido" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                assert_eq!(fs::read_to_string(sol.cwd.join("AGENTS.md")).unwrap(), "reglas\n");
                assert_eq!(fs::read_to_string(sol.cwd.join("src/a.js")).unwrap(), "agente");
                if self.0 {
                    fs::write(sol.cwd.join("AGENTS.md"), "alterado\n").unwrap();
                }
                Ok(SalidaAislada { exit_code: 0, stdout: "passed=1 failed=0".into(), stderr: String::new() })
            }
        }
        let (cfg, _, dir) = cfg_con_repo();
        fs::write(dir.join("AGENTS.md"), "reglas\n").unwrap();
        fs::write(dir.join("src/a.js"), "base").unwrap();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["commit", "-m", "base con AGENTS.md"]).unwrap();
        let base = git_seguro(&dir, &["rev-parse", "HEAD"]).unwrap();
        fs::write(dir.join("src/a.js"), "agente").unwrap();

        let ok = ProveedorMisionReal::nuevo(
            cfg.clone(), Arc::new(PruebasConProtegido(false)),
            vec!["fake-test".into()], false, Arc::new(AtomicBool::new(false)),
        )
        .con_contexto_auditoria(base.clone(), vec!["src/a.js".into()])
        .correr_pruebas(&["src/a.js".into()])
        .unwrap();
        assert!(ok.ok && ok.passed == 1 && ok.failed == 0);

        let alterado = ProveedorMisionReal::nuevo(
            cfg, Arc::new(PruebasConProtegido(true)),
            vec!["fake-test".into()], false, Arc::new(AtomicBool::new(false)),
        )
        .con_contexto_auditoria(base, vec!["src/a.js".into()])
        .correr_pruebas(&["src/a.js".into()])
        .unwrap_err();
        assert_eq!(alterado, "CANDIDATE_CHANGED_DURING_TESTS");
        let _ = fs::remove_dir_all(dir);
    }


#[test]
fn pruebas_con_stdout_conservan_el_aviso_de_limpieza_en_evidencia() {
    struct Pruebas;
    impl Aislamiento for Pruebas {
        fn nombre(&self) -> &'static str { "pruebas-con-aviso" }
        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            assert_eq!(sol.modo, ModoAislamiento::Pruebas);
            Ok(SalidaAislada { exit_code:0, stdout:"1 pass\n0 fail".into(), stderr:crate::isolation::AVISO_PROCESOS_PRUEBAS.into() })
        }
    }
    let (cfg, base, repo) = cfg_con_repo();
    let proveedor = ProveedorMisionReal::nuevo(cfg, Arc::new(Pruebas), vec!["bun".into(), "test".into()], false, Arc::new(AtomicBool::new(false)))
        .con_contexto_auditoria(base, vec!["src/a.js".into()]);
    let resultado = proveedor.correr_pruebas(&["src/a.js".into()]).unwrap();
    assert!(resultado.ok);
    assert!(resultado.output.contains(crate::isolation::AVISO_PROCESOS_PRUEBAS));
    fs::remove_dir_all(repo).unwrap();
}

#[test]
fn los_esquemas_de_tauri_no_frenan_al_implementador_ni_a_las_pruebas() {
    const ESQUEMA: &str = "src-tauri/gen/schemas/desktop-schema.json";
    struct Regenera(AislamientoGuion);
    impl Aislamiento for Regenera {
        fn nombre(&self) -> &'static str { "regenera-esquemas" }
        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            if sol.programa == "fake-test" { fs::write(sol.cwd.join(ESQUEMA), "pruebas").unwrap(); }
            self.0.ejecutar(sol)
        }
    }
    let (cfg, _, repo) = cfg_con_repo();
    fs::create_dir_all(repo.join("src-tauri/gen/schemas")).unwrap();
    fs::write(repo.join(ESQUEMA), "base").unwrap();
    git_seguro(&repo, &["add", "."]).unwrap();
    git_seguro(&repo, &["commit", "-m", "base con esquema"]).unwrap();
    let base = crate::safe_git::head_sha(&repo).unwrap();
    let manifiesto = manifiesto_prueba(base.clone());
    let proveedor = ProveedorMisionReal::nuevo(cfg, Arc::new(Regenera(AislamientoGuion {
        auditor_stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[],\"reviewed_files\":[\"src/a.js\",\"src/b.js\"]}"}"#.into(),
        codex_archivos: vec!["src/a.js".into(), ESQUEMA.into(), "src-tauri/gen/schemas/capabilities.json".into()],
        prompts_auditor: Default::default(), comandos_pruebas_vistos: Default::default(),
    })), vec!["fake-test".into()], true, Arc::new(AtomicBool::new(false)))
        .con_contexto_auditoria(base, manifiesto.authorized_files.clone());
    let res = ejecutar_mision_s0(&manifiesto, &proveedor);
    assert_eq!(res.status, "VERIFIED", "{res:?}");
    assert_eq!(res.changed_files, ["src/a.js", "src/b.js"]);
    fs::remove_dir_all(repo).unwrap();
}
