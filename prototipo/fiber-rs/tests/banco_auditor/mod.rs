use super::*;
use crate::isolation::aislamiento_nativo;
use crate::safe_git::head_sha;
use serde_json::json;

struct AuditorSimulado(Value);

impl Aislamiento for AuditorSimulado {
    fn nombre(&self) -> &'static str { "auditor-simulado" }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        let prompt = sol.args.last().unwrap();
        assert!(prompt.contains("Rutas por revisar en esta parte"));
        assert!(prompt.contains("src/a.js"));
        assert!(prompt.contains("Pruebas: éxito"));
        Ok(SalidaAislada {
            exit_code: 0, stdout: json!({"result": self.0.to_string()}).to_string(), stderr: String::new(),
        })
    }
}

#[test]
#[ignore = "Arnés manual de auditoría; el modo real usa la cuenta del operador"]
fn correr_caso() {
    let ruta = std::env::var_os("BANCO_ENTRADA_AUDITOR").unwrap();
    let entrada: Value = serde_json::from_slice(&fs::read(ruta).unwrap()).unwrap();
    let repo = PathBuf::from(entrada["repo"].as_str().unwrap());
    let base = head_sha(&repo).unwrap();
    let archivos = archivos_modificados(&repo).unwrap();
    assert!(!archivos.is_empty(), "El caso debe modificar el candidato");
    let simulado = !entrada["simulado"].is_null();
    let (agente, config, aislamiento): (&str, _, Arc<dyn Aislamiento>) = if simulado {
        let (mut config, _, temporal) = cfg_con_repo();
        fs::remove_dir_all(temporal).unwrap();
        config.worktree = repo;
        ("claude", config, Arc::new(AuditorSimulado(entrada["simulado"].clone())))
    } else {
        let agente = std::env::var("BANCO_AGENTE").unwrap_or_else(|_| "claude".into());
        let agente = match agente.as_str() { "claude" => "claude", "codex" => "codex", "agy" => "agy", _ => panic!("Auditor desconocido") };
        (agente, ConfigAgentes::desde_env(&std::env::vars().collect(), repo).unwrap(), aislamiento_nativo().into())
    };
    let alcance: Vec<String> = serde_json::from_value(entrada["alcance"].clone()).unwrap();
    let proveedor = ProveedorMisionReal::nuevo(config, aislamiento, vec![], false, Arc::new(AtomicBool::new(false)))
        .con_contexto_auditoria(base, alcance)
        .con_objetivo_auditoria(entrada["criterio"].as_str().unwrap())
        .con_auditor(agente)
        .con_config_auditor(Some(ConfigModelo { modelo: std::env::var("BANCO_MODELO").ok(), esfuerzo: None }))
        .con_timeout(Some(180_000));
    let pruebas = ResultadoPruebasAisladas {
        ok: true, passed: 0, failed: 0, output: entrada["salida_pruebas"].as_str().unwrap().into(),
    };
    let inicio = Instant::now();
    let resultado = match proveedor.auditar(&archivos, &pruebas, 0) {
        Ok(r) => {
            let incompleta = r.findings.iter().any(|h| h.message.starts_with("AUDIT_INCOMPLETE:"));
            let veredicto = if incompleta { "AUDIT_INCOMPLETE" } else { match r.verdict {
                VeredictoAuditoria::Pass => "PASS", VeredictoAuditoria::Repair => "REPAIR", VeredictoAuditoria::Block => "BLOCK",
            }};
            json!({"veredicto": veredicto, "hallazgos": r.findings})
        }
        Err(e) => json!({"veredicto": "ERROR", "error": crate::secretos::redactar(&e)}),
    };
    println!("BANCO_AUDITOR {}", json!({
        "resultado": resultado, "ms": inicio.elapsed().as_millis(), "auditor": agente,
        "simulado": simulado, "recibos": proveedor.recibos().iter().map(|r| json!({"agente":r.agent,"modelo":r.modelo})).collect::<Vec<_>>()
    }));
}
