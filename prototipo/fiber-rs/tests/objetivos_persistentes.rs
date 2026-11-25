//! Pruebas de integración del núcleo de trabajo persistente en Castor Fiber.

use std::fs;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

use fiber_rs::autonomia::{comando, paso, paso_objetivo};
use fiber_rs::evidence::{EvidenciaCorrida, ReciboInvocacion};
use fiber_rs::misiones_activas::MisionesActivas;
use fiber_rs::mission::{
    AsignacionMision, ManifiestoMision, PresupuestoManifiesto, ProyectoManifiesto,
};
use fiber_rs::objetivo_fases::crear_por_fases;
use fiber_rs::objetivo_reinicio::{recuperar, recuperar_objetivo};
use fiber_rs::objetivo_resultado::guardar_resultado;
use fiber_rs::objetivos::*;
use fiber_rs::objetivos_store::{JsonObjetivosStore, ObjetivosStore, StorePorOperacion};
use fiber_rs::planificacion_fases::FasePrevista;
use fiber_rs::runner::EjecutorMision;
use serde_json::json;
use uuid::Uuid;

/// Ejecutor de prueba configurable.
struct EjecutorPrueba {
    llamadas: AtomicU32,
    debe_pasar: AtomicBool,
    veredicto_auditoria: Arc<std::sync::Mutex<Option<String>>>,
    archivo_modificado: Arc<std::sync::Mutex<String>>,
    error_personalizado: Arc<std::sync::Mutex<Option<String>>>,
    salida_pruebas: Arc<std::sync::Mutex<Option<String>>>,
}

impl EjecutorPrueba {
    fn nuevo(pasa: bool) -> Self {
        Self {
            llamadas: AtomicU32::new(0),
            debe_pasar: AtomicBool::new(pasa),
            veredicto_auditoria: Arc::new(std::sync::Mutex::new(if pasa {
                Some("PASS".into())
            } else {
                Some("REPAIR".into())
            })),
            archivo_modificado: Arc::new(std::sync::Mutex::new("src/main.rs".into())),
            error_personalizado: Arc::new(std::sync::Mutex::new(None)),
            salida_pruebas: Arc::new(std::sync::Mutex::new(None)),
        }
    }
}

impl EjecutorMision for EjecutorPrueba {
    fn ejecutar(
        &self,
        run_id: &str,
        project_id: &str,
        objetivo: &str,
        _cancelado: &Arc<AtomicBool>,
    ) -> Result<EvidenciaCorrida, String> {
        self.llamadas.fetch_add(1, Ordering::SeqCst);
        let pasa = self.debe_pasar.load(Ordering::SeqCst);
        let audit = self.veredicto_auditoria.lock().unwrap().clone();
        let arch = self.archivo_modificado.lock().unwrap().clone();
        let err = self.error_personalizado.lock().unwrap().clone();
        let salida_pruebas = self.salida_pruebas.lock().unwrap().clone();

        Ok(EvidenciaCorrida {
            file_diffs: vec![],
            before_capture_id: None,
            after_capture_id: None,
            run_id: run_id.to_string(),
            project_id: project_id.to_string(),
            mode: "mission".into(),
            status: if pasa {
                "VERIFIED".into()
            } else {
                "FAILED".into()
            },
            objective: objetivo.to_string(),
            changed_files: vec![arch],
            provider_invocations: 3,
            receipts: vec![
                ReciboInvocacion {
                    agent: "claude".into(),
                    role: "supervisor".into(),
                    executable: "claude".into(),
                    exit_code: 0,
                    termination: "CONFIRMED".into(),
                    start_ms: Some(0),
                    end_ms: Some(10),
                },
                ReciboInvocacion {
                    agent: "codex".into(),
                    role: "implementer".into(),
                    executable: "codex".into(),
                    exit_code: 0,
                    termination: "CONFIRMED".into(),
                    start_ms: Some(10),
                    end_ms: Some(20),
                },
                ReciboInvocacion {
                    agent: "claude".into(),
                    role: "auditor".into(),
                    executable: "claude".into(),
                    exit_code: 0,
                    termination: "CONFIRMED".into(),
                    start_ms: Some(20),
                    end_ms: Some(30),
                },
            ],
            audit_verdict: audit,
            error: err,
            reason: Some("Fallo de prueba repetido".into()),
            extra: json!({ "test_output": salida_pruebas }),
        })
    }
}

fn crear_manifiesto_prueba(project_id: &str, archivo_escritura: &str) -> ManifiestoMision {
    ManifiestoMision {
        schema: "orchestor.mission/v1".into(),
        name: Some("Misión Test".into()),
        project: ProyectoManifiesto {
            id: project_id.to_string(),
            repo: "/tmp/repo".into(),
            base_commit: "0123456789abcdef0123456789abcdef01234567".into(),
            test_command: Some("cargo test".into()),
        },
        objective: "Construir persistencia limpia".into(),
        plantilla: None,
        datos_proyecto: None,
        supervisor: None,
        auditor: None,
        supervisor_config: None,
        auditor_config: None,
        assignments: vec![AsignacionMision {
            id: "asig-1".into(),
            agent: "codex".into(),
            write_scope: vec![archivo_escritura.to_string()],
            config: None,
        }],
        authorized_files: vec![archivo_escritura.to_string()],
        budget: Some(PresupuestoManifiesto {
            max_provider_invocations: 3,
            max_repairs: Some(0),
            timeout_per_invocation_ms: Some(60000),
        }),
    }
}

fn crear_entrada_prueba(solicitud_id: &str) -> NuevoObjetivo {
    let m = crear_manifiesto_prueba("proyecto-1", "src/main.rs");
    NuevoObjetivo {
        cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
        solicitud_id: solicitud_id.to_string(),
        titulo: "Objetivo Principal Persistente".into(),
        politica: Politica {
            modo: Modo::Supervisado,
            intentos_por_agente: 3,
            intentos_totales: 6,
            sustituciones: 1,
            estancamiento: 2,
            ventanas_utc: Vec::new(),
            vence_en: None,
            max_invocaciones: Some(18),
            max_fases_por_corrida: None, concurrencia_maxima_fases: 1, repartir_cuentas: false,
        },
        tareas: vec![TareaInput {
            id: "tarea-1".into(),
            criterio: "Implementar y verificar".into(),
            depende_de: Vec::new(),
            variantes: vec![Variante {
                agente: "codex".into(),
                manifiesto: serde_json::to_value(m).unwrap(),
            }],
            revision_manual: false,
            archivos_aceptacion: vec!["tests/aceptacion.test.js".into()],
            prueba_aceptacion: None, cuenta: None,
        }],
    }
}

#[test]
fn fases_exigen_aprobacion_y_base_entre_misiones() {
    let dir = std::env::temp_dir().join(format!("castor-fases-{}", Uuid::new_v4()));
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
        })
        .collect::<Vec<_>>();
    let entrada =
        crear_por_fases(crear_entrada_prueba(&Uuid::new_v4().to_string()), &fases).unwrap();
    let objetivo = entrada.construir();
    let id = objetivo.id.clone();
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    store.crear(&objetivo).unwrap();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));
    let misiones = MisionesActivas::nueva(1);
    store
        .cambiar(&id, "continuar", &mut |o| {
            o.pausado = false;
            Ok(())
        })
        .unwrap();
    assert!(!paso_objetivo(&mut store, ejecutor.as_ref(), &dir, &misiones, &id).unwrap());
    for i in 1..=3 {
        store
            .cambiar(&id, "aprobar_tarea", &mut |o| {
                o.tareas[i - 1].intento_aprobado = true;
                o.pausado = false;
                Ok(())
            })
            .unwrap();
        if i > 1 {
            assert!(!paso_objetivo(&mut store, ejecutor.as_ref(), &dir, &misiones, &id).unwrap());
            store
                .cambiar(&id, "confirmar_integracion", &mut |o| {
                    o.tareas[i - 1].base_integrada =
                        Some("0123456789abcdef0123456789abcdef01234567".into());
                    o.tareas[i - 1].estado = EstadoTarea::Pendiente;
                    Ok(())
                })
                .unwrap();
        }
        assert!(paso_objetivo(&mut store, ejecutor.as_ref(), &dir, &misiones, &id).unwrap());
        assert_eq!(
            store.obtener(&id).unwrap().tareas[i - 1].estado,
            EstadoTarea::Verificada
        );
    }
    assert_eq!(ejecutor.llamadas.load(Ordering::SeqCst), 3);
    drop(store);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn idempotencia_solicitud_id_y_rechazo_con_cambio_de_parametros() {
    let dir = std::env::temp_dir().join(format!("castor-test-idem-{}", Uuid::new_v4()));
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
    let dir = std::env::temp_dir().join(format!("castor-test-control-{}", Uuid::new_v4()));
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
    let dir = std::env::temp_dir().join(format!("castor-test-corrup-{}", Uuid::new_v4()));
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
    let dir = std::env::temp_dir().join(format!("castor-test-lock-{}", Uuid::new_v4()));
    let _store1 = JsonObjetivosStore::abrir(&dir).unwrap();

    let res2 = JsonObjetivosStore::abrir(&dir);
    assert!(res2.is_err());
    let err = res2.err().unwrap();
    assert!(err.contains("STORE_LOCKED"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn registro_de_intento_antes_de_despachar_y_politica_de_reintentos() {
    let dir = std::env::temp_dir().join(format!("castor-test-intento-{}", Uuid::new_v4()));
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let sid = Uuid::new_v4().to_string();

    let m1 = crear_manifiesto_prueba("p1", "src/main.rs");
    let mut m2 = m1.clone();
    m2.assignments[0].agent = "antigravity".into();

    let mut entrada = crear_entrada_prueba(&sid);
    entrada.politica.modo = Modo::AutonomoControlado;
    entrada.politica.intentos_por_agente = 3;
    entrada.politica.intentos_totales = 6;
    entrada.politica.estancamiento = 2;
    entrada.tareas[0].variantes = vec![
        Variante {
            agente: "codex".into(),
            manifiesto: serde_json::to_value(m1).unwrap(),
        },
        Variante {
            agente: "antigravity".into(),
            manifiesto: serde_json::to_value(m2).unwrap(),
        },
    ];

    let mut obj = entrada.construir();
    obj.pausado = false;
    store.crear(&obj).unwrap();

    let ejecutor = Arc::new(EjecutorPrueba::nuevo(false));
    let misiones = MisionesActivas::nueva(1);

    // Intento 1: falla
    *ejecutor.error_personalizado.lock().unwrap() = Some("Error 1".into());
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    let o = store.obtener(&sid).unwrap();
    assert_eq!(o.tareas[0].intentos, 1);
    assert_eq!(o.tareas[0].intentos_agente, 1);
    assert_eq!(o.tareas[0].variante, 0);

    // Intento 2: falla con la MISMA firma -> Debe pausar por estancamiento (2 firmas consecutivas iguales)
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    let o = store.obtener(&sid).unwrap();
    assert_eq!(o.tareas[0].intentos, 2);
    assert_eq!(o.tareas[0].repetidos, 2);
    assert_eq!(o.tareas[0].estado, EstadoTarea::EsperandoAprobacion);
    assert!(o.tareas[0].motivo.contains("estancamiento"));

    // Operador aprueba nuevo intento con error distinto
    drop(store);
    comando(
        &dir,
        ejecutor.clone(),
        "aprobar_tarea",
        json!({ "id": sid, "tarea": "tarea-1", "confirmado": true, "origen": "prueba" }),
    )
    .unwrap();
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    *ejecutor.error_personalizado.lock().unwrap() = Some("Error 2 diferente".into());

    // Intento 3: tercer intento del primer agente
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    let o = store.obtener(&sid).unwrap();
    assert_eq!(o.tareas[0].intentos, 3);
    // Como el modo es autónomo controlado y se agotaron los 3 intentos de codex,
    // sustituye a antigravity (variante 1) y reinicia intentos_agente a 0,
    // pero NUNCA reinicia intentos totales (sigue en 3)
    assert_eq!(o.tareas[0].variante, 1);
    assert_eq!(o.tareas[0].intentos_agente, 0);
    assert_eq!(o.tareas[0].intentos, 3);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn verificacion_estricta_solo_con_pass_pruebas_y_alcance_limpio() {
    let dir = std::env::temp_dir().join(format!("castor-test-verif-{}", Uuid::new_v4()));
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let sid = Uuid::new_v4().to_string();

    let mut obj = crear_entrada_prueba(&sid).construir();
    obj.pausado = false;
    store.crear(&obj).unwrap();

    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));
    let misiones = MisionesActivas::nueva(1);

    // 1. Si el auditor no emite PASS (ej. REPAIR) -> no se verifica
    *ejecutor.veredicto_auditoria.lock().unwrap() = Some("REPAIR".into());
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    assert_ne!(
        store.obtener(&sid).unwrap().tareas[0].estado,
        EstadoTarea::Verificada
    );

    // Reautorizar tarea y continuar objetivo en modo supervisado
    drop(store);
    comando(
        &dir,
        ejecutor.clone(),
        "aprobar_tarea",
        json!({ "id": sid, "tarea": "tarea-1", "confirmado": true, "origen": "prueba" }),
    )
    .unwrap();
    comando(&dir, ejecutor.clone(), "continuar", json!({ "id": sid })).unwrap();
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();

    // 2. Si se modificó un archivo fuera del alcance autorizado -> no se verifica
    *ejecutor.veredicto_auditoria.lock().unwrap() = Some("PASS".into());
    *ejecutor.archivo_modificado.lock().unwrap() = "src/fuera_de_alcance.rs".into();
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    assert_ne!(
        store.obtener(&sid).unwrap().tareas[0].estado,
        EstadoTarea::Verificada
    );

    // Reautorizar tarea y continuar objetivo
    drop(store);
    comando(
        &dir,
        ejecutor.clone(),
        "aprobar_tarea",
        json!({ "id": sid, "tarea": "tarea-1", "confirmado": true, "origen": "prueba" }),
    )
    .unwrap();
    comando(&dir, ejecutor.clone(), "continuar", json!({ "id": sid })).unwrap();
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();

    // 3. Con PASS, pruebas y alcance limpio -> VERIFICADA
    *ejecutor.archivo_modificado.lock().unwrap() = "src/main.rs".into();
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    let o = store.obtener(&sid).unwrap();
    assert_eq!(o.tareas[0].estado, EstadoTarea::Verificada);
    // En modo supervisado, pausa el objetivo tras verificar una tarea
    assert!(o.pausado);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn recuperacion_reinicio_con_evidencia_valida_aplica_una_vez() {
    let dir = std::env::temp_dir().join(format!("castor-test-recup-ok-{}", Uuid::new_v4()));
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
            agent: "codex".into(),
            role: "implementer".into(),
            executable: "codex".into(),
            exit_code: 0,
            termination: "CONFIRMED".into(),
            start_ms: Some(0),
            end_ms: Some(10),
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
    let dir = std::env::temp_dir().join(format!("castor-test-recup-crash-{}", Uuid::new_v4()));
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
        std::env::temp_dir().join(format!("castor-test-eliminar-cancelado-{}", Uuid::new_v4()));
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
    let dir = std::env::temp_dir().join(format!("castor-test-eventos-{}", Uuid::new_v4()));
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
    let tmp = std::env::temp_dir().join(format!("castor-test-conc-{}", Uuid::new_v4()));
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
    let dir = std::env::temp_dir().join(format!("castor-test-ciclo-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));

    let obj = crear_entrada_prueba(&sid);
    let res = comando(&dir, ejecutor.clone(), "crear", json!(obj)).unwrap();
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

fn crear_manifiesto_multi_archivos(project_id: &str, archivos: Vec<&str>) -> ManifiestoMision {
    let arch_strings: Vec<String> = archivos.into_iter().map(String::from).collect();
    ManifiestoMision {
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
            timeout_per_invocation_ms: Some(60000),
        }),
    }
}

#[test]
fn empalme_proponer_y_aplicar_division_real() {
    let dir = std::env::temp_dir().join(format!("castor-test-div-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));

    let m = crear_manifiesto_multi_archivos(
        "p-div",
        vec!["src/a.rs", "src/b.rs", "src/c.rs", "src/d.rs"],
    );
    let obj = NuevoObjetivo {
        cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
        solicitud_id: sid.clone(),
        titulo: "Objetivo Divisible".into(),
        politica: Politica::default(),
        tareas: vec![TareaInput {
            id: "principal".into(),
            criterio: "Implementar modularmente".into(),
            depende_de: Vec::new(),
            variantes: vec![Variante {
                agente: "codex".into(),
                manifiesto: serde_json::to_value(m).unwrap(),
            }],
            revision_manual: false,
            archivos_aceptacion: vec!["tests/aceptacion.test.js".into()],
            prueba_aceptacion: None, cuenta: None,
        }],
    };

    comando(&dir, ejecutor.clone(), "crear", json!(obj)).unwrap();

    // Proponer división en 2 grupos
    let prop = comando(
        &dir,
        ejecutor.clone(),
        "proponer_division",
        json!({
        "id": sid,
        "tarea": "principal",
        "revision": 0,
        "grupos": 2
        }),
    )
    .unwrap();

    let huella = prop["huella"].as_str().unwrap().to_string();
    assert_ne!(huella, fiber_rs::contracts::sha256_hex("division-vacia"));
    assert_eq!(prop["subtareas"].as_array().unwrap().len(), 1);
    assert_eq!(prop["subtareas"][0]["id"], "principal-r0-p1");
    assert!(!prop["archivos_para_el_cierre"]
        .as_array()
        .unwrap()
        .is_empty());

    // Intentar aplicar con huella incorrecta debe fallar
    let err_huella = comando(
        &dir,
        ejecutor.clone(),
        "aplicar_division",
        json!({
        "id": sid,
        "tarea": "principal",
        "revision": 0,
        "huella": "huella_falsa_12345",
        "subtareas": prop["subtareas"],
        }),
    );
    assert!(err_huella.is_err());

    // Aplicar con huella legítima
    let aplicado = comando(
        &dir,
        ejecutor.clone(),
        "aplicar_division",
        json!({
        "id": sid,
        "tarea": "principal",
        "revision": 0,
        "huella": huella,
        "subtareas": prop["subtareas"],
        }),
    )
    .unwrap();

    assert_eq!(aplicado["revision_plan"], 1);
    assert_eq!(aplicado["tareas"].as_array().unwrap().len(), 2);
    assert_eq!(aplicado["tareas"][0]["entrada"]["id"], "principal-r0-p1");
    assert_eq!(aplicado["tareas"][1]["entrada"]["id"], "principal");
    assert_eq!(
        aplicado["tareas"][1]["entrada"]["depende_de"][0],
        "principal-r0-p1"
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn empalme_comprobar_proveedores_y_plan_host() {
    let dir = std::env::temp_dir().join(format!("castor-test-diag-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));

    let obj = crear_entrada_prueba(&sid);
    comando(&dir, ejecutor.clone(), "crear", json!(obj)).unwrap();

    // Comprobar proveedores
    let diag_prov = comando(&dir, ejecutor.clone(), "comprobar_proveedores", json!({})).unwrap();
    assert!(diag_prov.get("codex").is_some());
    assert!(diag_prov.get("claude").is_some());
    assert!(diag_prov.get("antigravity").is_some());
    assert!(diag_prov.get("git_confiable").is_some());
    assert!(diag_prov.get("detalles").is_some());

    // Comprobar plan host con id
    let plan_host = comando(
        &dir,
        ejecutor.clone(),
        "comprobar_plan_host",
        json!({ "id": sid }),
    )
    .unwrap();
    assert!(plan_host.get("host_ok").is_some());
    assert!(plan_host.get("proveedores").is_some());
    assert!(plan_host.get("observaciones_host").is_some());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn empalme_registrar_validacion_host() {
    let dir = std::env::temp_dir().join(format!("castor-test-hostval-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));

    let obj = crear_entrada_prueba(&sid);
    comando(&dir, ejecutor.clone(), "crear", json!(obj)).unwrap();

    // Registrar observación válida
    let res = comando(
        &dir,
        ejecutor.clone(),
        "registrar_validacion_host",
        json!({
        "id": sid,
        "observacion": {
            "comprobacion": "recuperacion",
            "aprobada": true,
            "notas": "Recuperación tras cierre probada correctamente"
        }
        }),
    )
    .unwrap();

    assert_eq!(res["observaciones_host"].as_array().unwrap().len(), 1);
    assert_eq!(res["observaciones_host"][0]["comprobacion"], "recuperacion");
    assert_eq!(res["observaciones_host"][0]["aprobada"], true);

    // Intentar registrar con caracteres de control debe fallar
    let err_control = comando(
        &dir,
        ejecutor.clone(),
        "registrar_validacion_host",
        json!({
        "id": sid,
        "observacion": {
            "comprobacion": "continuidad",
            "aprobada": false,
            "notas": "Texto con control \u{0007} inválido"
        }
        }),
    );
    assert!(err_control.is_err());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn empalme_objetivo_horario_ventanas_utc_y_espera_sin_fallar() {
    let dir = std::env::temp_dir().join(format!("castor-test-horario-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));

    let mut obj = crear_entrada_prueba(&sid);
    obj.politica.ventanas_utc = vec![VentanaUtc::nueva(vec![1], 1, 2)];

    comando(&dir, ejecutor.clone(), "crear", json!(obj)).unwrap();
    comando(&dir, ejecutor.clone(), "continuar", json!({ "id": sid })).unwrap();

    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let misiones = MisionesActivas::nueva(2);

    // Ejecutar paso
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();

    // El ejecutor NO debió haber sido invocado (llamadas == 0)
    assert_eq!(ejecutor.llamadas.load(Ordering::SeqCst), 0);

    // La tarea sigue en pendiente y no falló
    let o = store.obtener(&sid).unwrap();
    assert_eq!(o.tareas[0].estado, EstadoTarea::Pendiente);
    assert!(!o.vencido);
    assert!(!o.cancelado);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn empalme_preparar_reversion_y_confirmar_integracion() {
    let dir = std::env::temp_dir().join(format!("castor-test-rev-{}", Uuid::new_v4()));
    let repo_dir = std::env::temp_dir().join(format!("castor-repo-rev-{}", Uuid::new_v4()));
    let base = fiber_rs::safe_git::inicializar_repo_desechable(&repo_dir).unwrap();

    // Crear un commit candidato verificado
    fs::create_dir_all(repo_dir.join("src")).unwrap();
    fs::write(repo_dir.join("src/lib.rs"), "pub fn hola() {}").unwrap();
    fiber_rs::safe_git::git_seguro(&repo_dir, &["add", "."]).unwrap();
    fiber_rs::safe_git::git_seguro(&repo_dir, &["commit", "-m", "Commit candidato"]).unwrap();
    let cand = fiber_rs::safe_git::head_sha(&repo_dir).unwrap();

    let sid = Uuid::new_v4().to_string();
    let mision_id = Uuid::new_v4().to_string();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));

    let mut m = crear_manifiesto_prueba("p-rev", "src/lib.rs");
    m.project.repo = repo_dir.to_string_lossy().into_owned();
    m.project.base_commit = base.clone();

    let obj = NuevoObjetivo {
        cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
        solicitud_id: sid.clone(),
        titulo: "Objetivo Reversión".into(),
        politica: Politica::default(),
        tareas: vec![
            TareaInput {
                id: "t-1".into(),
                criterio: "Tarea 1".into(),
                depende_de: Vec::new(),
                variantes: vec![Variante {
                    agente: "codex".into(),
                    manifiesto: serde_json::to_value(m.clone()).unwrap(),
                }],
                revision_manual: false,
                archivos_aceptacion: vec!["tests/a.js".into()],
                prueba_aceptacion: None, cuenta: None,
            },
            TareaInput {
                id: "t-2".into(),
                criterio: "Tarea 2".into(),
                depende_de: vec!["t-1".into()],
                variantes: vec![Variante {
                    agente: "codex".into(),
                    manifiesto: serde_json::to_value(m).unwrap(),
                }],
                revision_manual: false,
                archivos_aceptacion: vec!["tests/b.js".into()],
                prueba_aceptacion: None, cuenta: None,
            },
        ],
    };

    comando(&dir, ejecutor.clone(), "crear", json!(obj)).unwrap();

    // Simulamos que t-1 fue verificada con la mision_id
    {
        let mut st = JsonObjetivosStore::abrir(&dir).unwrap();
        st.cambiar(&sid, "test_verificar", &mut |o| {
            o.tareas[0].estado = EstadoTarea::Verificada;
            o.tareas[0].mision = Some(mision_id.clone());
            Ok(())
        })
        .unwrap();
    }

    // Preparar reversión para t-1 con el candidato
    let res_rev = comando(
        &dir,
        ejecutor.clone(),
        "preparar_reversion",
        json!({
        "id": sid,
        "tarea": "t-1",
        "candidato": cand,
        }),
    )
    .unwrap();

    let rev_commit = res_rev["tareas"][0]["candidato_reversion"]["commit"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(fiber_rs::safe_git::es_sha_git(&rev_commit));

    // Confirmar integración para t-2 con una base que incluye la reversión debe ser rechazada
    let err_integ = comando(
        &dir,
        ejecutor.clone(),
        "confirmar_integracion",
        json!({
        "id": sid,
        "tarea": "t-2",
        "base_commit": rev_commit,
        }),
    );
    assert!(err_integ.is_err());
    assert!(err_integ
        .unwrap_err()
        .contains("reversión de una dependencia"));

    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&repo_dir);
}

#[test]
fn empalme_memoria_soluciones_integradas() {
    let dir = std::env::temp_dir().join(format!("castor-test-mem-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));

    let obj = crear_entrada_prueba(&sid);
    comando(&dir, ejecutor.clone(), "crear", json!(obj)).unwrap();

    // Marcar verificada
    {
        let mut st = JsonObjetivosStore::abrir(&dir).unwrap();
        st.cambiar(&sid, "test_verificar", &mut |o| {
            o.tareas[0].estado = EstadoTarea::Verificada;
            o.tareas[0].mision = Some(Uuid::new_v4().to_string());
            Ok(())
        })
        .unwrap();
    }

    let mem = comando(
        &dir,
        ejecutor.clone(),
        "memoria",
        json!({
        "proyecto": "proyecto-1",
        "base_commit": "0123456789abcdef0123456789abcdef01234567",
        }),
    )
    .unwrap();

    let lista = mem.as_array().unwrap();
    assert_eq!(lista.len(), 1);
    assert_eq!(lista[0]["tarea"], "tarea-1");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn eliminar_quita_el_objetivo_salvo_con_agente_trabajando() {
    let dir = std::env::temp_dir().join(format!("castor-test-eliminar-{}", Uuid::new_v4()));
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let o = crear_entrada_prueba(&Uuid::new_v4().to_string()).construir();
    store.crear(&o).unwrap();
    let mut ocupado = crear_entrada_prueba(&Uuid::new_v4().to_string()).construir();
    ocupado.tareas[0].estado = EstadoTarea::EnCurso;
    store.crear(&ocupado).unwrap();

    assert!(store
        .eliminar(&ocupado.id)
        .unwrap_err()
        .contains("cancélala"));
    store.eliminar(&o.id).unwrap();
    let ids: Vec<_> = store.listar().unwrap().into_iter().map(|x| x.id).collect();
    assert_eq!(ids, vec![ocupado.id.clone()]);
    assert!(store.eliminar(&o.id).is_err());
    drop(store);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn accion_eliminar_desde_el_comando() {
    let dir = std::env::temp_dir().join(format!("castor-test-eliminar-cmd-{}", Uuid::new_v4()));
    let o = crear_entrada_prueba(&Uuid::new_v4().to_string()).construir();
    JsonObjetivosStore::abrir(&dir).unwrap().crear(&o).unwrap();
    let ejecutor: Arc<dyn EjecutorMision> = Arc::new(EjecutorPrueba::nuevo(true));
    let r = comando(&dir, ejecutor.clone(), "eliminar", json!({ "id": o.id })).unwrap();
    assert_eq!(r["eliminado"], true);
    assert!(JsonObjetivosStore::abrir(&dir)
        .unwrap()
        .listar()
        .unwrap()
        .is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn objetivo_antiguo_sin_campos_nuevos_se_sigue_leyendo() {
    let mut json = serde_json::to_value(crear_entrada_prueba(&Uuid::new_v4().to_string()).construir()).unwrap();
    json.as_object_mut().unwrap().remove("fases_verificadas_corrida");
    json["politica"].as_object_mut().unwrap().remove("max_fases_por_corrida");
    for tarea in json["tareas"].as_array_mut().unwrap() {
        tarea.as_object_mut().unwrap().remove("checkpoint");
        tarea["entrada"].as_object_mut().unwrap().remove("prueba_aceptacion");
    }
    let leido: Objetivo = serde_json::from_value(json).unwrap();
    assert_eq!(leido.tareas[0].estado, EstadoTarea::Pendiente);
    assert_eq!(leido.tareas[0].checkpoint, None);
    assert_eq!(leido.tareas[0].entrada.prueba_aceptacion, None);
    let mut politica = serde_json::to_value(Politica::default()).unwrap();
    politica.as_object_mut().unwrap().remove("max_fases_por_corrida");
    assert_eq!(serde_json::from_value::<Politica>(politica).unwrap().max_fases_por_corrida, None);
}

fn preparar_recuperacion(aceptacion: Option<&str>) -> (std::path::PathBuf, std::path::PathBuf, String, String, Arc<EjecutorPrueba>) {
    let data = std::env::temp_dir().join(format!("recuperar-{}", Uuid::new_v4()));
    let repo = std::env::temp_dir().join(format!("recuperar-repo-{}", Uuid::new_v4()));
    let base = fiber_rs::safe_git::inicializar_repo_desechable(&repo).unwrap();
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::write(repo.join("src/main.rs"), "cambio\n").unwrap();
    let sid = Uuid::new_v4().to_string();
    let run = Uuid::new_v4().to_string();
    let mut entrada = crear_entrada_prueba(&sid);
    let mut manifiesto = crear_manifiesto_prueba("proyecto-1", "src/main.rs");
    manifiesto.project.repo = repo.to_string_lossy().into_owned();
    manifiesto.project.base_commit = base.clone();
    entrada.tareas[0].variantes[0].manifiesto = serde_json::to_value(manifiesto).unwrap();
    entrada.tareas[0].prueba_aceptacion = aceptacion.map(str::to_string);
    let mut objetivo = entrada.construir();
    objetivo.tareas[0].estado = EstadoTarea::Parcial;
    objetivo.tareas[0].mision = Some(run.clone());
    objetivo.tareas[0].checkpoint = Some(CheckpointTarea { run_id: run.clone(), archivos_tocados: vec!["src/main.rs".into()], base_commit: base, base_rama: Some("refs/heads/main".into()) });
    JsonObjetivosStore::abrir(&data).unwrap().crear(&objetivo).unwrap();
    guardar_resultado(&data, &EvidenciaCorrida {
        file_diffs: vec![], before_capture_id: None, after_capture_id: None, run_id: run.clone(), project_id: "proyecto-1".into(),
        mode: "mission".into(), status: "VERIFIED".into(), objective: "Construir persistencia limpia".into(), changed_files: vec!["src/main.rs".into()],
        provider_invocations: 1, receipts: vec![ReciboInvocacion { agent: "codex".into(), role: "implementer".into(), executable: "codex".into(), exit_code: 0, termination: "CONFIRMED".into(), start_ms: None, end_ms: None }],
        audit_verdict: Some("PASS".into()), reason: None, error: None, extra: json!({"test_output":"test fase::aceptacion ... ok"}),
    }).unwrap();
    (data, repo, sid, run, Arc::new(EjecutorPrueba::nuevo(true)))
}

#[test]
fn recuperar_ultima_verifica_sin_llamar_al_agente() {
    let (data, repo, sid, _, ejecutor) = preparar_recuperacion(None);
    let r = comando(&data, ejecutor.clone(), "recuperar_ultima", json!({"id":sid,"tarea":"tarea-1"})).unwrap();
    assert_eq!(r["tareas"][0]["estado"], "verificada");
    assert_eq!(ejecutor.llamadas.load(Ordering::SeqCst), 0);
    let _ = fs::remove_dir_all(data); let _ = fs::remove_dir_all(repo);
}

#[test]
fn recuperar_ultima_rechaza_head_distinto() {
    let (data, repo, sid, _, ejecutor) = preparar_recuperacion(None);
    fiber_rs::safe_git::git_seguro(&repo, &["add", "."]).unwrap();
    fiber_rs::safe_git::git_seguro(&repo, &["commit", "-m", "cambio"] ).unwrap();
    assert!(comando(&data, ejecutor, "recuperar_ultima", json!({"id":sid,"tarea":"tarea-1"})).unwrap_err().contains("Plan obsoleto"));
    let _ = fs::remove_dir_all(data); let _ = fs::remove_dir_all(repo);
}

#[test]
fn recuperar_ultima_mantiene_parcial_si_falla_una_compuerta() {
    let (data, repo, sid, _, ejecutor) = preparar_recuperacion(Some("otra::aceptacion"));
    let r = comando(&data, ejecutor, "recuperar_ultima", json!({"id":sid,"tarea":"tarea-1"})).unwrap();
    assert_eq!(r["tareas"][0]["estado"], "parcial");
    assert!(r["tareas"][0]["motivo"].as_str().unwrap().contains("prueba_aceptacion"));
    assert!(JsonObjetivosStore::abrir(&data).unwrap().obtener(r["id"].as_str().unwrap()).unwrap().tareas[0].checkpoint.is_some());
    let _ = fs::remove_dir_all(data); let _ = fs::remove_dir_all(repo);
}

#[test]
fn max_fases_pausa_el_objetivo_y_continuar_reinicia() {
    let dir = std::env::temp_dir().join(format!("max-fases-{}", Uuid::new_v4()));
    let sid = Uuid::new_v4().to_string();
    let mut entrada = crear_entrada_prueba(&sid);
    entrada.politica.max_fases_por_corrida = Some(1);
    let mut objetivo = entrada.construir();
    objetivo.pausado = false;
    JsonObjetivosStore::abrir(&dir).unwrap().crear(&objetivo).unwrap();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));
    assert!(paso_objetivo(&mut JsonObjetivosStore::abrir(&dir).unwrap(), ejecutor.as_ref(), &dir, &MisionesActivas::nueva(1), &sid).unwrap());
    let pausa = JsonObjetivosStore::abrir(&dir).unwrap().obtener(&sid).unwrap();
    assert!(pausa.pausado);
    assert_eq!(pausa.tareas[0].motivo, "Límite de fases por corrida alcanzado");
    assert_eq!(pausa.fases_verificadas_corrida, 1);
    comando(&dir, ejecutor, "continuar", json!({"id":sid})).unwrap();
    let reanudado = JsonObjetivosStore::abrir(&dir).unwrap().obtener(&sid).unwrap();
    assert!(!reanudado.pausado);
    assert_eq!(reanudado.fases_verificadas_corrida, 0);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn parcial_no_desbloquea_y_reanudacion_es_explicita() {
    let sid = Uuid::new_v4().to_string();
    let mut entrada = crear_entrada_prueba(&sid);
    entrada.tareas.push(TareaInput {
        id: "dependiente".into(), criterio: "esperar verificación".into(), depende_de: vec!["tarea-1".into()],
        variantes: entrada.tareas[0].variantes.clone(), revision_manual: false, archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None,
    });
    let mut objetivo = entrada.construir();
    objetivo.pausado = false;
    objetivo.tareas[0].estado = EstadoTarea::Parcial;
    objetivo.tareas[0].checkpoint = Some(CheckpointTarea {
        run_id: Uuid::new_v4().to_string(), archivos_tocados: vec!["src/main.rs".into()],
        base_commit: "0123456789abcdef0123456789abcdef01234567".into(),
        base_rama: None,
    });
    assert!(!objetivo.lista(1));
    objetivo.tareas[0].reanudar().unwrap();
    assert_eq!(objetivo.tareas[0].estado, EstadoTarea::Pendiente);
    assert!(objetivo.tareas[0].checkpoint.is_some());
    assert_eq!(serde_json::to_value(EstadoTarea::Parcial).unwrap(), "parcial");
}

#[test]
fn prueba_aceptacion_ausente_o_ignorada_no_verifica() {
    for salida in [None, Some("test fase::aceptacion ... ignored".to_string())] {
        let data = std::env::temp_dir().join(format!("castor-aceptacion-{}", Uuid::new_v4()));
        let repo = data.join("repo");
        let base = fiber_rs::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let mut manifiesto = crear_manifiesto_prueba("proyecto-1", "src/main.rs");
        manifiesto.project.repo = repo.to_string_lossy().into_owned();
        manifiesto.project.base_commit = base;
        let manifiesto_lectura = manifiesto.clone();
        let mut entrada = crear_entrada_prueba(&Uuid::new_v4().to_string());
        entrada.tareas[0].variantes[0].manifiesto = serde_json::to_value(manifiesto).unwrap();
        entrada.tareas[0].prueba_aceptacion = Some("fase::aceptacion".into());
        let mut objetivo = entrada.construir();
        objetivo.pausado = false;
        let id = objetivo.id.clone();
        let mut store = JsonObjetivosStore::abrir(&data).unwrap();
        store.crear(&objetivo).unwrap();
        let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));
        *ejecutor.salida_pruebas.lock().unwrap() = salida;

        assert!(paso_objetivo(&mut store, ejecutor.as_ref(), &data, &MisionesActivas::nueva(1), &id).unwrap());
        let tarea = &store.obtener(&id).unwrap().tareas[0];
        assert_ne!(tarea.estado, EstadoTarea::Verificada);
        let resultado = fiber_rs::objetivo_resultado::leer_resultado(
            &data, tarea.mision.as_deref().unwrap(),
            &manifiesto_lectura,
        ).unwrap().unwrap();
        assert_eq!(resultado.reason.as_deref(), Some("PRUEBA_ACEPTACION_NO_VERIFICADA"));
        drop(store);
        let _ = fs::remove_dir_all(data);
    }
}
