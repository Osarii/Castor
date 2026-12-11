use super::*;

struct AuditorLotes {
    prompts: Mutex<Vec<String>>,
    bloquear_segundo: bool,
    cancelar: Option<Arc<AtomicBool>>,
    omitir: bool,
}

impl Aislamiento for AuditorLotes {
    fn nombre(&self) -> &'static str {
        "auditor-lotes"
    }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        let mut prompts = self.prompts.lock().unwrap();
        let prompt = sol.args.iter().find(|arg| arg.contains("Rutas por revisar en esta parte: ")).unwrap();
        let rutas = prompt.rsplit_once("Rutas por revisar en esta parte: ").unwrap().1.trim_end_matches('.');
        let mut revisados: Vec<String> = serde_json::from_str(rutas).unwrap();
        if self.omitir { revisados.pop(); }
        if sol.cwd.join("manifiesto.json").exists() {
            assert_eq!(sol.modo, ModoAislamiento::ContenedorEstricto);
            assert!(sol.args.iter().any(|arg| arg == "Read,Glob,Grep"));
            assert!(sol.cwd.join("candidato/src/a.js").is_file());
            assert!(!sol.cwd.join("candidato/package-lock.json").exists());
            let generados = fs::read_to_string(sol.cwd.join("generados.txt")).unwrap();
            assert!(generados.contains("Añadido paquete 1.0.0"));
            assert!(generados.contains("foto.png"));
        }
        prompts.push(prompt.clone());
        if let Some(cancelar) = &self.cancelar {
            cancelar.store(true, Ordering::SeqCst);
        }
        let verdict = if self.bloquear_segundo && prompts.len() == 2 {
            "BLOCK"
        } else {
            "PASS"
        };
        let dictamen = serde_json::json!({
            "verdict": verdict, "reviewed_files": revisados, "findings": [{"file":"src/a.js","message":format!("parte {}", prompts.len()),"severity":"high"}]
        });
        let stdout = if sol.programa == "fake-agy" { dictamen.to_string() }
            else { serde_json::json!({"result": dictamen.to_string()}).to_string() };
        Ok(SalidaAislada {
            exit_code: 0,
            stdout,
            stderr: String::new(),
        })
    }
}

fn pruebas() -> ResultadoPruebasAisladas {
    ResultadoPruebasAisladas {
        ok: true,
        passed: 1,
        failed: 0,
        output: "passed=1 failed=0".into(),
    }
}

#[test]
fn auditor_invoca_por_lote_con_contexto_completo_y_combina_dictamen() {
    if crate::dependencias_stack::probar_compatibilidad() { return; }
    for bloquear in [false, true] {
        let (cfg, base, dir) = cfg_con_repo();
        let archivos: Vec<String> = ["src/a.js", "src/b.js", "src/c.js", "package-lock.json"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        for archivo in &archivos {
            fs::write(dir.join(archivo), "// contenido\n".repeat(1800)).unwrap();
        }
        fs::write(
            dir.join("package-lock.json"),
            "contenido excluido\n".repeat(10_000),
        )
        .unwrap();
        let doble = Arc::new(AuditorLotes {
            prompts: Mutex::default(),
            bloquear_segundo: bloquear,
            cancelar: None,
            omitir: false,
        });
        let proveedor = ProveedorMisionReal::nuevo(
            cfg,
            doble.clone(),
            vec![],
            false,
            Arc::new(AtomicBool::new(false)),
        )
        .con_contexto_auditoria(base, archivos.clone());
        let respuesta = proveedor.auditar(&archivos, &pruebas(), 0).unwrap();
        assert_eq!(
            respuesta.verdict,
            if bloquear {
                VeredictoAuditoria::Block
            } else {
                VeredictoAuditoria::Pass
            }
        );
        assert_eq!(respuesta.findings.len(), 3);
        let prompts = doble.prompts.lock().unwrap();
        assert_eq!(prompts.len(), 3);
        for (i, prompt) in prompts.iter().enumerate() {
            assert!(prompt.contains(&format!("parte {} de 3", i + 1)));
            assert!(prompt
                .contains("Archivos modificados: src/a.js, src/b.js, src/c.js, package-lock.json"));
            assert_eq!(prompt.matches("diff --git").count(), 1);
        }
        assert!(prompts
            .iter()
            .any(|p| p.contains("package-lock.json | +10000 / −0 | 190000 bytes | blob Git")));
        assert!(prompts
            .iter()
            .any(|p| p.contains("| no revisado línea por línea")));
        assert!(prompts.iter().all(|p| !p.contains("+contenido excluido")));
        assert_eq!(
            proveedor.ultimo_dictamen().unwrap()["audit_findings"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
        drop(proveedor);
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn codigo_de_120000_caracteres_se_audita_completo_si_hay_presupuesto() {
    let (cfg, base, dir) = cfg_con_repo();
    let contenido: String = (0..10_000).map(|i| format!("// {i:08}\n")).collect();
    assert_eq!(contenido.len(), 120_000);
    fs::write(dir.join("src/a.js"), &contenido).unwrap();
    let archivos = vec!["src/a.js".into()];
    let doble = Arc::new(AuditorLotes {
        prompts: Mutex::default(),
        bloquear_segundo: false,
        cancelar: None,
        omitir: false,
    });
    let proveedor = ProveedorMisionReal::nuevo(
        cfg,
        doble.clone(),
        vec![],
        false,
        Arc::new(AtomicBool::new(false)),
    )
    .con_contexto_auditoria(base, archivos.clone());

    let mut disponibles = 8;
    let respuesta = proveedor
        .auditar_con_presupuesto(&archivos, &pruebas(), 0, &mut disponibles)
        .unwrap();
    assert_eq!(respuesta.verdict, VeredictoAuditoria::Pass);
    assert_eq!(disponibles, 4);
    let prompts = doble.prompts.lock().unwrap();
    assert_eq!(prompts.len(), 4);
    assert!(prompts
        .iter()
        .all(|p| p.contains("diff --git a/src/a.js b/src/a.js")));
    let revisado: Vec<_> = prompts
        .iter()
        .flat_map(|p| p.lines())
        .filter_map(|linea| linea.strip_prefix('+').filter(|l| l.starts_with("// ")))
        .collect();
    assert_eq!(revisado, contenido.lines().collect::<Vec<_>>());
    drop(proveedor);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cancelacion_detiene_siguientes_lotes() {
    let (cfg, base, dir) = cfg_con_repo();
    let archivos = vec!["src/a.js".into(), "src/b.js".into()];
    for archivo in &archivos {
        fs::write(dir.join(archivo), "// contenido\n".repeat(1800)).unwrap();
    }
    let cancelar = Arc::new(AtomicBool::new(false));
    let doble = Arc::new(AuditorLotes {
        prompts: Mutex::default(),
        bloquear_segundo: false,
        cancelar: Some(cancelar.clone()),
        omitir: false,
    });
    let proveedor = ProveedorMisionReal::nuevo(cfg, doble.clone(), vec![], false, cancelar)
        .con_contexto_auditoria(base, archivos.clone());
    assert!(proveedor
        .auditar(&archivos, &pruebas(), 0)
        .unwrap_err()
        .starts_with("RUN_CANCELLED"));
    assert_eq!(doble.prompts.lock().unwrap().len(), 1);
    drop(proveedor);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn el_siguiente_cupo_reanuda_los_lotes_sin_repetir_los_aprobados() {
    let (cfg, base, dir) = cfg_con_repo();
    let archivos = vec!["src/a.js".into(), "src/b.js".into()];
    for archivo in &archivos {
        fs::write(dir.join(archivo), "// contenido\n".repeat(1800)).unwrap();
    }
    let doble = Arc::new(AuditorLotes {
        prompts: Mutex::default(), bloquear_segundo: false, cancelar: None, omitir: false,
    });
    let proveedor = ProveedorMisionReal::nuevo(
        cfg, doble.clone(), vec![], false, Arc::new(AtomicBool::new(false)),
    ).con_contexto_auditoria(base, archivos.clone()).con_auditor("antigravity");
    let primero = proveedor.auditar_con_presupuesto(&archivos, &pruebas(), 0, &mut 1).unwrap();
    assert!(primero.findings[0].message.contains("Se revisaron 1 de 2 lotes"));
    let segundo = proveedor.auditar_con_presupuesto(&archivos, &pruebas(), 0, &mut 1).unwrap();
    assert_eq!(segundo.verdict, VeredictoAuditoria::Pass);
    let prompts = doble.prompts.lock().unwrap();
    assert_eq!(prompts.len(), 2);
    assert!(prompts[0].contains("parte 1 de 2"));
    assert!(prompts[1].contains("parte 2 de 2"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cambio_de_50_archivos_se_revisa_con_lectura_y_exige_cobertura() {
    if crate::dependencias_stack::probar_compatibilidad() { return; }
    let (cfg, _, dir) = cfg_con_repo();
    fs::write(dir.join("package-lock.json"),
        r#"{"packages":{"node_modules/anterior":{"version":"1.0.0"},"node_modules/actualizado":{"version":"1.0.0"}}}"#
    ).unwrap();
    git_seguro(&dir, &["add", "package-lock.json"]).unwrap();
    git_seguro(&dir, &["commit", "-m", "Lockfile inicial para la prueba"]).unwrap();
    let base = git_seguro(&dir, &["rev-parse", "HEAD"]).unwrap();
    let mut archivos: Vec<String> = (0..47).map(|i| format!("src/modulo-{i:02}.js")).collect();
    archivos.push("src/a.js".into());
    for path in &archivos {
        fs::write(dir.join(path), "// contenido de código\n".repeat(350)).unwrap();
    }
    archivos.extend(["package-lock.json".into(), "foto.png".into()]);
    let lockfile = format!(
        "{{\"packages\":{{\"node_modules/paquete\":{{\"version\":\"1.0.0\"}},\"node_modules/actualizado\":{{\"version\":\"2.0.0\"}}}},\"relleno\":\"{}\"}}",
        "x".repeat(2_000_000),
    );
    fs::write(dir.join("package-lock.json"), &lockfile).unwrap();
    fs::write(dir.join("foto.png"), b"\x89PNG\0").unwrap();
    let diffs = crate::evidence::diff_fase_autorizado(&dir, &base, &archivos).unwrap();
    assert_eq!(diffs.len(), 50);
    assert!(diffs.iter().map(|d| d.patch.chars().count()).sum::<usize>() > 300_000);
    let lock = diffs.iter().find(|d| d.path == "package-lock.json").unwrap();
    assert!(lock.resumen && !lock.truncated && lock.patch.contains("Añadido paquete 1.0.0"));
    assert!(lock.patch.contains("Quitado anterior 1.0.0"));
    assert!(lock.patch.contains("Cambiado actualizado: 1.0.0 → 2.0.0"));
    assert!(lock.patch.contains(&format!("{} bytes", lockfile.len())));
    assert!(!lock.patch.contains("relleno"));
    for omitir in [false, true] {
        let doble = Arc::new(AuditorLotes {
            prompts: Mutex::default(), bloquear_segundo: false, cancelar: None, omitir,
        });
        let proveedor = ProveedorMisionReal::nuevo(
            cfg.clone(), doble.clone(), vec![], false, Arc::new(AtomicBool::new(false)),
        ).con_contexto_auditoria(base.clone(), archivos.clone()).con_auditor("claude");
        let mut cupo = 1;
        let juicio = proveedor.auditar_con_presupuesto(&archivos, &pruebas(), 0, &mut cupo).unwrap();
        assert_eq!(cupo, 0);
        assert_eq!(doble.prompts.lock().unwrap().len(), 1);
        if omitir {
            assert_eq!(juicio.verdict, VeredictoAuditoria::Block);
            assert!(juicio.findings[0].message.starts_with("AUDIT_INCOMPLETE:"));
            assert!(juicio.findings[0].message.contains("src/modulo-46.js"));
        } else {
            assert_eq!(juicio.verdict, VeredictoAuditoria::Pass);
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
