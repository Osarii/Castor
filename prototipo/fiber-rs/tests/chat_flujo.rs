use fiber_rs::autonomia::{comando, paso};
use fiber_rs::chat::{plan_por_fases, ContextoChat};
use fiber_rs::evidence::{EvidenciaCorrida, ReciboInvocacion};
use fiber_rs::mission::ManifiestoMision;
use fiber_rs::misiones_activas::MisionesActivas;
use fiber_rs::objetivos::{EstadoTarea, NuevoObjetivo};
use fiber_rs::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
use fiber_rs::runner::EjecutorMision;
use fiber_rs::safe_git::{git_seguro, head_sha, inicializar_repo_desechable};
use serde_json::json;
use std::sync::{atomic::AtomicBool, Arc, Mutex};

struct Guion(Mutex<Vec<String>>);
impl EjecutorMision for Guion {
    fn ejecutar_manifiesto(
        &self,
        m: &ManifiestoMision,
        run_id: &str,
        cancelado: &Arc<AtomicBool>,
    ) -> Result<EvidenciaCorrida, String> {
        let copia = std::path::Path::new(&m.project.repo);
        // Cada fase arranca desde una base que ya trae el trabajo integrado de la anterior.
        let previas = self.0.lock().unwrap().clone();
        if previas.iter().any(|o| o != &m.objective) {
            assert_eq!(head_sha(copia)?, m.project.base_commit);
            assert!(copia.join("docs/fases/analisis.md").is_file());
        }
        // El primer intento falla sin dejar cambios, así se reintenta solo.
        if !previas.is_empty() {
            let destino = copia.join(&m.authorized_files[0]);
            std::fs::create_dir_all(destino.parent().unwrap()).unwrap();
            std::fs::write(destino, run_id).unwrap();
        }
        let mut evidencia = self.ejecutar(run_id, &m.project.id, &m.objective, cancelado)?;
        evidencia.changed_files = if previas.is_empty() { vec![] } else { vec![m.authorized_files[0].clone()] };
        Ok(evidencia)
    }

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
    let repo = dir.join("repo");
    inicializar_repo_desechable(&repo).unwrap();
    std::fs::write(repo.join("LEEME.md"), "base\n").unwrap();
    git_seguro(&repo, &["add", "-A"]).unwrap();
    git_seguro(&repo, &["commit", "-m", "base"]).unwrap();
    let base = head_sha(&repo).unwrap();
    let data = dir.join("data");
    let contexto = ContextoChat {
        proyecto_id: "chat".into(),
        repo: repo.to_string_lossy().into_owned(),
        base_commit: base.clone(),
        test_command: Some("cargo test".into()),
        archivos_codigo: vec!["src/main.rs".into()],
        archivos_pruebas: vec!["tests/aceptacion.rs".into()],
        carpeta_docs: None,
        agente_primario: "codex".into(),
        agente_reemplazo: "antigravity".into(),
    };
    let plan: NuevoObjetivo = plan_por_fases("crm para empanadas", &contexto).unwrap();
    let id = plan.solicitud_id.clone();
    let guion = Arc::new(Guion(Mutex::new(Vec::new())));
    let ejecutor: Arc<dyn EjecutorMision> = guion.clone();
    // Una tarea guardada antes de p42 conserva sus aprobaciones y alcance.
    let creado = plan.construir();
    JsonObjetivosStore::abrir(&data).unwrap().crear(&creado).unwrap();
    assert!(creado.pausado);
    comando(&data, ejecutor, "continuar", json!({"id":id})).unwrap();
    let mut db = JsonObjetivosStore::abrir(&data).unwrap();
    let misiones = MisionesActivas::nueva(1);
    for _ in 0..3 {
        paso(&mut db, guion.as_ref(), &data, &misiones).unwrap();
    }
    // La primera fase falla una vez: la segunda no arranca hasta que pase y quede integrada.
    let llamadas = guion.0.lock().unwrap().clone();
    assert!(llamadas.len() > 2, "{llamadas:?}");
    assert_eq!(llamadas[0], llamadas[1]);
    assert_ne!(llamadas[1], llamadas[2]);
    let fases = db.obtener(&id).unwrap().tareas;
    for fase in &fases[..2] {
        assert_eq!(fase.estado, EstadoTarea::Verificada, "{}", fase.motivo);
        assert!(fase.integrada_en.is_some());
    }
    assert_ne!(head_sha(&repo).unwrap(), base);
    let _ = std::fs::remove_dir_all(&dir);
}
