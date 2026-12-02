use super::*;

struct AuditorLotes {
    prompts: Mutex<Vec<String>>,
    bloquear_segundo: bool,
    cancelar: Option<Arc<AtomicBool>>,
}

impl Aislamiento for AuditorLotes {
    fn nombre(&self) -> &'static str { "auditor-lotes" }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        let mut prompts = self.prompts.lock().unwrap();
        prompts.push(sol.args.last().unwrap().clone());
        if let Some(cancelar) = &self.cancelar { cancelar.store(true, Ordering::SeqCst); }
        let verdict = if self.bloquear_segundo && prompts.len() == 2 { "BLOCK" } else { "PASS" };
        Ok(SalidaAislada {
            exit_code: 0,
            stdout: serde_json::json!({"result": serde_json::json!({
                "verdict": verdict, "findings": [{"file":"src/a.js","message":format!("parte {}", prompts.len()),"severity":"high"}]
            }).to_string()}).to_string(),
            stderr: String::new(),
        })
    }
}

fn pruebas() -> ResultadoPruebasAisladas {
    ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: "passed=1 failed=0".into() }
}

#[test]
fn auditor_invoca_por_lote_con_contexto_completo_y_combina_dictamen() {
    for bloquear in [false, true] {
        let (cfg, base, dir) = cfg_con_repo();
        let archivos: Vec<String> = ["src/a.js", "src/b.js", "src/c.js"].iter().map(|s| s.to_string()).collect();
        for archivo in &archivos { fs::write(dir.join(archivo), "// contenido\n".repeat(1800)).unwrap(); }
        let doble = Arc::new(AuditorLotes { prompts: Mutex::default(), bloquear_segundo: bloquear, cancelar: None });
        let proveedor = ProveedorMisionReal::nuevo(cfg, doble.clone(), vec![], false, Arc::new(AtomicBool::new(false)))
            .con_contexto_auditoria(base, archivos.clone());
        let respuesta = proveedor.auditar(&archivos, &pruebas(), 0).unwrap();
        assert_eq!(respuesta.verdict, if bloquear { VeredictoAuditoria::Block } else { VeredictoAuditoria::Pass });
        assert_eq!(respuesta.findings.len(), 3);
        let prompts = doble.prompts.lock().unwrap();
        assert_eq!(prompts.len(), 3);
        for (i, prompt) in prompts.iter().enumerate() {
            assert!(prompt.contains(&format!("parte {} de 3", i + 1)));
            assert!(prompt.contains("Archivos modificados: src/a.js, src/b.js, src/c.js"));
            assert_eq!(prompt.matches("diff --git").count(), 1);
        }
        assert_eq!(proveedor.ultimo_dictamen().unwrap()["audit_findings"].as_array().unwrap().len(), 3);
        drop(proveedor);
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn archivo_truncado_no_invoca_auditor_y_cancelacion_detiene_siguientes_lotes() {
    let (cfg, base, dir) = cfg_con_repo();
    fs::write(dir.join("src/a.js"), "// contenido\n".repeat(5000)).unwrap();
    let doble = Arc::new(AuditorLotes { prompts: Mutex::default(), bloquear_segundo: false, cancelar: None });
    let proveedor = ProveedorMisionReal::nuevo(cfg.clone(), doble.clone(), vec![], false, Arc::new(AtomicBool::new(false)))
        .con_contexto_auditoria(base.clone(), vec!["src/a.js".into()]);
    let respuesta = proveedor.auditar(&["src/a.js".into()], &pruebas(), 0).unwrap();
    assert_eq!(respuesta.verdict, VeredictoAuditoria::Block);
    assert!(respuesta.findings[0].message.starts_with("AUDIT_DIFF_TRUNCADO:"));
    assert!(doble.prompts.lock().unwrap().is_empty());
    drop(proveedor);
    let archivos = vec!["src/a.js".into(), "src/b.js".into()];
    for archivo in &archivos { fs::write(dir.join(archivo), "// contenido\n".repeat(1800)).unwrap(); }
    let cancelar = Arc::new(AtomicBool::new(false));
    let doble = Arc::new(AuditorLotes { prompts: Mutex::default(), bloquear_segundo: false, cancelar: Some(cancelar.clone()) });
    let proveedor = ProveedorMisionReal::nuevo(cfg, doble.clone(), vec![], false, cancelar)
        .con_contexto_auditoria(base, archivos.clone());
    assert!(proveedor.auditar(&archivos, &pruebas(), 0).unwrap_err().starts_with("RUN_CANCELLED"));
    assert_eq!(doble.prompts.lock().unwrap().len(), 1);
    drop(proveedor);
    fs::remove_dir_all(dir).unwrap();
}
