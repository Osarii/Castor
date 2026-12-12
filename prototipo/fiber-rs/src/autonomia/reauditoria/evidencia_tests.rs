use super::*;
use crate::isolation::{Aislamiento, SalidaAislada, SolicitudAislada};
use std::sync::atomic::AtomicUsize;

struct ArranqueNuevo(Arc<AtomicUsize>);
impl Aislamiento for ArranqueNuevo {
    fn nombre(&self) -> &'static str { "macos-sandbox-exec" }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        assert_eq!(sol.programa, "bun", "No debe implementar ni supervisar");
        self.0.fetch_add(1, Ordering::Relaxed);
        Ok(SalidaAislada { exit_code: 127, stdout: String::new(), stderr: "arranque nuevo: runtime ausente".into() })
    }
}

#[test]
fn reauditoria_descarta_el_arranque_fallido_y_vuelve_a_recoger_la_fase() {
    let repo = std::env::temp_dir().join(format!("reauditoria-evidencia-{}", Uuid::new_v4()));
    let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
    std::fs::write(repo.join("package.json"), r#"{"scripts":{"dev":"bun server.ts"}}"#).unwrap();
    let alcance = vec!["package.json".to_string()];
    let (snapshot, _) = SnapshotAuditoria::capturar(&repo, &base, &alcance).unwrap();
    for (despues, reutiliza) in [
        (json!({"aviso":"ARRANQUE_MOTOR: ARRANQUE_FALLIDO: --port 62271; causa=exit 127; vite: command not found"}), false),
        (json!({"aviso":"ARRANQUE_FALLIDO: causa=exit 127"}), false),
        (json!({"aviso":"sandbox-exec: sandbox_apply: Operation not permitted"}), false),
        (Value::Null, false),
        (json!({}), false),
        (json!({"endpoints":[{"ruta":"/api/salud", "estado":200, "respuesta":"ok"}]}), true),
    ] {
        let llamadas = Arc::new(AtomicUsize::new(0));
        let cfg = crate::agents::ConfigAgentes::desde_env(&HashMap::from([
            ("HOME".into(), repo.to_string_lossy().into_owned()),
        ]), repo.clone()).unwrap();
        let mut proveedor = ProveedorMisionReal::nuevo(cfg, Arc::new(ArranqueNuevo(llamadas.clone())),
            vec![], false, Arc::new(AtomicBool::new(false)));
        let mut ev = super::super::intento::evidencia_fallida("r", &serde_json::from_value(json!({
            "schema":"orchestor.mission/v1", "project":{"id":"p", "repo":repo,"base_commit":base},
            "objective":"Auditar", "assignments":[], "authorized_files":alcance,
        })).unwrap(), "Auditoría incompleta".into());
        ev.extra = json!({
            "plan_fase": crate::planificacion_fases::FasePrevista {
                area: "backend".into(), endpoints: vec!["/api/salud".into()], ..Default::default()
            },
            "arranque_fase":"Resumen original",
            "evidencia_fase":{"antes":{"nota":"conservar"}, "despues":despues},
            "comparacion_fase":"Comparación de la evidencia fallida",
        });
        hidratar_contexto_fase(&mut proveedor, &ev, &repo).unwrap();
        let evidencia = proveedor.evidencia_fase.lock().unwrap();
        if reutiliza {
            assert_eq!(llamadas.load(Ordering::Relaxed), 0);
            assert_eq!(evidencia["despues"], despues);
        } else {
            let nuevo = evidencia["despues"]["aviso"].as_str().unwrap();
            // El entorno de CI puede denegar loopback antes de invocar el proceso.
            let puerto_denegado = nuevo.starts_with("No se pudo abrir un puerto local:")
                && nuevo.contains("Operation not permitted");
            assert_eq!(llamadas.load(Ordering::Relaxed), usize::from(!puerto_denegado), "{evidencia}");
            assert!(puerto_denegado || nuevo.contains("arranque nuevo"), "{evidencia}");
        }
        assert!(!evidencia.to_string().contains("62271"));
        assert_eq!(evidencia["antes"]["nota"], "conservar");
        assert_eq!(proveedor.comparacion_fase.lock().unwrap().is_empty(), !reutiliza);
        assert_eq!(*proveedor.arranque_fase.lock().unwrap(), "Resumen original");
        snapshot.exigir(&repo, &alcance).unwrap();
    }
    std::fs::remove_dir_all(repo).unwrap();
}

#[test]
fn reutilizar_evidencia_exige_captura_y_endpoints_del_plan() {
    let plan = crate::planificacion_fases::FasePrevista {
        area: "frontend".into(), endpoints: vec!["/api/salud".into()], ..Default::default()
    };
    let datos = json!({"captura":"captura-original", "endpoints":[{"ruta":"/api/salud", "estado":200}]});
    assert!(evidencia_reutilizable(&datos, &plan));
    for (campo, valor) in [
        ("captura", Value::Null), ("captura", json!("")),
        ("endpoints", json!([])),
        ("endpoints", json!([{"ruta":"/api/salud", "estado":null, "aviso":"sin conexión"}])),
        ("error_contrato_arranque", json!("Contrato inválido")),
        ("aviso", json!("ARRANQUE_FALLIDO: causa=exit 127")),
    ] {
        let mut incompleta = datos.clone();
        incompleta[campo] = valor;
        assert!(!evidencia_reutilizable(&incompleta, &plan), "{incompleta}");
    }
}
