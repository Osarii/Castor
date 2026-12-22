use fiber_rs::autonomia::{comando, paso};
use fiber_rs::chat::{plan_por_fases, ContextoChat};
use fiber_rs::evidence::{EvidenciaCorrida, ReciboInvocacion};
use fiber_rs::misiones_activas::MisionesActivas;
use fiber_rs::objetivos::{EstadoTarea, NuevoObjetivo};
use fiber_rs::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
use fiber_rs::runner::EjecutorMision;
use serde_json::json;
use std::sync::{atomic::AtomicBool, Arc, Mutex};

struct Guion(Mutex<Vec<String>>);
impl EjecutorMision for Guion {
    fn ejecutar(
        &self,
        run_id: &str,
        project_id: &str,
        objetivo: &str,
        _: &Arc<AtomicBool>,
    ) -> Result<EvidenciaCorrida, String> {
        let mut llamadas = self.0.lock().unwrap();
        llamadas.push(objetivo.to_string());
        let pasa = llamadas.len() > 1;
        let recibo = |agent: &str, role: &str| ReciboInvocacion {
            rtk_tokens_ahorrados: None,
            contexto_codex: None,
            agent: agent.into(),
            role: role.into(),
            executable: agent.into(),
            exit_code: 0,
            termination: "CONFIRMED".into(),
            start_ms: Some(0),
            end_ms: Some(10),
            uso: None, modelo: None, costo_api: None, fecha_ms: None,
        };
        Ok(EvidenciaCorrida {
            file_diffs: vec![], before_capture_id: None, after_capture_id: None,
            run_id: run_id.into(),
            project_id: project_id.into(),
            mode: "mission".into(),
            status: if pasa { "VERIFIED" } else { "FAILED" }.into(),
            objective: objetivo.into(),
            changed_files: vec!["docs/fases/analisis.md".into()],
            provider_invocations: 3,
            receipts: vec![
                recibo("claude", "supervisor"),
                recibo("codex", "implementer"),
                recibo("claude", "auditor"),
            ],
            audit_verdict: Some(if pasa { "PASS" } else { "REPAIR" }.into()),
            error: (!pasa).then(|| "Fallo de prueba".into()),
            reason: None,
            extra: json!({}),
        })
    }
}

#[test]
fn la_segunda_fase_espera_verificacion_y_base_integrada() {
    let dir = std::env::temp_dir().join(format!("quimera-chat-{}", uuid::Uuid::new_v4()));
    let contexto = ContextoChat {
        proyecto_id: "chat".into(),
        repo: "/tmp/repo".into(),
        base_commit: "0123456789abcdef0123456789abcdef01234567".into(),
        test_command: Some("cargo test".into()),
        archivos_codigo: vec!["src/main.rs".into()],
        archivos_pruebas: vec!["tests/aceptacion.rs".into()],
        carpeta_docs: None,
        agente_primario: "codex".into(),
        agente_reemplazo: "antigravity".into(),
    };
    let mut plan: NuevoObjetivo = plan_por_fases("crm para empanadas", &contexto).unwrap();
    assert!(plan.clone().construir().ejecucion_automatica(), "los planes nuevos corren solos");
    // Un plan anterior al despacho automático: sin fase prevista en el manifiesto ni en el id.
    for t in &mut plan.tareas {
        t.id = t.id.replace("fase-", "previa-");
        for d in &mut t.depende_de { *d = d.replace("fase-", "previa-"); }
        for v in &mut t.variantes {
            if let Some(datos) = v.manifiesto.get_mut("datos_proyecto").and_then(|d| d.as_object_mut()) { datos.remove("plan_fase"); }
        }
    }
    let id = plan.solicitud_id.clone();
    let guion = Arc::new(Guion(Mutex::new(Vec::new())));
    let ejecutor: Arc<dyn EjecutorMision> = guion.clone();
    // Una tarea guardada antes de p42 conserva sus aprobaciones y alcance.
    let creado = plan.construir();
    JsonObjetivosStore::abrir(&dir).unwrap().crear(&creado).unwrap();
    assert!(creado.pausado && !creado.ejecucion_automatica());
    comando(&dir, ejecutor, "continuar", json!({"id":id})).unwrap();
    let mut db = JsonObjetivosStore::abrir(&dir).unwrap();
    let misiones = MisionesActivas::nueva(1);
    paso(&mut db, guion.as_ref(), &dir, &misiones).unwrap();
    assert_ne!(
        db.obtener(&id).unwrap().tareas[0].estado,
        EstadoTarea::Verificada
    );
    assert_eq!(db.obtener(&id).unwrap().tareas[1].intentos, 0);
    paso(&mut db, guion.as_ref(), &dir, &misiones).unwrap();
    assert_eq!(
        db.obtener(&id).unwrap().tareas[0].estado,
        EstadoTarea::Verificada
    );
    paso(&mut db, guion.as_ref(), &dir, &misiones).unwrap();
    assert_eq!(db.obtener(&id).unwrap().tareas[1].intentos, 0);
    drop(db);
    comando(
        &dir,
        Arc::new(fiber_rs::runner::EjecutorFailClosed),
        "confirmar_integracion",
        json!({"id":id,"tarea":"plan","base_commit":"0123456789abcdef0123456789abcdef01234567"}),
    )
    .unwrap();
    let mut db = JsonObjetivosStore::abrir(&dir).unwrap();
    paso(&mut db, guion.as_ref(), &dir, &misiones).unwrap();
    assert_eq!(db.obtener(&id).unwrap().tareas[1].intentos, 1);
    let _ = std::fs::remove_dir_all(&dir);
}
