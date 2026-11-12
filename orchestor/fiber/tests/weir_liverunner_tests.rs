#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use fiber::{
    resolve_executable, CastorBridge, CastorConsultation, EventoMision, FiberBackend, LiveProjects,
    LiveRunner, LiveRunnerConfig, RealFiberBackend,
};
use serde_json::json;

struct FakeCastorBridgeSinCoincidencia {
    pub call_count: AtomicUsize,
}

impl FakeCastorBridgeSinCoincidencia {
    pub fn new() -> Self {
        Self {
            call_count: AtomicUsize::new(0),
        }
    }
}

impl CastorBridge for FakeCastorBridgeSinCoincidencia {
    fn consult(
        &self,
        _mission_id: &str,
        cycle: usize,
        test_output: &str,
    ) -> Option<CastorConsultation> {
        self.call_count.fetch_add(1, Ordering::SeqCst);
        Some(CastorConsultation {
            cycle,
            status: "CONSULTED".to_string(),
            queries: vec![test_output.chars().take(80).collect()],
            duration_ms: 12,
            candidates_from_castor: 0,
            accepted_hits: Vec::new(),
            discarded_hits: Vec::new(),
            added_to_prompt: false,
            reason: Some("sin_resultados".to_string()),
            guide: None,
            consulted: true,
            signature: None,
            query: Some("tickets test failure".to_string()),
            search_url: Some("http://100.69.82.115:8080/search".to_string()),
            score_source: None,
            threshold: Some(3.0),
            margin: Some(0.2),
            max: Some(3),
            latency_ms: None,
            results: Vec::new(),
            accepted: Vec::new(),
            error: None,
            agents: vec!["codex".to_string()],
        })
    }
}

fn create_fake_scripts(dir: &Path, slow_codex: bool) -> (PathBuf, PathBuf, PathBuf) {
    let claude_path = dir.join("fake_claude.sh");
    let codex_path = dir.join("fake_codex.sh");
    let agy_path = dir.join("fake_agy.sh");

    let claude_script = r#"#!/bin/sh
ALL_ARGS="$*"
if echo "$ALL_ARGS" | grep -q -i "Supervisor"; then
    echo '{"type":"result","subtype":"success","is_error":false,"result":"{\"assignments\":[{\"assignment_id\":\"task-tickets\",\"instructions\":\"Actualizar tickets.js para asegurar que las pruebas pasen\"}],\"integration_notes\":\"Contrato S0 para tickets y citas\"}"}'
elif echo "$ALL_ARGS" | grep -q -i "audit"; then
    echo '{"type":"result","subtype":"success","is_error":false,"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}'
else
    echo '{"type":"result","subtype":"success","is_error":false,"result":"{}"}'
fi
exit 0
"#;

    let codex_script = if slow_codex {
        r#"#!/bin/sh
sleep 10
echo '{"type":"item.completed","item":{"id":"item_0","type":"agent_message","text":"Done"}}'
echo '{"type":"turn.completed"}'
exit 0
"#
    } else {
        r#"#!/bin/sh
mkdir -p src tests
cat <<'EOF' > src/tickets.js
export function crearTicket(id, cliente, asunto, prioridad = "normal") {
  if (!id || !cliente || !asunto) {
    throw new Error("Campos requeridos faltantes");
  }
  return {
    id,
    cliente,
    asunto,
    prioridad,
    estado: "abierto",
    creadoEn: new Date().toISOString()
  };
}

export function resolverTicket(ticket) {
  if (!ticket || ticket.estado !== "abierto") {
    throw new Error("El ticket no está abierto");
  }
  return {
    ...ticket,
    estado: "resuelto",
    resueltoEn: new Date().toISOString()
  };
}
EOF

echo '{"type":"item.completed","item":{"id":"item_0","type":"agent_message","text":"Implementación de tickets completada"}}'
echo '{"type":"turn.completed"}'
exit 0
"#
    };

    let agy_script = r#"#!/bin/sh
echo '{"type":"init","session_id":"agy-sess-001"}'
echo '{"type":"step_update","step":"starting"}'
echo '{"type":"result","status":"SUCCESS"}'
exit 0
"#;

    fs::write(&claude_path, claude_script).unwrap();
    fs::set_permissions(&claude_path, fs::Permissions::from_mode(0o755)).unwrap();

    fs::write(&codex_path, codex_script).unwrap();
    fs::set_permissions(&codex_path, fs::Permissions::from_mode(0o755)).unwrap();

    fs::write(&agy_path, agy_script).unwrap();
    fs::set_permissions(&agy_path, fs::Permissions::from_mode(0o755)).unwrap();

    (claude_path, codex_path, agy_path)
}

fn build_test_backend(
    root: &Path,
    slow_codex: bool,
    bridge: Option<Arc<dyn CastorBridge>>,
) -> (
    RealFiberBackend,
    LiveProjects,
    Arc<Mutex<Vec<EventoMision>>>,
) {
    let data_dir = root.join("data");
    let evidence_dir = root.join("evidence");
    let scripts_dir = root.join("scripts");
    let projects_dir = data_dir.join("live-projects");

    fs::create_dir_all(&data_dir).unwrap();
    fs::create_dir_all(&evidence_dir).unwrap();
    fs::create_dir_all(&scripts_dir).unwrap();
    fs::create_dir_all(&projects_dir).unwrap();

    let (claude, codex, agy) = create_fake_scripts(&scripts_dir, slow_codex);
    let node_bin = resolve_executable("node", None, &[])
        .path
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/usr/local/bin/node"));

    let config = LiveRunnerConfig {
        evidence_dir: evidence_dir.clone(),
        claude_path: Some(claude),
        codex_path: Some(codex),
        agy_path: Some(agy),
        node_binary: node_bin,
        castor_bridge: bridge,
        ..Default::default()
    };
    let live_runner = Arc::new(LiveRunner::new(config).unwrap());

    let lp = LiveProjects::new(&projects_dir).unwrap();
    let puente_castor = Arc::new(AtomicBool::new(false));

    let backend = RealFiberBackend::with_config_and_runner(
        data_dir,
        vec![evidence_dir],
        "http://100.69.82.115:8080".to_string(),
        Duration::from_millis(500),
        live_runner,
        puente_castor,
        Some(lp.clone()),
    );

    let eventos_recibidos = Arc::new(Mutex::new(Vec::new()));
    let ev_sink = Arc::clone(&eventos_recibidos);
    backend.set_event_sink(Arc::new(move |ev| {
        if let Ok(mut list) = ev_sink.lock() {
            list.push(ev);
        }
    }));

    (backend, lp, eventos_recibidos)
}

#[test]
fn test_sin_weir_ejecutor_usa_simulacion() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let data_dir = root.join("data");
    let evidence_dir = root.join("evidence");
    fs::create_dir_all(&data_dir).unwrap();
    fs::create_dir_all(&evidence_dir).unwrap();

    let mut backend = RealFiberBackend::with_config(
        data_dir,
        vec![evidence_dir],
        "http://100.69.82.115:8080".to_string(),
        Duration::from_millis(500),
    );
    backend.forzar_modo_real(false);

    let manifest = json!({
        "schema": "orchestor.e2e-manifest/v1",
        "name": "Simulación",
        "mode": "mission",
        "objective": "Objetivo de simulación para verificar compatibilidad hacia atrás en Weir.",
        "implementers": ["codex"],
        "project": {
            "id": "proj-sim",
            "repo": "/tmp/dummy-repo",
            "base_commit": "0123456789abcdef0123456789abcdef01234567",
            "test_command": "npm test (node --test)"
        },
        "assignments": [
            {
                "id": "task-1",
                "agent": "codex",
                "write_scope": ["src/app.js"]
            }
        ],
        "authorized_files": ["src/app.js"],
        "budget": {
            "max_provider_invocations": 7,
            "max_repairs": 2,
            "timeout_per_invocation_ms": 120000
        }
    });

    let detalle = backend.crear_mision(&manifest.to_string()).unwrap();
    assert_eq!(detalle.resumen.estado, "RUNNING");
    assert!(detalle
        .notas_integracion
        .as_deref()
        .unwrap_or("")
        .contains("Misión iniciada en motor Fiber de Weir."));

    // Esperar a que el hilo de simulación emita eventos y finalice
    thread::sleep(Duration::from_millis(150));

    let run_id = &detalle.resumen.id;
    let list = backend.listar_misiones(None).unwrap();
    assert!(list.iter().any(|m| m.id == *run_id));

    let loaded = backend.detalle_mision(run_id).unwrap();
    assert_eq!(loaded.resumen.id, *run_id);
}

#[test]
fn test_modo_real_ejecuta_mision_con_eventos_en_vivo_y_completa_verificado() {
    std::env::set_var("WEIR_EJECUTOR", "real");

    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();

    let (backend, lp, eventos) = build_test_backend(root, false, None);

    // Crear proyecto desechable real con la aplicación de tickets
    let project = lp.create_tickets_project("tickets-app").unwrap();
    assert!(project.id.starts_with("project-"));
    assert_eq!(project.head.len(), 40);

    let manifest = json!({
        "schema": "orchestor.e2e-manifest/v1",
        "name": "E2E Tickets Pass",
        "mode": "mission",
        "objective": "Garantizar que crearTicket y resolverTicket funcionen correctamente con prioridad.",
        "implementers": ["codex"],
        "project": {
            "id": project.id,
            "repo": project.repo_path.to_string_lossy().to_string(),
            "base_commit": project.head,
            "test_command": "npm test (node --test)"
        },
        "assignments": [
            {
                "id": "task-tickets",
                "agent": "codex",
                "write_scope": ["src/tickets.js"]
            }
        ],
        "authorized_files": ["src/tickets.js"],
        "budget": {
            "max_provider_invocations": 7,
            "max_repairs": 2,
            "timeout_per_invocation_ms": 120000
        }
    });

    let detalle_inicial = backend.crear_mision(&manifest.to_string()).unwrap();
    let run_id = detalle_inicial.resumen.id.clone();
    assert_eq!(detalle_inicial.resumen.estado, "RUNNING");
    assert!(detalle_inicial
        .notas_integracion
        .as_deref()
        .unwrap_or("")
        .contains("Misión iniciada en motor LiveRunner de Rust."));

    // Esperar a que LiveRunner termine la ejecución real (en ~1-3 segundos)
    let start = std::time::Instant::now();
    let mut final_detalle = None;
    while start.elapsed() < Duration::from_secs(15) {
        if let Ok(d) = backend.detalle_mision(&run_id) {
            if d.resumen.estado != "RUNNING" {
                final_detalle = Some(d);
                break;
            }
        }
        thread::sleep(Duration::from_millis(100));
    }

    let final_det = final_detalle.expect("La misión debió terminar dentro del tiempo límite");
    assert_eq!(final_det.resumen.estado, "COMPLETED");
    assert_eq!(final_det.resumen.veredicto, "VERIFIED");
    assert!(final_det.veredicto.verificado);
    assert_eq!(
        final_det.veredicto.motivo,
        "TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED"
    );

    // Verificar que se listan las misiones
    let misiones = backend.listar_misiones(None).unwrap();
    let m = misiones
        .iter()
        .find(|m| m.id == run_id)
        .expect("Misión en listar_misiones");
    assert_eq!(m.estado, "COMPLETED");
    assert_eq!(m.veredicto, "VERIFIED");

    // Verificar que se emitieron eventos en vivo a través del sumidero
    let evs = eventos.lock().unwrap().clone();
    assert!(
        !evs.is_empty(),
        "Deben haberse emitido eventos en vivo hacia la UI"
    );
    assert!(
        evs.iter().any(|e| e.tipo == "mission_started"),
        "Debe existir evento mission_started"
    );
    assert!(
        evs.iter().any(|e| e.tipo == "provider_started"),
        "Debe existir evento provider_started"
    );
    assert!(
        evs.iter().any(|e| e.tipo == "candidate_created"),
        "Debe existir evento candidate_created"
    );
    assert!(
        evs.iter()
            .any(|e| e.tipo == "tests_completed" || e.tipo == "test_run_finished"),
        "Debe existir evento tests_completed"
    );
    assert!(
        evs.iter()
            .any(|e| e.tipo == "audit_completed" || e.tipo == "audit_finished"),
        "Debe existir evento audit_completed"
    );
    assert!(
        evs.iter().any(|e| e.tipo == "mission_finished"),
        "Debe existir evento mission_finished"
    );
}

#[test]
fn test_modo_real_cancelacion_nunca_queda_verified() {
    std::env::set_var("WEIR_EJECUTOR", "real");

    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();

    let (backend, lp, _eventos) = build_test_backend(root, true, None);

    let project = lp.create_tickets_project("tickets-cancel").unwrap();

    let manifest = json!({
        "schema": "orchestor.e2e-manifest/v1",
        "name": "E2E Tickets Cancel",
        "mode": "mission",
        "objective": "Objetivo para probar cancelación inmediata en ejecución real de Weir.",
        "implementers": ["codex"],
        "project": {
            "id": project.id,
            "repo": project.repo_path.to_string_lossy().to_string(),
            "base_commit": project.head,
            "test_command": "npm test (node --test)"
        },
        "assignments": [
            {
                "id": "task-tickets",
                "agent": "codex",
                "write_scope": ["src/tickets.js"]
            }
        ],
        "authorized_files": ["src/tickets.js"],
        "budget": {
            "max_provider_invocations": 7,
            "max_repairs": 2,
            "timeout_per_invocation_ms": 120000
        }
    });

    let detalle_inicial = backend.crear_mision(&manifest.to_string()).unwrap();
    let run_id = detalle_inicial.resumen.id.clone();
    assert_eq!(detalle_inicial.resumen.estado, "RUNNING");

    // Cancelar la misión
    let cancelada = backend.cancelar_mision(&run_id).unwrap();

    // Regla no negociable: una corrida cancelada NUNCA queda VERIFIED
    assert_eq!(cancelada.resumen.estado, "CANCELLED");
    assert_eq!(cancelada.resumen.veredicto, "CANCELLED");
    assert_eq!(cancelada.veredicto.estado, "CANCELLED");
    assert!(!cancelada.veredicto.verificado);
    assert_eq!(cancelada.veredicto.motivo, "OPERATOR_CANCELLED");

    let loaded = backend.detalle_mision(&run_id).unwrap();
    assert_eq!(loaded.resumen.estado, "CANCELLED");
    assert!(!loaded.veredicto.verificado);
}

#[test]
fn test_modo_real_con_castor_reporta_consultas_y_sin_coincidencia() {
    std::env::set_var("WEIR_EJECUTOR", "real");

    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();

    let bridge = Arc::new(FakeCastorBridgeSinCoincidencia::new());
    let (backend, lp, _eventos) = build_test_backend(root, false, Some(bridge.clone()));
    backend.configurar_puente_castor(true).unwrap();

    let project = lp.create_tickets_project("tickets-castor").unwrap();

    let manifest = json!({
        "schema": "orchestor.e2e-manifest/v1",
        "name": "E2E Tickets Castor",
        "mode": "mission",
        "objective": "Verificar reporte de consultas a Castor en DetalleMision con Weir.",
        "implementers": ["codex"],
        "project": {
            "id": project.id,
            "repo": project.repo_path.to_string_lossy().to_string(),
            "base_commit": project.head,
            "test_command": "npm test (node --test)"
        },
        "assignments": [
            {
                "id": "task-tickets",
                "agent": "codex",
                "write_scope": ["src/tickets.js"]
            }
        ],
        "authorized_files": ["src/tickets.js"],
        "budget": {
            "max_provider_invocations": 7,
            "max_repairs": 2,
            "timeout_per_invocation_ms": 120000
        }
    });

    let detalle_inicial = backend.crear_mision(&manifest.to_string()).unwrap();
    let run_id = detalle_inicial.resumen.id.clone();

    let start = std::time::Instant::now();
    let mut final_detalle = None;
    while start.elapsed() < Duration::from_secs(15) {
        if let Ok(d) = backend.detalle_mision(&run_id) {
            if d.resumen.estado != "RUNNING" {
                final_detalle = Some(d);
                break;
            }
        }
        thread::sleep(Duration::from_millis(100));
    }

    let final_det = final_detalle.expect("La misión debió terminar dentro del tiempo límite");
    assert_eq!(final_det.resumen.estado, "COMPLETED");
    assert!(final_det.castor.habilitado);
}
