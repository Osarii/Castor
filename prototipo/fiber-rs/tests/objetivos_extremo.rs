//! Flujo persistente de punta a punta con dobles de prueba (sin misión real ni proveedores):
//! crear -> continuar -> pasos del trabajador -> fallos y sustitución -> verificación -> reapertura.
use fiber_rs::autonomia::{comando, paso};
use fiber_rs::evidence::{EvidenciaCorrida, ReciboInvocacion};
use fiber_rs::misiones_activas::MisionesActivas;
use fiber_rs::objetivo_reinicio::recuperar;
use fiber_rs::objetivos::*;
use fiber_rs::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
use fiber_rs::runner::EjecutorMision;
use serde_json::json;
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

/// Doble: los fallos por proyecto se programan; después aprueba.
struct Guion {
    fallos_por_proyecto: HashMap<String, u32>,
    llamadas: Mutex<Vec<(String, String)>>,
}

impl EjecutorMision for Guion {
    fn ejecutar(
        &self,
        run_id: &str,
        project_id: &str,
        objetivo: &str,
        _: &Arc<AtomicBool>,
    ) -> Result<EvidenciaCorrida, String> {
        let mut llamadas = self.llamadas.lock().unwrap();
        llamadas.push((project_id.to_string(), run_id.to_string()));
        let previas = llamadas.iter().filter(|(p, _)| p == project_id).count() as u32;
        let falla = previas <= *self.fallos_por_proyecto.get(project_id).unwrap_or(&0);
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
            status: if falla { "FAILED" } else { "VERIFIED" }.into(),
            objective: objetivo.into(),
            changed_files: vec!["src/main.rs".into()],
            provider_invocations: 3,
            receipts: vec![recibo("claude", "supervisor"), recibo("codex", "implementer"), recibo("claude", "auditor")],
            audit_verdict: Some(if falla { "REPAIR" } else { "PASS" }.into()),
            error: falla.then(|| format!("fallo programado {previas} en {project_id}")),
            reason: None,
            extra: json!({}),
        })
    }
}

fn manifiesto(proyecto: &str, agente: &str) -> serde_json::Value {
    json!({
        "schema":"orchestor.mission/v1","name":"Misión Test",
        "project":{"id":proyecto,"repo":"/tmp/repo","base_commit":"0123456789abcdef0123456789abcdef01234567","test_command":"cargo test"},
        "objective":"Construir persistencia limpia",
        "assignments":[{"id":"asig-1","agent":agente,"write_scope":["src/main.rs"]}],
        "authorized_files":["src/main.rs"],
        "budget":{"max_provider_invocations":3,"max_repairs":0,"timeout_per_invocation_ms":60000}
    })
}

fn tarea(id: &str, proyecto: &str) -> serde_json::Value {
    json!({"id":id,"criterio":"Pruebas y auditoría pasan","variantes":[
        {"agente":"codex","manifiesto":manifiesto(proyecto, "codex")},
        {"agente":"antigravity","manifiesto":manifiesto(proyecto, "antigravity")}
    ]})
}

#[test]
fn flujo_persistente_completo_con_fallos_sustitucion_y_reapertura() {
    let dir = std::env::temp_dir().join(format!("quimera-extremo-{}", uuid::Uuid::new_v4()));
    let sid = uuid::Uuid::new_v4().to_string();
    let ejecutor = Arc::new(Guion {
        fallos_por_proyecto: HashMap::from([("pa".to_string(), 4)]), // a: 3 con codex, 1 con antigravity, luego pasa
        llamadas: Mutex::new(Vec::new()),
    });
    let dinamico: Arc<dyn EjecutorMision> = ejecutor.clone();

    // Reabre una tarea heredada: los modos nuevos se prueban en permisos/tests.rs.
    let entrada: NuevoObjetivo = serde_json::from_value(json!({"solicitud_id":sid,"titulo":"Flujo completo",
        "politica":{"modo":"autonomo_controlado","intentos_por_agente":3,"intentos_totales":8,"sustituciones":1,"estancamiento":5},
        "tareas":[tarea("a","pa"), tarea("b","pb")]})).unwrap();
    entrada.validar().unwrap();
    let creado = entrada.construir();
    JsonObjetivosStore::abrir(&dir).unwrap().crear(&creado).unwrap();
    assert!(creado.pausado);

    // Pausado: el trabajador no despacha nada.
    let mut db = JsonObjetivosStore::abrir(&dir).unwrap();
    let misiones = MisionesActivas::nueva(1);
    paso(&mut db, ejecutor.as_ref(), &dir, &misiones).unwrap();
    assert!(ejecutor.llamadas.lock().unwrap().is_empty());

    // Idempotencia: repetir la solicitud no duplica el objetivo.
    drop(db);
    comando(&dir, dinamico.clone(), "continuar", json!({"id": sid})).unwrap();
    let mut db = JsonObjetivosStore::abrir(&dir).unwrap();
    for _ in 0..30 {
        paso(&mut db, ejecutor.as_ref(), &dir, &misiones).unwrap();
        if db.listar().unwrap()[0].estado() == EstadoObjetivo::Verificado {
            break;
        }
    }

    let o = db.obtener(&sid).unwrap();
    assert_eq!(o.estado(), EstadoObjetivo::Verificado, "{:?}", o.tareas.iter().map(|t| (&t.estado, &t.motivo)).collect::<Vec<_>>());
    let a = &o.tareas[0];
    assert_eq!(a.intentos, 5, "3 con codex + 1 fallo y 1 acierto con antigravity");
    assert_eq!(a.variante, 1);
    assert_eq!(o.tareas[1].intentos, 1);
    assert_eq!(a.historial_misiones.len(), 5);
    // Cada intento se despachó exactamente una vez.
    assert_eq!(ejecutor.llamadas.lock().unwrap().len(), 6);
    assert_eq!(o.invocaciones_reservadas, 18);

    // Diario de eventos y reporte coherentes.
    let eventos = db.eventos(&sid).unwrap();
    let eventos = eventos.as_array().unwrap();
    assert!(eventos.iter().filter(|e| e["tipo"] == "intento_reservado").count() == 6);
    let reporte = db.reporte(&sid).unwrap();
    assert!(!reporte.is_null());

    // Reapertura: nada se repite ni se corrompe; la recuperación no cambia un objetivo cerrado.
    drop(db);
    let mut db = JsonObjetivosStore::abrir(&dir).unwrap();
    recuperar(&mut db, &dir).unwrap();
    for _ in 0..3 {
        paso(&mut db, ejecutor.as_ref(), &dir, &misiones).unwrap();
    }
    let o = db.obtener(&sid).unwrap();
    assert_eq!(o.estado(), EstadoObjetivo::Verificado);
    assert_eq!(ejecutor.llamadas.lock().unwrap().len(), 6);

    let _ = std::fs::remove_dir_all(&dir);
}
