//! Ayuda compartida para las pruebas de objetivos persistentes.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

use fiber_rs::evidence::{EvidenciaCorrida, ReciboInvocacion};
use fiber_rs::mission::{
    AsignacionMision, ManifiestoMision, PresupuestoManifiesto, ProyectoManifiesto,
};
use fiber_rs::objetivos::*;
use fiber_rs::runner::EjecutorMision;
use serde_json::json;

/// Ejecutor de prueba configurable.
pub(crate) struct EjecutorPrueba {
    pub(crate) turnos: Arc<std::sync::Mutex<Vec<Vec<String>>>>,
    pub(crate) llamadas: AtomicU32,
    pub(crate) debe_pasar: AtomicBool,
    pub(crate) veredicto_auditoria: Arc<std::sync::Mutex<Option<String>>>,
    pub(crate) archivo_modificado: Arc<std::sync::Mutex<String>>,
    pub(crate) error_personalizado: Arc<std::sync::Mutex<Option<String>>>,
    pub(crate) salida_pruebas: Arc<std::sync::Mutex<Option<String>>>,
}

impl EjecutorPrueba {
    pub(crate) fn nuevo(pasa: bool) -> Self {
        Self {
            turnos: Arc::new(std::sync::Mutex::new(Vec::new())),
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
    fn ejecutar_manifiesto_con_cuenta(&self, manifiesto: &ManifiestoMision, run_id: &str, cancelado: &Arc<AtomicBool>, _: [Option<&str>; 3], _: &std::path::Path) -> Result<EvidenciaCorrida, String> {
        self.turnos.lock().unwrap().push(manifiesto.turno.notas.clone());
        self.ejecutar(run_id, &manifiesto.project.id, &manifiesto.objective, cancelado)
    }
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
                    rtk_tokens_ahorrados: None,
                    contexto_codex: None,
                    agent: "claude".into(),
                    role: "supervisor".into(),
                    executable: "claude".into(),
                    exit_code: 0,
                    termination: "CONFIRMED".into(),
                    start_ms: Some(0),
                    end_ms: Some(10),
                    uso: None, modelo: None, costo_api: None, fecha_ms: None,
                },
                ReciboInvocacion {
                    rtk_tokens_ahorrados: None,
                    contexto_codex: None,
                    agent: "codex".into(),
                    role: "implementer".into(),
                    executable: "codex".into(),
                    exit_code: 0,
                    termination: "CONFIRMED".into(),
                    start_ms: Some(10),
                    end_ms: Some(20),
                    uso: None, modelo: None, costo_api: None, fecha_ms: None,
                },
                ReciboInvocacion {
                    rtk_tokens_ahorrados: None,
                    contexto_codex: None,
                    agent: "claude".into(),
                    role: "auditor".into(),
                    executable: "claude".into(),
                    exit_code: 0,
                    termination: "CONFIRMED".into(),
                    start_ms: Some(20),
                    end_ms: Some(30),
                    uso: None, modelo: None, costo_api: None, fecha_ms: None,
                },
            ],
            audit_verdict: audit,
            error: err,
            reason: Some("Fallo de prueba repetido".into()),
            extra: json!({ "test_output": salida_pruebas }),
        })
    }
}

pub(crate) fn crear_manifiesto_prueba(project_id: &str, archivo_escritura: &str) -> ManifiestoMision {
    ManifiestoMision { turno: Default::default(),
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
            timeout_per_invocation_ms: Some(60000), silence_timeout_ms: None,
        }),
    }
}

pub(crate) fn crear_entrada_prueba(solicitud_id: &str) -> NuevoObjetivo {
    let m = crear_manifiesto_prueba("proyecto-1", "src/main.rs");
    NuevoObjetivo {
        cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
        solicitud_id: solicitud_id.to_string(),
        titulo: "Objetivo Principal Persistente".into(),
        politica: Politica {
            permisos: None,
            modo: Modo::Supervisado,
            intentos_por_agente: 3,
            intentos_totales: 6,
            sustituciones: 1,
            estancamiento: 2,
            ventanas_utc: Vec::new(),
            vence_en: None,
            max_invocaciones: Some(18),
            max_fases_por_corrida: None, concurrencia_maxima_fases: 1, repartir_cuentas: false, destrabador: Default::default(),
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


/// Carga una tarea anterior a p42 para comprobar que conserva su comportamiento.
pub(crate) fn guardar_heredado(dir: &std::path::Path, entrada: NuevoObjetivo) -> serde_json::Value {
    use fiber_rs::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
    entrada.validar().unwrap();
    let objetivo = entrada.construir();
    JsonObjetivosStore::abrir(dir).unwrap().crear(&objetivo).unwrap();
    serde_json::to_value(objetivo).unwrap()
}
