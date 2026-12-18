use super::ayuda::*;
use std::fs;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use serde_json::json;
use fiber_rs::evidence::{EvidenciaCorrida, ReciboInvocacion};
use fiber_rs::mission::{AsignacionMision, ManifiestoMision, PresupuestoManifiesto, ProyectoManifiesto};
use fiber_rs::autonomia::{comando, paso};
use fiber_rs::misiones_activas::MisionesActivas;
use fiber_rs::objetivo_reinicio::{recuperar, recuperar_objetivo};
use fiber_rs::objetivo_resultado::guardar_resultado;
use fiber_rs::objetivos::*;
use fiber_rs::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
use uuid::Uuid;

#[test]
fn recuperacion_reinicio_con_evidencia_valida_aplica_una_vez() {
    let dir = std::env::temp_dir().join(format!("quimera-test-recup-ok-{}", Uuid::new_v4()));
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let sid = Uuid::new_v4().to_string();
    let run_id = Uuid::new_v4().to_string();

    let mut obj = crear_entrada_prueba(&sid).construir();
    obj.tareas[0].estado = EstadoTarea::EnCurso;
    obj.tareas[0].mision = Some(run_id.clone());
    store.crear(&obj).unwrap();
    let otro_id = Uuid::new_v4().to_string();
    let mut otro = crear_entrada_prueba(&otro_id).construir();
    otro.tareas[0].estado = EstadoTarea::EnCurso;
    otro.tareas[0].mision = Some(Uuid::new_v4().to_string());
    store.crear(&otro).unwrap();

    // Guardar evidencia válida en objetivos-resultados/
    let m = crear_manifiesto_prueba("proyecto-1", "src/main.rs");
    let ev = EvidenciaCorrida {
        file_diffs: vec![],
        before_capture_id: None,
        after_capture_id: None,
        run_id: run_id.clone(),
        project_id: m.project.id.clone(),
        mode: "mission".into(),
        status: "VERIFIED".into(),
        objective: m.objective.clone(),
        changed_files: vec!["src/main.rs".into()],
        provider_invocations: 3,
        receipts: vec![ReciboInvocacion {
            rtk_tokens_ahorrados: None,
            contexto_codex: None,
            agent: "codex".into(),
            role: "implementer".into(),
            executable: "codex".into(),
            exit_code: 0,
            termination: "CONFIRMED".into(),
            start_ms: Some(0),
            end_ms: Some(10),
            uso: None, modelo: None, costo_api: None, fecha_ms: None,
        }],
        audit_verdict: Some("PASS".into()),
        error: None,
        reason: None,
        extra: json!({}),
    };
    guardar_resultado(&dir, &ev).unwrap();

    // Ejecutar recuperación
    recuperar_objetivo(&mut store, &dir, &sid).unwrap();
    assert_eq!(
        store.obtener(&otro_id).unwrap().tareas[0].estado,
        EstadoTarea::EnCurso
    );

    let o = store.obtener(&sid).unwrap();
    assert_eq!(o.tareas[0].estado, EstadoTarea::Verificada);
    assert!(o.tareas[0].motivo.contains("recuperación de reinicio"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn recuperacion_reinicio_cierre_forzado_espera_aprobacion_sin_repetir() {
    let dir = std::env::temp_dir().join(format!("quimera-test-recup-crash-{}", Uuid::new_v4()));
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let sid = Uuid::new_v4().to_string();
    let run_id = Uuid::new_v4().to_string();

    // La tarea quedó en EnCurso por corte eléctrico / cierre forzado sin escribir resultado
    let mut obj = crear_entrada_prueba(&sid).construir();
    obj.tareas[0].estado = EstadoTarea::EnCurso;
    obj.tareas[0].mision = Some(run_id);
    store.crear(&obj).unwrap();

    // Al arrancar, ejecutar recuperación
    recuperar(&mut store, &dir).unwrap();

    let o = store.obtener(&sid).unwrap();
    // No se crea otro intento ni se reanuda sin autorización humana.
    assert_eq!(o.tareas[0].estado, EstadoTarea::EsperandoAprobacion);
    assert_eq!(o.tareas[0].intentos, 0);
    assert_eq!(
        o.tareas[0].motivo,
        "Corrida interrumpida por reinicio de la app"
    );

    // El trabajador no debe despacharla de nuevo
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));
    let misiones = MisionesActivas::nueva(1);
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    assert_eq!(ejecutor.llamadas.load(Ordering::SeqCst), 0);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn eliminar_objetivo_cancelado_con_tarea_en_curso_conserva_resultado() {
    let dir =
        std::env::temp_dir().join(format!("quimera-test-eliminar-cancelado-{}", Uuid::new_v4()));
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let mut objetivo = crear_entrada_prueba(&Uuid::new_v4().to_string()).construir();
    objetivo.tareas[0].estado = EstadoTarea::EnCurso;
    objetivo.cancelado = true;
    store.crear(&objetivo).unwrap();
    assert!(store.eliminar(&objetivo.id).is_err());
    assert_eq!(store.listar().unwrap().len(), 1);
    drop(store);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn historial_corrupto_no_se_sobrescribe() {
    let dir = std::env::temp_dir().join(format!("quimera-test-eventos-{}", Uuid::new_v4()));
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let objetivo = crear_entrada_prueba(&Uuid::new_v4().to_string()).construir();
    store.crear(&objetivo).unwrap();
    let ruta = dir.join("objetivos_eventos.json");
    fs::write(&ruta, "{corrupto").unwrap();
    assert!(store
        .cambiar(&objetivo.id, "continuar", &mut |o| {
            o.pausado = false;
            Ok(())
        })
        .is_err());
    assert!(store.obtener(&objetivo.id).unwrap().pausado);
    assert_eq!(fs::read_to_string(&ruta).unwrap(), "{corrupto");
    drop(store);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn concurrencia_por_proyecto_distintos_avanzan_mismo_espera() {
    let misiones = MisionesActivas::nueva(2);
    let tmp = std::env::temp_dir().join(format!("quimera-test-conc-{}", Uuid::new_v4()));
    let repo_a = tmp.join("repo-a");
    let repo_b = tmp.join("repo-b");
    fs::create_dir_all(&repo_a).unwrap();
    fs::create_dir_all(&repo_b).unwrap();

    assert!(misiones.disponible("proyecto-A"));
    assert!(misiones.disponible("proyecto-B"));

    let res_a = misiones
        .reservar("proyecto-A", &repo_a, "mision-1")
        .unwrap();
    // proyecto-A ya no está disponible; segundo intento para el mismo proyecto falla
    assert!(!misiones.disponible("proyecto-A"));
    assert!(misiones
        .reservar("proyecto-A", &repo_a, "mision-1b")
        .is_err());

    // proyecto-B sigue disponible (concurrencia 2)
    assert!(misiones.disponible("proyecto-B"));
    let res_b = misiones
        .reservar("proyecto-B", &repo_b, "mision-2")
        .unwrap();
    // Capacidad agotada (2/2)
    assert!(!misiones.disponible("proyecto-C"));

    drop(res_a);
    // Al liberar A, hay capacidad nuevamente
    assert!(misiones.disponible("proyecto-C"));
    assert!(misiones.disponible("proyecto-A"));

    drop(res_b);
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn flujo_pausar_continuar_cancelar_y_descartar_tarea() {
    let dir = std::env::temp_dir().join(format!("quimera-test-ciclo-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));

    let obj = crear_entrada_prueba(&sid);
    let res = guardar_heredado(&dir, obj);
    assert_eq!(res["pausado"], true);

    // Continuar
    let res = comando(&dir, ejecutor.clone(), "continuar", json!({ "id": sid })).unwrap();
    assert_eq!(res["pausado"], false);

    // Pausar
    let res = comando(&dir, ejecutor.clone(), "pausar", json!({ "id": sid })).unwrap();
    assert_eq!(res["pausado"], true);

    // Descartar tarea
    let res = comando(
        &dir,
        ejecutor.clone(),
        "descartar_tarea",
        json!({ "id": sid, "tarea": "tarea-1" }),
    )
    .unwrap();
    assert_eq!(res["tareas"][0]["estado"], "descartada");

    // Cancelar objetivo
    let res = comando(&dir, ejecutor.clone(), "cancelar", json!({ "id": sid })).unwrap();
    assert_eq!(res["cancelado"], true);

    let _ = fs::remove_dir_all(&dir);
}

pub(crate) fn crear_manifiesto_multi_archivos(project_id: &str, archivos: Vec<&str>) -> ManifiestoMision {
    let arch_strings: Vec<String> = archivos.into_iter().map(String::from).collect();
    ManifiestoMision { turno: Default::default(),
        schema: "orchestor.mission/v1".into(),
        name: Some("Misión Multi".into()),
        project: ProyectoManifiesto {
            id: project_id.to_string(),
            repo: "/tmp/repo".into(),
            base_commit: "0123456789abcdef0123456789abcdef01234567".into(),
            test_command: Some("cargo test".into()),
        },
        objective: "Objetivo amplio con múltiples archivos a dividir".into(),
        plantilla: None,
        datos_proyecto: None,
        supervisor: None,
        auditor: None,
        supervisor_config: None,
        auditor_config: None,
        assignments: vec![AsignacionMision {
            id: "asig-1".into(),
            agent: "codex".into(),
            write_scope: arch_strings.clone(),
            config: None,
        }],
        authorized_files: arch_strings,
        budget: Some(PresupuestoManifiesto {
            max_provider_invocations: 3,
            max_repairs: Some(0),
            timeout_per_invocation_ms: Some(60000), silence_timeout_ms: None,
        }),
    }
}


#[test]
fn silencio_deja_checkpoint_sin_reintento_y_reanuda_solo_al_aprobar() {
    let dir = std::env::temp_dir().join(format!("quimera-silencio-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(false));
    *ejecutor.error_personalizado.lock().unwrap() = Some("SILENCIO: El agente dejó de responder hace 20 min [desde_ms=1234]".into());
    let mut entrada = crear_entrada_prueba(&sid);
    entrada.politica.modo = Modo::AutonomoControlado;
    guardar_heredado(&dir, entrada);
    comando(&dir, ejecutor.clone(), "continuar", json!({"id":sid})).unwrap();
    let misiones = MisionesActivas::nueva(1);
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    let detenido = store.obtener(&sid).unwrap();
    assert_eq!(detenido.tareas[0].estado, EstadoTarea::Parcial);
    assert!(detenido.pausado);
    assert!(!detenido.tareas[0].intento_aprobado);
    assert!(detenido.tareas[0].checkpoint.is_some());
    assert!(detenido.tareas[0].motivo.starts_with("SILENCIO:"));
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    assert_eq!(ejecutor.llamadas.load(Ordering::SeqCst), 1);
    drop(store);
    comando(&dir, ejecutor.clone(), "aprobar_tarea", json!({"id":sid,"tarea":"tarea-1","confirmado":true})).unwrap();
    ejecutor.debe_pasar.store(true, Ordering::SeqCst);
    *ejecutor.veredicto_auditoria.lock().unwrap() = Some("PASS".into());
    *ejecutor.error_personalizado.lock().unwrap() = None;
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    assert_eq!(ejecutor.llamadas.load(Ordering::SeqCst), 2);
    assert_eq!(store.obtener(&sid).unwrap().tareas[0].estado, EstadoTarea::Verificada);
    drop(store);
    fs::remove_dir_all(dir).unwrap();
}
