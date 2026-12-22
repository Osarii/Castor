//! Motor de corridas en memoria y utilidades de `server/live-runner.mjs`:
//! `claude_final_text`, `diagnostic_text`, `test_canary_expected` y `LiveRunner`.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::evidence::{guardar_evidencia, EvidenciaCorrida};
use crate::mission::{ManifiestoMision, validar_manifiesto};

/// Extrae el texto final de la salida JSON o JSONL de Claude Code.
pub fn claude_final_text(output: &str) -> String {
    let salida = output.trim();
    for linea in std::iter::once(salida).chain(salida.lines().rev()) {
        let trim = linea.trim();
        if trim.is_empty() {
            continue;
        }
        if let Ok(val) = serde_json::from_str::<Value>(trim) {
            if let Some(res) = val.get("result").and_then(Value::as_str) {
                return res.to_string();
            }
            if let Some(txt) = val.get("text").and_then(Value::as_str) {
                return txt.to_string();
            }
        }
    }
    output.trim().to_string()
}

/// Recorta un texto de diagnóstico a `limit` caracteres preservando límites UTF-8.
pub fn diagnostic_text(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_string();
    }
    text.chars().take(limit).collect()
}

/// Verifica si la salida contiene el marcador exacto del canario de pruebas.
pub fn test_canary_expected(stdout: &str) -> bool {
    stdout.contains("ORCHESTOR_CANARY_V1")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventoCorrida {
    #[serde(rename = "type")]
    pub tipo: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
}

#[derive(Debug, Clone)]
pub struct CorridaActiva {
    pub id: String,
    pub owner: String,
    pub project_id: String,
    pub status: String,
    pub events: Vec<EventoCorrida>,
}

/// Abstracción para ejecutar una misión; en pruebas se inyecta un doble sin agentes reales.
pub trait EjecutorMision: Send + Sync {
    fn destrabador_disponible(&self) -> bool { false }
    fn diagnosticar_bloqueo(&self, _m: &ManifiestoMision, _config: &crate::destrabador::Configuracion,
        _entrada: &Value, _run: &str, _cuentas: &[Option<String>; 3]) -> Result<crate::destrabador::Propuesta, String> {
        Err("Proveedor del destrabador no configurado".into())
    }

    fn ejecutar(
        &self,
        run_id: &str,
        project_id: &str,
        objetivo: &str,
        cancelado: &Arc<AtomicBool>,
    ) -> Result<EvidenciaCorrida, String>;

    /// El despacho persistente suministra el manifiesto exacto de cada tarea.
    /// Los ejecutores de prueba pueden usar la implementación compatible.
    fn ejecutar_manifiesto(
        &self,
        manifiesto: &ManifiestoMision,
        run_id: &str,
        cancelado: &Arc<AtomicBool>,
    ) -> Result<EvidenciaCorrida, String> {
        self.ejecutar(run_id, &manifiesto.project.id, &manifiesto.objective, cancelado)
    }

    /// Contexto de cuenta del objetivo; los dobles de prueba conservan la ruta compatible.
    fn ejecutar_manifiesto_con_cuenta(
        &self, manifiesto: &ManifiestoMision, run_id: &str, cancelado: &Arc<AtomicBool>,
        _cuentas: [Option<&str>; 3], _data: &Path,
    ) -> Result<EvidenciaCorrida, String> {
        self.ejecutar_manifiesto(manifiesto, run_id, cancelado)
    }

    /// Progreso real de la corrida en curso (invocaciones hechas y la activa), si el ejecutor lo lleva.
    fn progreso(&self, _run_id: &str) -> Option<Value> {
        None
    }
}

/// Ejecutor fail-closed por defecto cuando no hay agentes reales autorizados.
pub struct EjecutorFailClosed;

impl EjecutorMision for EjecutorFailClosed {
    fn ejecutar(
        &self,
        _run_id: &str,
        _project_id: &str,
        _objetivo: &str,
        _cancelado: &Arc<AtomicBool>,
    ) -> Result<EvidenciaCorrida, String> {
        Err("MISSION_NOT_AUTHORIZED: requiere autorización explícita del operador para agentes reales".into())
    }
}

const MAX_CORRIDAS_EN_MEMORIA: usize = 50;

#[derive(Default)]
struct EstadoCorridas {
    mapa: HashMap<String, CorridaActiva>,
    orden: VecDeque<String>,
}

impl EstadoCorridas {
    fn insertar(&mut self, run_id: String, corrida: CorridaActiva) {
        self.mapa.insert(run_id.clone(), corrida);
        self.orden.push_back(run_id);
        self.podar();
    }

    fn podar(&mut self) {
        while self.mapa.len() > MAX_CORRIDAS_EN_MEMORIA {
            let Some(pos) = self
                .orden
                .iter()
                .position(|id| self.mapa.get(id).is_none_or(|r| r.status != "RUNNING"))
            else {
                break;
            };
            if let Some(vieja) = self.orden.remove(pos) {
                self.mapa.remove(&vieja);
            }
        }
    }
}

pub struct LiveRunner {
    data_dir: PathBuf,
    ejecutor: Arc<dyn EjecutorMision>,
    runs: Arc<Mutex<EstadoCorridas>>,
    cancelaciones: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    provider_invocations: Arc<AtomicU32>,
}

impl LiveRunner {
    pub fn nuevo(data_dir: PathBuf, ejecutor: Arc<dyn EjecutorMision>) -> Self {
        Self {
            data_dir,
            ejecutor,
            runs: Arc::new(Mutex::new(EstadoCorridas::default())),
            cancelaciones: Arc::new(Mutex::new(HashMap::new())),
            provider_invocations: Arc::new(AtomicU32::new(0)),
        }
    }

    pub fn total_invocaciones(&self) -> u32 {
        self.provider_invocations.load(Ordering::SeqCst)
    }

    pub fn obtener_corrida(&self, run_id: &str) -> Option<CorridaActiva> {
        self.runs.lock().ok()?.mapa.get(run_id).cloned()
    }

    /// Inicia la misión en un hilo en segundo plano (`std::thread`), devolviendo inmediatamente
    /// la corrida en estado `RUNNING`.
    pub fn iniciar_mision(
        &self,
        owner: &str,
        project_id: &str,
        objetivo: &str,
    ) -> Result<CorridaActiva, String> {
        self.iniciar_mision_con_ejecutor(owner, project_id, objetivo, self.ejecutor.clone())
    }

    pub fn iniciar_mision_con_ejecutor(
        &self,
        owner: &str,
        project_id: &str,
        objetivo: &str,
        ejecutor: Arc<dyn EjecutorMision>,
    ) -> Result<CorridaActiva, String> {
        let run_id = Uuid::new_v4().to_string();
        let inicial = CorridaActiva {
            id: run_id.clone(),
            owner: owner.to_string(),
            project_id: project_id.to_string(),
            status: "RUNNING".into(),
            events: vec![EventoCorrida {
                tipo: "run_started".into(),
                status: "RUNNING".into(),
                message: Some("Misión iniciada".into()),
                result: None,
            }],
        };

        let flag_cancelado = Arc::new(AtomicBool::new(false));
        if let Ok(mut m) = self.runs.lock() {
            m.insertar(run_id.clone(), inicial.clone());
        }
        if let Ok(mut c) = self.cancelaciones.lock() {
            c.insert(run_id.clone(), flag_cancelado.clone());
        }

        let runs_bg = self.runs.clone();
        let cancelaciones_bg = self.cancelaciones.clone();
        let inv_bg = self.provider_invocations.clone();
        let ejecutor_bg = ejecutor;
        let data_dir_bg = self.data_dir.clone();
        let run_id_bg = run_id.clone();
        let project_id_bg = project_id.to_string();
        let objetivo_bg = objetivo.to_string();

        thread::spawn(move || {
            let resultado = ejecutor_bg.ejecutar(
                &run_id_bg,
                &project_id_bg,
                &objetivo_bg,
                &flag_cancelado,
            );

            // La cancelación y la publicación final comparten el mismo candado.
            let mut mapa = runs_bg.lock().unwrap_or_else(|e| e.into_inner());
            let fue_cancelada = flag_cancelado.load(Ordering::SeqCst);
            let (status_final, evento_final, evidencia) = if fue_cancelada {
                (
                    "CANCELLED".to_string(),
                    EventoCorrida {
                        tipo: "cancelled".into(),
                        status: "CANCELLED".into(),
                        message: Some("Cancelado por el operador".into()),
                        result: None,
                    },
                    EvidenciaCorrida {
                        file_diffs: vec![],
                        before_capture_id: None,
                        after_capture_id: None,
                        run_id: run_id_bg.clone(),
                        project_id: project_id_bg,
                        mode: "mission".into(),
                        status: "CANCELLED".into(),
                        objective: objetivo_bg,
                        changed_files: vec![],
                        provider_invocations: 0,
                        receipts: vec![],
                        audit_verdict: None,
                        reason: None,
                        error: Some("Cancelado por el operador".into()),
                        extra: json!({}),
                    },
                )
            } else {
                match resultado {
                    Ok(ev) => {
                        inv_bg.fetch_add(ev.provider_invocations, Ordering::SeqCst);
                        let st = ev.status.clone();
                        let ev_fin = EventoCorrida {
                            tipo: "finished".into(),
                            status: st.clone(),
                            message: None,
                            result: Some(json!({
                                "changed_files": ev.changed_files,
                                "audit": { "verdict": ev.audit_verdict },
                                "error": ev.error,
                            })),
                        };
                        (st, ev_fin, ev)
                    }
                    Err(err) => (
                        "FAILED".to_string(),
                        EventoCorrida {
                            tipo: "finished".into(),
                            status: "FAILED".into(),
                            message: Some(err.clone()),
                            result: Some(json!({ "error": err })),
                        },
                        EvidenciaCorrida {
                            file_diffs: vec![],
                            before_capture_id: None,
                            after_capture_id: None,
                            run_id: run_id_bg.clone(),
                            project_id: project_id_bg,
                            mode: "mission".into(),
                            status: "FAILED".into(),
                            objective: objetivo_bg,
                            changed_files: vec![],
                            provider_invocations: 0,
                            receipts: vec![],
                            audit_verdict: None,
                            reason: None,
                            error: Some(err),
                            extra: json!({}),
                        },
                    ),
                }
            };

            let _ = guardar_evidencia(&data_dir_bg, &evidencia);

            if let Some(run) = mapa.mapa.get_mut(&run_id_bg) {
                if run.status != "CANCELLED" {
                    run.status = status_final;
                    run.events.push(evento_final);
                }
            }
            mapa.podar();
            drop(mapa);
            if let Ok(mut c) = cancelaciones_bg.lock() {
                c.remove(&run_id_bg);
            }
        });

        Ok(inicial)
    }

    pub fn iniciar_mision_con_manifiesto(
        &self,
        owner: &str,
        manifiesto: &ManifiestoMision,
        ejecutor: Arc<dyn EjecutorMision>,
    ) -> Result<CorridaActiva, String> {
        validar_manifiesto(manifiesto)?;
        self.iniciar_mision_con_ejecutor(
            owner,
            &manifiesto.project.id,
            &manifiesto.objective,
            ejecutor,
        )
    }

    pub fn cancelar_mision(&self, run_id: &str, owner: &str) -> bool {
        let mut cancelada = false;
        if let Ok(mut mapa) = self.runs.lock() {
            if let Some(run) = mapa.mapa.get_mut(run_id) {
                if run.owner == owner && run.status == "RUNNING" {
                    if let Ok(c) = self.cancelaciones.lock() {
                        if let Some(flag) = c.get(run_id) {
                            flag.store(true, Ordering::SeqCst);
                        }
                    }
                    run.status = "CANCELLED".into();
                    run.events.push(EventoCorrida {
                        tipo: "cancelled".into(),
                        status: "CANCELLED".into(),
                        message: Some("Cancelado por el operador".into()),
                        result: None,
                    });
                    cancelada = true;
                }
            }
        }
        cancelada
    }

    /// Señaliza la cancelación de todas las corridas activas. Devuelve `true` si no queda ninguna en curso.
    pub fn cancelar_todas(&self) -> bool {
        if let Ok(mut mapa) = self.runs.lock() {
            if let Ok(c) = self.cancelaciones.lock() {
                for (run_id, run) in mapa.mapa.iter_mut() {
                    if run.status == "RUNNING" {
                        if let Some(flag) = c.get(run_id) {
                            flag.store(true, Ordering::SeqCst);
                        }
                        run.status = "CANCELLED".into();
                        run.events.push(EventoCorrida {
                            tipo: "cancelled".into(),
                            status: "CANCELLED".into(),
                            message: Some("Cancelado al cerrar la aplicación".into()),
                            result: None,
                        });
                    }
                }
            }
        }
        if let Ok(c) = self.cancelaciones.lock() {
            for flag in c.values() {
                flag.store(true, Ordering::SeqCst);
            }
            c.is_empty()
        } else {
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mission::{AsignacionMision, ProyectoManifiesto};

    #[test]
    fn cada_lanzamiento_valida_su_manifiesto() {
        let runner = LiveRunner::nuevo(std::env::temp_dir(), Arc::new(EjecutorFailClosed));
        let mut manifiesto = ManifiestoMision { turno: Default::default(),
            schema: "orchestor.mission/v1".into(),
            plantilla: None,
            datos_proyecto: None,
            supervisor: None,
            auditor: None,
            supervisor_config: None,
            auditor_config: None,
            name: None,
            project: ProyectoManifiesto { id: "trabajo-1".into(), repo: "/tmp".into(), base_commit: "abc".into(), test_command: None },
            objective: "Implementar".into(),
            assignments: vec![AsignacionMision { id: "uno".into(), agent: "codex".into(), write_scope: vec!["src/main.rs".into()], config: None }],
            authorized_files: vec!["src/main.rs".into()],
            budget: None,
        };
        manifiesto.authorized_files.clear();
        assert!(runner.iniciar_mision_con_manifiesto("fde", &manifiesto, Arc::new(EjecutorFailClosed)).is_err());
        manifiesto.authorized_files.push("src/main.rs".into());
        let corrida = runner.iniciar_mision_con_manifiesto("fde", &manifiesto, Arc::new(EjecutorFailClosed)).unwrap();
        assert_eq!(corrida.project_id, "trabajo-1");
    }

    #[test]
    fn utilidades_de_live_runner_funcionan_igual_que_node() {
        assert_eq!(
            claude_final_text("{\"type\":\"init\"}\n{\"result\":\"plan listo\"}"),
            "plan listo"
        );
        assert_eq!(diagnostic_text("abcdef", 3), "abc");
        assert!(test_canary_expected("salida ORCHESTOR_CANARY_V1 fin"));
        assert!(!test_canary_expected("otra salida"));
    }

    #[test]
    fn cancelacion_real_de_corrida_running_y_respeto_de_owner() {
        use std::time::Duration;

        struct EjecutorLento;
        impl EjecutorMision for EjecutorLento {
            fn ejecutar(
                &self,
                run_id: &str,
                project_id: &str,
                objetivo: &str,
                cancelado: &Arc<AtomicBool>,
            ) -> Result<EvidenciaCorrida, String> {
                for _ in 0..50 {
                    if cancelado.load(Ordering::SeqCst) {
                        return Err("RUN_CANCELLED".into());
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                Ok(EvidenciaCorrida {
                    file_diffs: vec![],
                    before_capture_id: None,
                    after_capture_id: None,
                    run_id: run_id.into(),
                    project_id: project_id.into(),
                    mode: "mission".into(),
                    status: "VERIFIED".into(),
                    objective: objetivo.into(),
                    changed_files: vec![],
                    provider_invocations: 1,
                    receipts: vec![],
                    audit_verdict: Some("PASS".into()),
                    reason: None,
                    error: None,
                    extra: json!({}),
                })
            }
        }

        let dir = std::env::temp_dir().join(format!("fiber-rs-cancel-{}", Uuid::new_v4()));
        let runner = LiveRunner::nuevo(dir.clone(), Arc::new(EjecutorLento));
        let corrida = runner.iniciar_mision("owner-1", "p1", "Objetivo lento").unwrap();
        assert_eq!(corrida.status, "RUNNING");

        // Otro owner no puede cancelar
        assert!(!runner.cancelar_mision(&corrida.id, "otro-owner"));
        // El dueño sí puede cancelar
        assert!(runner.cancelar_mision(&corrida.id, "owner-1"));

        let evidencia = (0..100).find_map(|_| {
            let ev = crate::evidence::leer_evidencia(&dir, &corrida.id).ok();
            if ev.is_none() { thread::sleep(Duration::from_millis(10)); }
            ev
        }).expect("El trabajador debe guardar la cancelación");
        let final_run = runner.obtener_corrida(&corrida.id).unwrap();
        assert_eq!(final_run.status, "CANCELLED");
        assert_eq!(evidencia.status, final_run.status);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn poda_corridas_terminadas_sin_descartar_las_activas() {
        let mut estado = EstadoCorridas::default();
        let activa = CorridaActiva {
            id: "activa".into(),
            owner: "op".into(),
            project_id: "p1".into(),
            status: "RUNNING".into(),
            events: vec![],
        };
        estado.insertar("activa".into(), activa);
        for i in 0..(MAX_CORRIDAS_EN_MEMORIA + 10) {
            let id = format!("fin-{i}");
            estado.insertar(
                id.clone(),
                CorridaActiva {
                    id,
                    owner: "op".into(),
                    project_id: "p1".into(),
                    status: "VERIFIED".into(),
                    events: vec![],
                },
            );
        }
        assert_eq!(estado.mapa.len(), MAX_CORRIDAS_EN_MEMORIA);
        assert!(estado.mapa.contains_key("activa"));
        assert!(!estado.mapa.contains_key("fin-0"));
        assert!(estado.mapa.contains_key(&format!("fin-{}", MAX_CORRIDAS_EN_MEMORIA + 9)));
    }
}
