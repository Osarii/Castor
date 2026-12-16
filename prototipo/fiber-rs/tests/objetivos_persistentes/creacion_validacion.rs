use super::ayuda::*;
use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use serde_json::json;
use fiber_rs::evidence::EvidenciaCorrida;
use fiber_rs::planificacion_fases::FasePrevista;
use fiber_rs::autonomia::{comando, paso_objetivo};
use fiber_rs::misiones_activas::MisionesActivas;
use fiber_rs::objetivo_fases::crear_por_fases;
use fiber_rs::objetivos::*;
use fiber_rs::objetivos_store::{JsonObjetivosStore, ObjetivosStore, StorePorOperacion};
use fiber_rs::runner::EjecutorMision;
use fiber_rs::mission::ManifiestoMision;
use fiber_rs::safe_git::{git_seguro, head_sha, inicializar_repo_desechable};
use uuid::Uuid;

/// Deja un cambio real en la copia de cada fase y anota la base Git de la que partió.
struct EjecutorQueEscribe(EjecutorPrueba, std::sync::Mutex<Vec<String>>);
impl EjecutorMision for EjecutorQueEscribe {
    fn ejecutar(&self, run: &str, proyecto: &str, objetivo: &str, c: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        self.0.ejecutar(run, proyecto, objetivo, c)
    }
    fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, c: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        let copia = std::path::Path::new(&m.project.repo);
        assert_eq!(head_sha(copia)?, m.project.base_commit);
        self.1.lock().unwrap().push(m.project.base_commit.clone());
        fs::create_dir_all(copia.join("src")).unwrap();
        fs::write(copia.join("src/main.rs"), run).unwrap();
        self.ejecutar(run, &m.project.id, &m.objective, c)
    }
}

#[test]
fn fases_esperan_la_base_integrada_entre_misiones() {
    let dir = std::env::temp_dir().join(format!("quimera-fases-{}", Uuid::new_v4()));
    let fases = ["Backend", "Frontend", "Pruebas"]
        .iter()
        .enumerate()
        .map(|(i, titulo)| FasePrevista {
            id: (i + 1).to_string(),
            titulo: (*titulo).into(),
            area: "backend".into(),
            detalle: "Implementar y verificar".into(),
            archivos: vec!["src/main.rs".into()],
            depende_de: None,
            cuenta: None,
            ..FasePrevista::default()
        })
        .collect::<Vec<_>>();
    let repo = dir.join("repo");
    inicializar_repo_desechable(&repo).unwrap();
    fs::write(repo.join("LEEME.md"), "base\n").unwrap();
    git_seguro(&repo, &["add", "-A"]).unwrap();
    git_seguro(&repo, &["commit", "-m", "base"]).unwrap();
    let mut plantilla = crear_entrada_prueba(&Uuid::new_v4().to_string());
    let proyecto = &mut plantilla.tareas[0].variantes[0].manifiesto["project"];
    proyecto["repo"] = json!(repo.to_string_lossy());
    proyecto["base_commit"] = json!(head_sha(&repo).unwrap());
    let objetivo = crear_por_fases(plantilla, &fases).unwrap().construir();
    let id = objetivo.id.clone();
    let data = dir.join("data");
    let mut store = JsonObjetivosStore::abrir(&data).unwrap();
    store.crear(&objetivo).unwrap();
    let ejecutor = EjecutorQueEscribe(EjecutorPrueba::nuevo(true), Default::default());
    let misiones = MisionesActivas::nueva(1);
    assert!(!paso_objetivo(&mut store, &ejecutor, &data, &misiones, &id).unwrap());
    store
        .cambiar(&id, "continuar", &mut |o| {
            o.pausado = false;
            Ok(())
        })
        .unwrap();
    for _ in 0..10 {
        if !paso_objetivo(&mut store, &ejecutor, &data, &misiones, &id).unwrap() {
            break;
        }
    }
    for tarea in store.obtener(&id).unwrap().tareas {
        assert_eq!(tarea.estado, EstadoTarea::Verificada, "{}", tarea.motivo);
        assert!(tarea.integrada_en.is_some());
    }
    assert_eq!(ejecutor.0.llamadas.load(Ordering::SeqCst), 3);
    // Cada misión partió de una base distinta, con el trabajo anterior ya integrado.
    let bases = ejecutor.1.lock().unwrap();
    assert_eq!(bases.iter().collect::<std::collections::BTreeSet<_>>().len(), 3, "{bases:?}");
    drop(store);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn idempotencia_solicitud_id_y_rechazo_con_cambio_de_parametros() {
    let dir = std::env::temp_dir().join(format!("quimera-test-idem-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();

    let mut entrada = crear_entrada_prueba(&sid);
    let o1 = entrada.clone().construir();
    store.crear(&o1).unwrap();

    // Reintento idéntico: debe tener éxito
    assert!(store.crear(&o1).is_ok());

    // Mismo solicitud_id con título distinto: debe ser rechazado
    entrada.titulo = "Título modificado que debe fallar".into();
    let o2 = entrada.construir();
    let err = store.crear(&o2).unwrap_err();
    assert!(err.contains("solicitud_id ya utilizado"));

    let _ = fs::remove_dir_all(&dir);
}

struct EjecutorEnEspera {
    inicio: std::sync::mpsc::Sender<()>,
    liberar: std::sync::Mutex<std::sync::mpsc::Receiver<()>>,
    vio_cancelacion: Arc<AtomicBool>,
}

impl EjecutorMision for EjecutorEnEspera {
    fn ejecutar(
        &self,
        run_id: &str,
        project_id: &str,
        objetivo: &str,
        cancelar: &Arc<AtomicBool>,
    ) -> Result<EvidenciaCorrida, String> {
        self.inicio.send(()).unwrap();
        self.liberar
            .lock()
            .unwrap()
            .recv_timeout(std::time::Duration::from_secs(3))
            .unwrap();
        self.vio_cancelacion
            .store(cancelar.load(Ordering::SeqCst), Ordering::SeqCst);
        Ok(EvidenciaCorrida {
            file_diffs: vec![],
            before_capture_id: None,
            after_capture_id: None,
            run_id: run_id.into(),
            project_id: project_id.into(),
            mode: "mission".into(),
            status: "FAILED".into(),
            objective: objetivo.into(),
            changed_files: vec![],
            provider_invocations: 0,
            receipts: vec![],
            audit_verdict: None,
            error: Some("Cancelada por operador".into()),
            extra: json!({}),
            reason: None,
        })
    }
}

fn control_durante_mision(accion: &str) {
    let dir = std::env::temp_dir().join(format!("quimera-test-control-{}", Uuid::new_v4()));
    let id = Uuid::new_v4().to_string();
    let mut objetivo = crear_entrada_prueba(&id).construir();
    objetivo.pausado = false;
    StorePorOperacion::nuevo(dir.clone())
        .crear(&objetivo)
        .unwrap();
    let (inicio_tx, inicio_rx) = std::sync::mpsc::channel();
    let (liberar_tx, liberar_rx) = std::sync::mpsc::channel();
    let vio_cancelacion = Arc::new(AtomicBool::new(false));
    let ejecutor = Arc::new(EjecutorEnEspera {
        inicio: inicio_tx,
        liberar: std::sync::Mutex::new(liberar_rx),
        vio_cancelacion: vio_cancelacion.clone(),
    });
    let misiones = Arc::new(MisionesActivas::nueva(1));
    let dir_hilo = dir.clone();
    let id_hilo = id.clone();
    let misiones_hilo = misiones.clone();
    let ejecutor_hilo = ejecutor.clone();
    let hilo = std::thread::spawn(move || {
        let mut store = StorePorOperacion::nuevo(dir_hilo.clone());
        paso_objetivo(
            &mut store,
            ejecutor_hilo.as_ref(),
            &dir_hilo,
            &misiones_hilo,
            &id_hilo,
        )
    });
    inicio_rx
        .recv_timeout(std::time::Duration::from_secs(3))
        .unwrap();
    let inicio = std::time::Instant::now();
    let modificado = comando(&dir, ejecutor, accion, json!({"id":id})).unwrap();
    assert!(
        inicio.elapsed() < std::time::Duration::from_secs(1),
        "el store quedó bloqueado durante la misión"
    );
    let run_id = modificado["tareas"][0]["mision"].as_str().unwrap();
    assert!(misiones.cancelar(run_id));
    liberar_tx.send(()).unwrap();
    assert!(hilo.join().unwrap().unwrap());
    assert!(vio_cancelacion.load(Ordering::SeqCst));
    let final_obj = StorePorOperacion::nuevo(dir.clone()).obtener(&id).unwrap();
    assert!(final_obj.pausado);
    assert_eq!(final_obj.cancelado, accion == "cancelar");
    let tarea = &final_obj.tareas[0];
    assert_eq!(tarea.estado, if accion == "cancelar" { EstadoTarea::Descartada } else { EstadoTarea::EsperandoAprobacion });
    assert_eq!(tarea.repetidos, objetivo.tareas[0].repetidos);
    assert_eq!(tarea.firma_error, objetivo.tareas[0].firma_error);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pausa_libera_store_y_cancela_mision_activa() {
    control_durante_mision("pausar");
}

#[test]
fn cancelar_libera_store_y_cancela_mision_activa() {
    control_durante_mision("cancelar");
}

#[test]
fn validaciones_contrato_ciclos_archivos_aceptacion_y_manifiesto() {
    let sid = Uuid::new_v4().to_string();

    // 1. Archivo de aceptación dentro del alcance de escritura
    let mut entrada_invalida = crear_entrada_prueba(&sid);
    entrada_invalida.tareas[0].archivos_aceptacion = vec!["src/main.rs".into()];
    assert!(entrada_invalida
        .validar()
        .unwrap_err()
        .contains("alcance de escritura"));

    // 2. Dependencia con ciclo (A depende de B, B depende de A)
    let m = crear_manifiesto_prueba("p1", "src/main.rs");
    let mut entrada_ciclo = crear_entrada_prueba(&sid);
    entrada_ciclo.tareas = vec![
        TareaInput {
            id: "tarea-a".into(),
            criterio: "A".into(),
            depende_de: vec!["tarea-b".into()],
            variantes: vec![Variante {
                agente: "codex".into(),
                manifiesto: serde_json::to_value(&m).unwrap(),
            }],
            revision_manual: false,
            archivos_aceptacion: vec![],
            prueba_aceptacion: None, cuenta: None,
        },
        TareaInput {
            id: "tarea-b".into(),
            criterio: "B".into(),
            depende_de: vec!["tarea-a".into()],
            variantes: vec![Variante {
                agente: "codex".into(),
                manifiesto: serde_json::to_value(&m).unwrap(),
            }],
            revision_manual: false,
            archivos_aceptacion: vec![],
            prueba_aceptacion: None, cuenta: None,
        },
    ];
    assert!(
        entrada_ciclo.validar().unwrap_err().contains("ciclo")
            || entrada_ciclo.validar().unwrap_err().contains("después")
    );

    // 3. Manifiesto inválido (objetivo vacío)
    let mut m_invalido = m.clone();
    m_invalido.objective = "".into();
    let mut entrada_manif_invalido = crear_entrada_prueba(&sid);
    entrada_manif_invalido.tareas[0].variantes[0].manifiesto =
        serde_json::to_value(&m_invalido).unwrap();
    assert!(entrada_manif_invalido.validar().is_err());
}

#[test]
fn store_atomico_no_sobrescribe_archivo_corrupto() {
    let dir = std::env::temp_dir().join(format!("quimera-test-corrup-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let ruta_obj = dir.join("objetivos.json");
    fs::write(&ruta_obj, b"{ este no es un json valido ").unwrap();

    let res = JsonObjetivosStore::abrir(&dir);
    assert!(res.is_err());
    let err = res.err().unwrap();
    assert!(err.contains("STORE_CORRUPTED"));

    // El archivo corrupto no fue sobreescrito ni eliminado
    let contenido = fs::read_to_string(&ruta_obj).unwrap();
    assert_eq!(contenido, "{ este no es un json valido ");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bloqueo_exclusivo_de_store_impide_segundo_proceso() {
    let dir = std::env::temp_dir().join(format!("quimera-test-lock-{}", Uuid::new_v4()));
    let _store1 = JsonObjetivosStore::abrir(&dir).unwrap();

    let res2 = JsonObjetivosStore::abrir(&dir);
    assert!(res2.is_err());
    let err = res2.err().unwrap();
    assert!(err.contains("STORE_LOCKED"));

    let _ = fs::remove_dir_all(&dir);
}

