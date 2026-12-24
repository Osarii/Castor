use super::*;
use crate::planificacion_fases::FasePrevista;

struct CodexFalso(Mutex<Vec<String>>);
impl Aislamiento for CodexFalso {
    fn nombre(&self) -> &'static str { "codex-falso" }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        self.0.lock().unwrap().push(sol.args.last().unwrap().clone());
        Ok(SalidaAislada { exit_code: 0, stdout: r#"{"type":"turn.completed","usage":{"input_tokens":1,"output_tokens":1}}"#.into(), stderr: String::new() })
    }
}

fn consignas(pedido_en_repo: &str) -> (String, String) {
    let (cfg, sha, dir) = cfg_con_repo();
    fs::write(cfg.worktree.join("PEDIDO.md"), pedido_en_repo).unwrap();
    let mut m = manifiesto_prueba(sha);
    m.assignments.truncate(1);
    m.assignments[0].agent = "codex".into();
    let plan = FasePrevista {
        id: "1".into(), titulo: "Cola".into(), pasos: vec!["PASO_DEL_PLAN".into()], pruebas: vec!["PRUEBA_PREVISTA".into()],
        criterios: vec!["CRITERIO_VIGENTE".into()], ruta_captura: Some("/".into()), ..Default::default()
    };
    let pedido = (0..20).map(|n| format!("Regla {n}\n")).collect::<String>();
    m.datos_proyecto = Some(serde_json::json!({"plan_fase": plan, "pedido_aceptado": pedido}));
    let codex = Arc::new(CodexFalso(Mutex::default()));
    let proveedor = ProveedorMisionReal::nuevo(cfg, codex.clone(), vec![], false, Arc::new(AtomicBool::new(false))).con_plan_fase(&m);
    proveedor.implementar_sesion(&m.assignments[0], "Objetivo", "Hazlo", 0, None).unwrap();
    proveedor.implementar_correccion(&m.assignments[0], "Objetivo", "Corrígelo", 1, None).unwrap();
    let mut textos = codex.0.lock().unwrap().clone();
    let _ = fs::remove_dir_all(dir);
    let correccion = textos.pop().unwrap();
    (textos.pop().unwrap(), correccion)
}

#[test]
fn la_correccion_conserva_criterios_y_no_encarga_repetir_la_fase() {
    let (construccion, correccion) = consignas("Otro documento");
    for texto in ["PASO_DEL_PLAN", "PRUEBA_PREVISTA", "CRITERIO_VIGENTE", "Regla 7", "Corre la suite completa solo al cierre"] {
        assert!(construccion.contains(texto), "{texto}");
    }
    for texto in ["CRITERIO_VIGENTE", "Regla 7", "Alcance exacto autorizado", "Corrígelo", "No corras la suite completa", "Quimera toma y revisa las capturas"] {
        assert!(correccion.contains(texto), "{texto}");
    }
    for texto in ["PASO_DEL_PLAN", "PRUEBA_PREVISTA", "Corre la suite completa solo al cierre", "avance.json"] {
        assert!(!correccion.contains(texto), "{texto}");
    }
    // Un PEDIDO.md distinto del aprobado se sigue leyendo.
    assert!(!construccion.contains("PEDIDO.md repite") && !correccion.contains("PEDIDO.md repite"));
}

#[test]
fn el_pedido_repetido_no_se_lee_dos_veces_y_sus_diferencias_se_entregan() {
    let archivo = (0..20).map(|n| format!("Regla {n}\n")).collect::<String>() + "Regla propia del archivo\n";
    let (construccion, correccion) = consignas(&archivo);
    for texto in [construccion, correccion] {
        assert!(texto.contains("PEDIDO.md repite el pedido aprobado"));
        assert!(texto.contains("\n> Regla propia del archivo"));
        assert!(!texto.contains("\n> Regla 7"));
    }
}

#[test]
fn solo_codex_recibe_la_regla_de_juntar_comandos() {
    let (_, sha, dir) = cfg_con_repo();
    let mut asignacion = manifiesto_prueba(sha).assignments[0].clone();
    for (agente, junta) in [("codex", true), ("claude", false), ("agy", false), ("antigravity", false)] {
        asignacion.agent = agente.into();
        for prompt in [prompt_implementador(&asignacion, "o", "i"), prompt_correccion(&asignacion, "o", "i", "", false)] {
            assert_eq!(prompt.contains("Junta en un solo comando"), junta, "{agente}");
        }
    }
    let _ = fs::remove_dir_all(dir);
}
