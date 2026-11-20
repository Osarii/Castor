//! Pruebas de integración del núcleo de trabajo persistente en Castor Fiber.

use std::fs;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

use fiber_rs::autonomia::{comando, paso};
use fiber_rs::evidence::{EvidenciaCorrida, ReciboInvocacion};
use fiber_rs::misiones_activas::MisionesActivas;
use fiber_rs::mission::{
    AsignacionMision, ManifiestoMision, PresupuestoManifiesto, ProyectoManifiesto,
};
use fiber_rs::objetivo_reinicio::recuperar;
use fiber_rs::objetivo_resultado::guardar_resultado;
use fiber_rs::objetivos::*;
use fiber_rs::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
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

        Ok(EvidenciaCorrida {
            run_id: run_id.to_string(),
            project_id: project_id.to_string(),
            mode: "mission".into(),
            status: if pasa { "VERIFIED".into() } else { "FAILED".into() },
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
            extra: json!({}),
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
        assignments: vec![AsignacionMision {
            id: "asig-1".into(),
            agent: "codex".into(),
            write_scope: vec![archivo_escritura.to_string()],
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
        }],
    }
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

#[test]
fn validaciones_contrato_ciclos_archivos_aceptacion_y_manifiesto() {
    let sid = Uuid::new_v4().to_string();

    // 1. Archivo de aceptación dentro del alcance de escritura
    let mut entrada_invalida = crear_entrada_prueba(&sid);
    entrada_invalida.tareas[0].archivos_aceptacion = vec!["src/main.rs".into()];
    assert!(entrada_invalida.validar().unwrap_err().contains("alcance de escritura"));

    // 2. Dependencia con ciclo (A depende de B, B depende de A)
    let m = crear_manifiesto_prueba("p1", "src/main.rs");
    let mut entrada_ciclo = crear_entrada_prueba(&sid);
    entrada_ciclo.tareas = vec![
        TareaInput {
            id: "tarea-a".into(),
            criterio: "A".into(),
            depende_de: vec!["tarea-b".into()],
            variantes: vec![Variante { agente: "codex".into(), manifiesto: serde_json::to_value(&m).unwrap() }],
            revision_manual: false,
            archivos_aceptacion: vec![],
        },
        TareaInput {
            id: "tarea-b".into(),
            criterio: "B".into(),
            depende_de: vec!["tarea-a".into()],
            variantes: vec![Variante { agente: "codex".into(), manifiesto: serde_json::to_value(&m).unwrap() }],
            revision_manual: false,
            archivos_aceptacion: vec![],
        },
    ];
    assert!(entrada_ciclo.validar().unwrap_err().contains("ciclo") || entrada_ciclo.validar().unwrap_err().contains("después"));

    // 3. Manifiesto inválido (objetivo vacío)
    let mut m_invalido = m.clone();
    m_invalido.objective = "".into();
    let mut entrada_manif_invalido = crear_entrada_prueba(&sid);
    entrada_manif_invalido.tareas[0].variantes[0].manifiesto = serde_json::to_value(&m_invalido).unwrap();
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
        Variante { agente: "codex".into(), manifiesto: serde_json::to_value(m1).unwrap() },
        Variante { agente: "antigravity".into(), manifiesto: serde_json::to_value(m2).unwrap() },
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
    comando(&dir, ejecutor.clone(), "aprobar_tarea", json!({ "id": sid, "tarea": "tarea-1" })).unwrap();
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
    assert_ne!(store.obtener(&sid).unwrap().tareas[0].estado, EstadoTarea::Verificada);

    // Reautorizar tarea y continuar objetivo en modo supervisado
    drop(store);
    comando(&dir, ejecutor.clone(), "aprobar_tarea", json!({ "id": sid, "tarea": "tarea-1" })).unwrap();
    comando(&dir, ejecutor.clone(), "continuar", json!({ "id": sid })).unwrap();
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();

    // 2. Si se modificó un archivo fuera del alcance autorizado -> no se verifica
    *ejecutor.veredicto_auditoria.lock().unwrap() = Some("PASS".into());
    *ejecutor.archivo_modificado.lock().unwrap() = "src/fuera_de_alcance.rs".into();
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    assert_ne!(store.obtener(&sid).unwrap().tareas[0].estado, EstadoTarea::Verificada);

    // Reautorizar tarea y continuar objetivo
    drop(store);
    comando(&dir, ejecutor.clone(), "aprobar_tarea", json!({ "id": sid, "tarea": "tarea-1" })).unwrap();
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

    // Guardar evidencia válida en objetivos-resultados/
    let m = crear_manifiesto_prueba("proyecto-1", "src/main.rs");
    let ev = EvidenciaCorrida {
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
        extra: json!({}),
    };
    guardar_resultado(&dir, &ev).unwrap();

    // Ejecutar recuperación
    recuperar(&mut store, &dir).unwrap();

    let o = store.obtener(&sid).unwrap();
    assert_eq!(o.tareas[0].estado, EstadoTarea::Verificada);
    assert!(o.tareas[0].motivo.contains("recuperación de reinicio"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn recuperacion_reinicio_cierre_forzado_a_mitad_de_intento_bloquea_sin_repetir() {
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
    // La tarea debe quedar BLOQUEADA y NO se repite
    assert_eq!(o.tareas[0].estado, EstadoTarea::Bloqueada);
    assert_eq!(o.estado(), EstadoObjetivo::Bloqueado);
    assert!(o.tareas[0].motivo.contains("BLOQUEO: ejecución incierta tras reinicio"));

    // El trabajador no debe despacharla de nuevo
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));
    let misiones = MisionesActivas::nueva(1);
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    assert_eq!(ejecutor.llamadas.load(Ordering::SeqCst), 0);

    let _ = fs::remove_dir_all(&dir);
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

    let res_a = misiones.reservar("proyecto-A", &repo_a, "mision-1").unwrap();
    // proyecto-A ya no está disponible; segundo intento para el mismo proyecto falla
    assert!(!misiones.disponible("proyecto-A"));
    assert!(misiones.reservar("proyecto-A", &repo_a, "mision-1b").is_err());

    // proyecto-B sigue disponible (concurrencia 2)
    assert!(misiones.disponible("proyecto-B"));
    let res_b = misiones.reservar("proyecto-B", &repo_b, "mision-2").unwrap();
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
    let res = comando(&dir, ejecutor.clone(), "descartar_tarea", json!({ "id": sid, "tarea": "tarea-1" })).unwrap();
    assert_eq!(res["tareas"][0]["estado"], "descartada");

    // Cancelar objetivo
    let res = comando(&dir, ejecutor.clone(), "cancelar", json!({ "id": sid })).unwrap();
    assert_eq!(res["cancelado"], true);

    let _ = fs::remove_dir_all(&dir);
}
