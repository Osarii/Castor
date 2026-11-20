use crate::backend::{
    consultar_salud_castor, validar_manifiesto_s0, verificar_salud_ollama_remoto, ArchivoCandidato,
    AsignacionS0, AuditoriaCiclo, BackendError, CandidatoCiclo, CasoCastorEvaluado, CicloMision,
    ConfiguracionUsuario, ConsultaCastor, DetalleMision, EstadoCastor, EstadoMotor,
    EstadoServicios, EventoMision, FiberBackend, HallazgoAuditoria, InfoCastorMision,
    PresupuestoS0, ReciboInvocacion, ResultadoPruebaConexion, ResultadoPruebasCiclo,
    ResultadoValidacionManifiesto, ResumenManifiestoS0, ResumenMision, ResumenProyecto, UsoTokens,
    VeredictoMision, ENGINE_CHECKPOINT,
};
use crate::contracts::{sha256_hex, validate_manifest};
use crate::live_projects::LiveProjects;
use crate::live_runner::{
    CastorBridge, CastorConsultation, LiveRunner, LiveRunnerConfig, RunEvent, RunEvidence,
    StartRunInput,
};
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use uuid::Uuid;

pub type EventSinkCallback = Arc<dyn Fn(EventoMision) + Send + Sync>;

#[derive(Clone)]
pub struct BackendCastorBridge {
    pub data_dir: PathBuf,
    pub puente_castor: Arc<AtomicBool>,
}

impl CastorBridge for BackendCastorBridge {
    fn consult(
        &self,
        mission_id: &str,
        cycle: usize,
        test_output: &str,
    ) -> Option<CastorConsultation> {
        if !self.puente_castor.load(Ordering::SeqCst) {
            return None;
        }
        let (url, _) = crate::config::resolver_castor_url(Some(&self.data_dir));
        let reranker = std::env::var("ORCHESTOR_FIBER_CASTOR_RERANKER")
            .or_else(|_| std::env::var("CASTOR_RERANKER"))
            .ok();
        let timeout_ms = std::env::var("ORCHESTOR_FIBER_CASTOR_TIMEOUT_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(crate::castor::FIBER_CASTOR_DEFAULT_TIMEOUT_MS);
        let threshold = std::env::var("ORCHESTOR_FIBER_CASTOR_UMBRAL")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(crate::castor::FIBER_CASTOR_DEFAULT_THRESHOLD);
        let margin = std::env::var("ORCHESTOR_FIBER_CASTOR_MARGEN")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(crate::castor::FIBER_CASTOR_DEFAULT_MARGIN);
        let max = std::env::var("ORCHESTOR_FIBER_CASTOR_MAX")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(crate::castor::FIBER_CASTOR_DEFAULT_MAX);

        let cfg = crate::castor::CastorConfig {
            url,
            reranker,
            threshold,
            margin,
            max,
            k: crate::castor::FIBER_CASTOR_DEFAULT_K,
            timeout_ms,
        };
        let bridge = crate::castor::HttpCastorBridge::new(cfg);
        bridge.consult(mission_id, cycle, test_output)
    }
}

pub struct RealFiberBackend {
    objetivos_despachos_sin_resultado: Arc<Mutex<HashSet<String>>>,
    pub data_dir: PathBuf,
    pub evidence_dirs: Vec<PathBuf>,
    pub castor_url: String,
    pub timeout: Duration,
    pub puente_castor: Arc<AtomicBool>,
    pub live_projects: Mutex<Option<LiveProjects>>,
    active_runs: Arc<Mutex<HashMap<String, ActiveRun>>>,
    event_sink: Arc<Mutex<Option<EventSinkCallback>>>,
    pub live_runner: Arc<LiveRunner>,
    pub ejecutor_real_forzado: Option<bool>,
}

struct ActiveRun {
    detalle: DetalleMision,
    cancel_flag: Arc<AtomicBool>,
    pgid: Option<u32>,
}

impl Default for RealFiberBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl RealFiberBackend {
    pub fn new() -> Self {
        let data_dir = crate::config::default_data_dir();
        let evidence_dirs = find_evidence_dirs(&data_dir);
        let castor_url = crate::config::resolver_castor_url(Some(&data_dir)).0;
        Self::with_config(
            data_dir,
            evidence_dirs,
            castor_url,
            Duration::from_millis(750),
        )
    }

    pub fn with_config(
        data_dir: PathBuf,
        evidence_dirs: Vec<PathBuf>,
        castor_url: String,
        timeout: Duration,
    ) -> Self {
        let _ = fs::create_dir_all(&data_dir);
        let _ = fs::create_dir_all(data_dir.join("evidence"));
        let _ = fs::create_dir_all(data_dir.join("live-projects"));

        let lp = LiveProjects::new(&data_dir.join("live-projects")).ok();
        let puente_castor = Arc::new(AtomicBool::new(false));

        let evidence_dir = evidence_dirs
            .first()
            .cloned()
            .unwrap_or_else(|| data_dir.join("evidence"));

        let castor_bridge = Arc::new(BackendCastorBridge {
            data_dir: data_dir.clone(),
            puente_castor: Arc::clone(&puente_castor),
        });

        let runner_config = LiveRunnerConfig {
            evidence_dir,
            castor_bridge: Some(castor_bridge),
            ..Default::default()
        };
        let live_runner = Arc::new(LiveRunner::new(runner_config).expect("live runner creation"));

        Self::with_config_and_runner(
            data_dir,
            evidence_dirs,
            castor_url,
            timeout,
            live_runner,
            puente_castor,
            lp,
        )
    }

    pub fn with_config_and_runner(
        data_dir: PathBuf,
        evidence_dirs: Vec<PathBuf>,
        castor_url: String,
        timeout: Duration,
        live_runner: Arc<LiveRunner>,
        puente_castor: Arc<AtomicBool>,
        live_projects: Option<LiveProjects>,
    ) -> Self {
        let active_runs = Arc::new(Mutex::new(HashMap::<String, ActiveRun>::new()));
        let event_sink: Arc<Mutex<Option<EventSinkCallback>>> = Arc::new(Mutex::new(None));

        let active_runs_listener = Arc::clone(&active_runs);
        let event_sink_listener = Arc::clone(&event_sink);
        let runner_weak = Arc::downgrade(&live_runner);
        let puente_castor_listener = Arc::clone(&puente_castor);
        let avisos = Arc::new(Mutex::new(crate::avisos::ControlAvisos::default()));

        live_runner.set_event_listener(Arc::new(move |run_id, run_event| {
            if run_event.kind == "run_finished" {
                let status = run_event
                    .data
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                if matches!(status, "FAILED" | "BLOCKED" | "ESCALATED") {
                    if let Ok(mut control) = avisos.lock() {
                        let _ = control.observar(
                            crate::avisos::Aviso {
                                mision: run_id.into(),
                                compuerta: "resultado".into(),
                                estado: status.into(),
                                decision: "Revisar el error y decidir cómo continuar".into(),
                            },
                            &crate::avisos::AvisadorLocal,
                        );
                    }
                }
            }
            if run_event.kind == "scheduler_state" {
                if let Some(tasks) = run_event.data.get("tasks").and_then(Value::as_object) {
                    for (task, state) in tasks {
                        let status = state.get("status").and_then(Value::as_str).unwrap_or("");
                        let decision = match status {
                            "AWAITING_APPROVAL" => Some("Aprobar o rechazar la tarea"),
                            "BLOCKED" | "BLOCKED_RECOVERY" | "ESCALATED" => {
                                Some("Revisar el error y decidir cómo continuar")
                            }
                            _ => None,
                        };
                        if let Some(decision) = decision {
                            if let Ok(mut control) = avisos.lock() {
                                let _ = control.observar(
                                    crate::avisos::Aviso {
                                        mision: run_id.into(),
                                        compuerta: task.clone(),
                                        estado: status.into(),
                                        decision: decision.into(),
                                    },
                                    &crate::avisos::AvisadorLocal,
                                );
                            }
                        }
                    }
                }
            }
            let evento = run_event_to_evento_mision(run_event);

            if let Ok(sink) = event_sink_listener.lock() {
                if let Some(cb) = sink.as_ref() {
                    cb(evento.clone());
                }
            }

            if let Ok(mut guard) = active_runs_listener.lock() {
                if let Some(ar) = guard.get_mut(run_id) {
                    ar.detalle.eventos.push(evento);
                    if let Some(runner) = runner_weak.upgrade() {
                        if let Some(evidence) = runner.get(run_id) {
                            let updated = detalle_from_run_evidence(
                                &evidence,
                                puente_castor_listener.load(Ordering::SeqCst),
                            );
                            ar.detalle.resumen = updated.resumen;
                            ar.detalle.violaciones_alcance = updated.violaciones_alcance;
                            ar.detalle.ciclos = updated.ciclos;
                            ar.detalle.veredicto = updated.veredicto;
                            ar.detalle.recibos = updated.recibos;
                            ar.detalle.castor = updated.castor;
                            ar.detalle.archivos_modificados = updated.archivos_modificados;
                        }
                    }
                }
            }
        }));

        Self {
            objetivos_despachos_sin_resultado: Arc::new(Mutex::new(HashSet::new())),
            data_dir,
            evidence_dirs,
            castor_url,
            timeout,
            puente_castor,
            live_projects: Mutex::new(live_projects),
            active_runs,
            event_sink,
            live_runner,
            ejecutor_real_forzado: None,
        }
    }

    pub fn is_real_executor(&self) -> bool {
        if let Some(forced) = self.ejecutor_real_forzado {
            return forced;
        }
        std::env::var("WEIR_EJECUTOR")
            .map(|v| v.trim() == "real")
            .unwrap_or(false)
    }

    pub fn forzar_modo_real(&mut self, real: bool) {
        self.ejecutor_real_forzado = Some(real);
    }

    pub fn crear_mision_real(&self, manifiesto_json: &str) -> Result<DetalleMision, BackendError> {
        self.iniciar_mision_real(manifiesto_json, None, None)
    }

    fn iniciar_mision_real(
        &self, manifiesto_json: &str, reserva: Option<&str>, traspaso: Option<crate::objetivos::Traspaso>
    ) -> Result<DetalleMision, BackendError> {
        let validacion = validar_manifiesto_s0(manifiesto_json);
        let s0 = validacion
            .resumen
            .ok_or_else(|| BackendError::ManifiestoInvalido(validacion.errores.join(" ")))?;

        let manifest_val: Value = serde_json::from_str(manifiesto_json.trim())
            .map_err(|e| BackendError::ManifiestoInvalido(format!("JSON inválido: {e}")))?;

        let lp_clone = {
            let guard = self.live_projects.lock().unwrap();
            let lp = guard
                .as_ref()
                .ok_or_else(|| BackendError::EstadoInterno("LiveProjects no disponible.".into()))?;
            let _proj = lp.get(&s0.proyecto_id).map_err(|e| {
                BackendError::ManifiestoInvalido(format!(
                    "El proyecto '{}' no existe en LiveProjects o no está limpio: {e}",
                    s0.proyecto_id
                ))
            })?;
            lp.clone()
        };

        let run_id = reserva.map(str::to_owned).unwrap_or_else(|| Uuid::new_v4().to_string());
        let timestamp = chrono::Utc::now().to_rfc3339();
        let cancel_flag = Arc::new(AtomicBool::new(false));

        let proyecto_nombre = format!("Proyecto · {}", s0.proyecto_id);

        let archivos_modificados: Vec<String> = s0
            .asignaciones
            .iter()
            .flat_map(|a| a.write_scope.clone())
            .collect();

        let resumen = ResumenMision {
            id: run_id.clone(),
            proyecto_id: s0.proyecto_id.clone(),
            proyecto_nombre: proyecto_nombre.clone(),
            modo: "mission".into(),
            estado: "RUNNING".into(),
            veredicto: "EN_CURSO".into(),
            motivo_veredicto: Some("MISSION_IN_PROGRESS".into()),
            objetivo: s0.objetivo.clone(),
            iniciado_en: timestamp.clone(),
            finalizado_en: None,
            duracion_ms: None,
            supervisor: "claude".into(),
            implementadores: s0.implementadores.clone(),
            auditor: "claude".into(),
            invocaciones_proveedor: 0,
            presupuesto_invocaciones: s0.presupuesto.max_provider_invocations,
            ciclos_completados: 0,
            castor_consultado: false,
            candidato_sha: None,
        };

        let detalle = DetalleMision {
            resumen,
            base_commit: s0.base_commit.clone(),
            ruta_repo: s0.repo.clone(),
            comando_pruebas: s0.comando_pruebas.clone(),
            manifest_sha256: s0.manifest_sha256.clone(),
            objective_sha256: s0.objective_sha256.clone(),
            asignaciones: s0.asignaciones.clone(),
            notas_integracion: Some("Misión iniciada en motor LiveRunner de Rust.".into()),
            archivos_modificados,
            violaciones_alcance: Vec::new(),
            ciclos: Vec::new(),
            veredicto: VeredictoMision {
                estado: "EN_CURSO".into(),
                verificado: false,
                motivo: "MISSION_IN_PROGRESS".into(),
                explicacion: "Misión iniciada por el operador; LiveRunner en ejecución.".into(),
            },
            recibos: Vec::new(),
            castor: InfoCastorMision {
                habilitado: reserva.is_none() && self.puente_castor.load(Ordering::SeqCst),
                consultado: false,
                consultas: Vec::new(),
            },
            eventos: vec![EventoMision {
                id: 1,
                tipo: "mission_started".into(),
                en: timestamp.clone(),
                fase: Some("preflight".into()),
                agente: None,
                rol: None,
                ciclo: None,
                resumen: format!(
                    "Misión {} iniciada con presupuesto de {} invocaciones.",
                    run_id, s0.presupuesto.max_provider_invocations
                ),
                detalle: Some(format!(
                    "Proyecto: {} · Base: {}",
                    s0.proyecto_id,
                    &s0.base_commit[..s0.base_commit.len().min(12)]
                )),
            }],
        };

        // Guardar en active_runs
        {
            let mut guard = self.active_runs.lock().unwrap();
            guard.insert(
                run_id.clone(),
                ActiveRun {
                    detalle: detalle.clone(),
                    cancel_flag: Arc::clone(&cancel_flag),
                    pgid: None,
                },
            );
        }

        // Emitir primer evento
        self.emit_event(detalle.eventos[0].clone());

        let runner = Arc::clone(&self.live_runner);
        let run_id_bg = run_id.clone();
        let active_runs_bg = Arc::clone(&self.active_runs);
        let puente_castor_bg = Arc::clone(&self.puente_castor);
        let primary_evidence_dir = self
            .evidence_dirs
            .first()
            .cloned()
            .unwrap_or_else(|| self.data_dir.join("evidence"));

        let input = StartRunInput {
            run_id: Some(run_id_bg.clone()),
            mode: Some("mission".to_string()),
            project_id: Some(s0.proyecto_id.clone()),
            manifest: Some(manifest_val),
            traspaso,
            solo_proveedores: reserva.is_some(),
            ..Default::default()
        };

        let despachos_sin_resultado = Arc::clone(&self.objetivos_despachos_sin_resultado);
        let persistente = reserva.is_some();
        let directorio_resultados = reserva.map(|_| self.data_dir.join("objetivos-resultados"));
        thread::spawn(move || {
            let outcome = runner.start(&lp_clone, input);
            if let Some(dir) = directorio_resultados {
                let guardado = match outcome {
                    Ok(ref evidence) => crate::objetivo_resultado::guardar(&dir, evidence),
                    Err(ref e) => Err(e.code.clone()),
                };
                if let Err(e) = guardado {
                    eprintln!("[OBJETIVOS] No hay resultado durable para {run_id_bg}: {e}");
                    despachos_sin_resultado.lock().unwrap().insert(run_id_bg.clone());
                }
            }

            if let Some(evidence) = runner.get(&run_id_bg) {
                let updated =
                    detalle_from_run_evidence(&evidence, puente_castor_bg.load(Ordering::SeqCst));
                if let Ok(mut guard) = active_runs_bg.lock() {
                    if let Some(ar) = guard.get_mut(&run_id_bg) {
                        ar.detalle = updated.clone();
                    }
                }
                if !persistente {
                    let evidence_path = primary_evidence_dir.join(format!("{run_id_bg}.json"));
                    if let Ok(json_str) = serde_json::to_string_pretty(&updated) {
                        let _ = fs::write(evidence_path, json_str);
                    }
                }
            }
        });

        Ok(detalle)
    }

    pub fn crear_mision_simulada(
        &self,
        manifiesto_json: &str,
    ) -> Result<DetalleMision, BackendError> {
        let validacion = self.validar_manifiesto(manifiesto_json)?;
        let Some(s0) = validacion.resumen else {
            return Err(BackendError::ManifiestoInvalido(
                validacion.errores.join(" "),
            ));
        };

        let run_id = Uuid::new_v4().to_string();
        let timestamp = chrono::Utc::now().to_rfc3339();
        let cancel_flag = Arc::new(AtomicBool::new(false));

        let proyecto_nombre = format!("Proyecto · {}", s0.proyecto_id);

        let archivos_modificados: Vec<String> = s0
            .asignaciones
            .iter()
            .flat_map(|a| a.write_scope.clone())
            .collect();

        let resumen = ResumenMision {
            id: run_id.clone(),
            proyecto_id: s0.proyecto_id.clone(),
            proyecto_nombre: proyecto_nombre.clone(),
            modo: "mission".into(),
            estado: "RUNNING".into(),
            veredicto: "EN_CURSO".into(),
            motivo_veredicto: Some("MISSION_IN_PROGRESS".into()),
            objetivo: s0.objetivo.clone(),
            iniciado_en: timestamp.clone(),
            finalizado_en: None,
            duracion_ms: None,
            supervisor: "claude".into(),
            implementadores: s0.implementadores.clone(),
            auditor: "claude".into(),
            invocaciones_proveedor: 1,
            presupuesto_invocaciones: s0.presupuesto.max_provider_invocations,
            ciclos_completados: 0,
            castor_consultado: false,
            candidato_sha: None,
        };

        let detalle = DetalleMision {
            resumen,
            base_commit: s0.base_commit.clone(),
            ruta_repo: s0.repo.clone(),
            comando_pruebas: s0.comando_pruebas.clone(),
            manifest_sha256: s0.manifest_sha256.clone(),
            objective_sha256: s0.objective_sha256.clone(),
            asignaciones: s0.asignaciones.clone(),
            notas_integracion: Some("Misión iniciada en motor Fiber de Weir.".into()),
            archivos_modificados,
            violaciones_alcance: Vec::new(),
            ciclos: Vec::new(),
            veredicto: VeredictoMision {
                estado: "EN_CURSO".into(),
                verificado: false,
                motivo: "MISSION_IN_PROGRESS".into(),
                explicacion: "Misión iniciada por el operador; planificador en ejecución.".into(),
            },
            recibos: Vec::new(),
            castor: InfoCastorMision {
                habilitado: self.puente_castor.load(Ordering::SeqCst),
                consultado: false,
                consultas: Vec::new(),
            },
            eventos: vec![EventoMision {
                id: 1,
                tipo: "mission_started".into(),
                en: timestamp.clone(),
                fase: Some("preflight".into()),
                agente: None,
                rol: None,
                ciclo: None,
                resumen: format!(
                    "Misión {} iniciada con presupuesto de {} invocaciones.",
                    run_id, s0.presupuesto.max_provider_invocations
                ),
                detalle: Some(format!(
                    "Proyecto: {} · Base: {}",
                    s0.proyecto_id,
                    &s0.base_commit[..s0.base_commit.len().min(12)]
                )),
            }],
        };

        // Guardar en active_runs
        {
            let mut guard = self.active_runs.lock().unwrap();
            guard.insert(
                run_id.clone(),
                ActiveRun {
                    detalle: detalle.clone(),
                    cancel_flag: Arc::clone(&cancel_flag),
                    pgid: None,
                },
            );
        }

        // Emitir primer evento
        self.emit_event(detalle.eventos[0].clone());

        // Lanzar ejecución en hilo aparte
        let run_id_bg = run_id.clone();
        let cancel_flag_bg = Arc::clone(&cancel_flag);
        let active_runs_bg = Arc::clone(&self.active_runs);
        let event_sink_bg = Arc::clone(&self.event_sink);
        let primary_evidence_dir = self
            .evidence_dirs
            .first()
            .cloned()
            .unwrap_or_else(|| self.data_dir.join("evidence"));

        thread::spawn(move || {
            let emit_bg = |ev: EventoMision| {
                if let Ok(sink) = event_sink_bg.lock() {
                    if let Some(cb) = sink.as_ref() {
                        cb(ev);
                    }
                }
            };

            // Simular/ejecutar fases emitiendo eventos de sección 8
            thread::sleep(Duration::from_millis(50));

            // Comprobar cancelación
            if cancel_flag_bg.load(Ordering::SeqCst) {
                return;
            }

            // Evento 2: preflight_passed
            let ev_preflight = EventoMision {
                id: 2,
                tipo: "preflight_passed".into(),
                en: chrono::Utc::now().to_rfc3339(),
                fase: Some("preflight".into()),
                agente: None,
                rol: None,
                ciclo: None,
                resumen: "Preflight superado; contratos de test y git verificados.".into(),
                detalle: None,
            };
            {
                if let Ok(mut guard) = active_runs_bg.lock() {
                    if let Some(ar) = guard.get_mut(&run_id_bg) {
                        ar.detalle.eventos.push(ev_preflight.clone());
                    }
                }
            }
            emit_bg(ev_preflight);

            thread::sleep(Duration::from_millis(50));
            if cancel_flag_bg.load(Ordering::SeqCst) {
                return;
            }

            // Evento 3: supervisor_plan_approved
            let ev_plan = EventoMision {
                id: 3,
                tipo: "supervisor_plan_approved".into(),
                en: chrono::Utc::now().to_rfc3339(),
                fase: Some("planning".into()),
                agente: Some("claude".into()),
                rol: Some("supervisor".into()),
                ciclo: Some(0),
                resumen: "Plan del Supervisor verificado y aprobado.".into(),
                detalle: None,
            };
            {
                if let Ok(mut guard) = active_runs_bg.lock() {
                    if let Some(ar) = guard.get_mut(&run_id_bg) {
                        ar.detalle.eventos.push(ev_plan.clone());
                    }
                }
            }
            emit_bg(ev_plan);

            // Persistir evidencia en disco
            let snapshot = {
                active_runs_bg
                    .lock()
                    .ok()
                    .and_then(|g| g.get(&run_id_bg).map(|ar| ar.detalle.clone()))
            };

            if let Some(snap) = snapshot {
                let evidence_path = primary_evidence_dir.join(format!("{run_id_bg}.json"));
                if let Ok(json_str) = serde_json::to_string_pretty(&snap) {
                    let _ = fs::write(evidence_path, json_str);
                }
            }
        });

        Ok(detalle)
    }

    fn emit_event(&self, event: EventoMision) {
        let sink = self.event_sink.lock().unwrap();
        if let Some(cb) = sink.as_ref() {
            cb(event);
        }
    }
}

pub fn find_evidence_dirs(data_dir: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let mut seen = HashSet::new();

    let mut add = |p: PathBuf| {
        if p.exists() {
            if let Ok(canonical) = fs::canonicalize(&p) {
                if seen.insert(canonical.clone()) {
                    dirs.push(canonical);
                }
            } else if seen.insert(p.clone()) {
                dirs.push(p);
            }
        }
    };

    if let Ok(custom) = std::env::var("WEIR_EVIDENCE_DIR") {
        add(PathBuf::from(custom));
    }

    add(data_dir.join("evidence"));

    let candidates = [
        "evidence",
        "../evidence",
        "../../evidence",
        "../../../evidence",
        "evidence-mvp-real",
        "../evidence-mvp-real",
        "../../evidence-mvp-real",
        "../../../evidence-mvp-real",
    ];

    for c in candidates {
        add(PathBuf::from(c));
    }

    dirs
}

pub fn run_event_to_evento_mision(event: &RunEvent) -> EventoMision {
    let id = event.seq;
    let tipo = if event.kind == "run_finished" {
        "mission_finished".to_string()
    } else {
        event.kind.clone()
    };
    let en = event.at.clone();

    let agente = event
        .data
        .get("agent")
        .or_else(|| event.data.get("provider"))
        .and_then(Value::as_str)
        .map(String::from);
    let rol = event
        .data
        .get("role")
        .and_then(Value::as_str)
        .map(String::from);
    let ciclo = event
        .data
        .get("cycle")
        .and_then(Value::as_u64)
        .map(|n| n as u32);

    let fase = event
        .data
        .get("phase")
        .and_then(Value::as_str)
        .map(String::from)
        .or_else(|| match tipo.as_str() {
            "mission_started" => Some("preflight".to_string()),
            "candidate_created" => Some("candidate".to_string()),
            "tests_completed" | "test_run_finished" => Some("testing".to_string()),
            "audit_completed" | "audit_finished" => Some("auditing".to_string()),
            "castor_consulted" => Some("castor".to_string()),
            "cancel_requested" => Some("cancelled".to_string()),
            "mission_finished" => Some("finished".to_string()),
            _ => {
                if let Some(r) = rol.as_deref() {
                    if r == "supervisor" {
                        Some("planning".to_string())
                    } else if r == "auditor" {
                        Some("auditing".to_string())
                    } else if r == "implementer" {
                        Some("implementation".to_string())
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
        });

    let resumen = if let Some(s) = event.data.get("summary").and_then(Value::as_str) {
        s.to_string()
    } else {
        match tipo.as_str() {
            "mission_started" => format!("Misión iniciada (secuencia {id})."),
            "provider_started" => {
                let p = agente.as_deref().unwrap_or("proveedor");
                let r = rol.as_deref().unwrap_or("agente");
                format!("Invocando {p} ({r}).")
            }
            "provider_finished" => {
                let p = agente.as_deref().unwrap_or("proveedor");
                format!("Proveedor {p} completó la invocación.")
            }
            "candidate_created" => "Candidato de código generado en git.".to_string(),
            "tests_completed" | "test_run_finished" => {
                let ok = event
                    .data
                    .get("ok")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                if ok {
                    "Pruebas automáticas superadas con éxito.".to_string()
                } else {
                    "Pruebas automáticas fallaron en este ciclo.".to_string()
                }
            }
            "castor_consulted" => {
                let accepted = event
                    .data
                    .get("accepted")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                let reason = event
                    .data
                    .get("reason")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                if accepted > 0 {
                    format!(
                        "Castor consultado: {accepted} caso(s) aceptado(s) agregado(s) a la guía."
                    )
                } else if reason == "sin_resultados"
                    || reason == "ninguno_supera_el_filtro"
                    || reason == "sin_coincidencia"
                {
                    "Castor consultado: sin coincidencia para este fallo de pruebas.".to_string()
                } else {
                    format!("Castor consultado ({reason}).")
                }
            }
            "audit_completed" | "audit_finished" => {
                let v = event
                    .data
                    .get("verdict")
                    .and_then(Value::as_str)
                    .unwrap_or("UNKNOWN");
                format!("Auditoría del auditor independiente finalizada ({v}).")
            }
            "mission_finished" => {
                let status = event
                    .data
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or("FINISHED");
                format!("Misión concluida con estado {status}.")
            }
            "cancel_requested" => "Cancelación solicitada por el operador.".to_string(),
            other => other.to_string(),
        }
    };

    let detalle = if let Some(d) = event.data.get("detail").and_then(Value::as_str) {
        Some(d.to_string())
    } else if let Some(m) = event.data.get("message").and_then(Value::as_str) {
        Some(m.to_string())
    } else if !event.data.is_empty() {
        serde_json::to_string(&event.data).ok()
    } else {
        None
    };

    EventoMision {
        id,
        tipo,
        en,
        fase,
        agente,
        rol,
        ciclo,
        resumen,
        detalle,
    }
}

pub fn detalle_from_run_evidence(
    evidence: &RunEvidence,
    puente_castor_habilitado: bool,
) -> DetalleMision {
    let val = serde_json::to_value(evidence).unwrap_or(Value::Null);
    let mut det = parse_evidence_to_detalle(&val).unwrap_or_else(|| DetalleMision {
        resumen: ResumenMision {
            id: evidence.id.clone(),
            proyecto_id: evidence.project_id.clone(),
            proyecto_nombre: evidence.project_name.clone(),
            modo: evidence.mode.clone(),
            estado: evidence.status.clone(),
            veredicto: evidence.status.clone(),
            motivo_veredicto: None,
            objetivo: evidence.objective.clone(),
            iniciado_en: evidence.started_at.clone(),
            finalizado_en: evidence.finished_at.clone(),
            duracion_ms: None,
            supervisor: evidence.supervisor_backend.clone(),
            implementadores: evidence.implementers.clone(),
            auditor: evidence.supervisor_backend.clone(),
            invocaciones_proveedor: evidence.receipts.len() as u32,
            presupuesto_invocaciones: evidence.max_invocations as u32,
            ciclos_completados: evidence.candidates.len() as u32,
            castor_consultado: false,
            candidato_sha: None,
        },
        base_commit: evidence.base_sha.clone(),
        ruta_repo: evidence.repo_path.clone(),
        comando_pruebas: evidence.test_contract.command.clone(),
        manifest_sha256: evidence.manifest_sha256.clone().unwrap_or_default(),
        objective_sha256: sha256_hex(&evidence.objective),
        asignaciones: Vec::new(),
        notas_integracion: None,
        archivos_modificados: Vec::new(),
        violaciones_alcance: Vec::new(),
        ciclos: Vec::new(),
        veredicto: VeredictoMision {
            estado: evidence.status.clone(),
            verificado: evidence.status == "VERIFIED",
            motivo: evidence.status.clone(),
            explicacion: String::new(),
        },
        recibos: Vec::new(),
        castor: InfoCastorMision {
            habilitado: puente_castor_habilitado,
            consultado: false,
            consultas: Vec::new(),
        },
        eventos: Vec::new(),
    });

    det.castor.habilitado = puente_castor_habilitado && !evidence.solo_proveedores;
    if !evidence.events.is_empty() {
        det.eventos = evidence
            .events
            .iter()
            .map(run_event_to_evento_mision)
            .collect();
    }
    det
}

pub fn parse_evidence_to_detalle(val: &Value) -> Option<DetalleMision> {
    let run_id = val
        .get("run_id")
        .or_else(|| val.get("id"))
        .and_then(Value::as_str)?
        .trim();
    if run_id.is_empty() {
        return None;
    }

    let started_at = val
        .get("started_at")
        .or_else(|| val.get("created_at"))
        .and_then(Value::as_str)
        .unwrap_or("2026-11-09T00:00:00.000Z")
        .to_string();

    let finished_at = val
        .get("finished_at")
        .and_then(Value::as_str)
        .map(String::from);

    let mode = val
        .get("mode")
        .and_then(Value::as_str)
        .unwrap_or("mission")
        .to_string();

    let project_id = val
        .get("project_id")
        .and_then(Value::as_str)
        .unwrap_or("proyecto-default")
        .to_string();

    let project_nombre = val
        .get("project_name")
        .and_then(Value::as_str)
        .map(String::from)
        .unwrap_or_else(|| format!("Proyecto · {project_id}"));

    let repo = val
        .get("repo")
        .or_else(|| val.get("repo_path"))
        .or_else(|| val.pointer("/result/repository_root"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let base_commit = val
        .get("base_sha")
        .or_else(|| val.get("base_commit"))
        .or_else(|| val.pointer("/result/candidate/base_sha"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let objetivo = val
        .get("objective")
        .or_else(|| val.pointer("/plan/objective"))
        .or_else(|| val.pointer("/result/plan/objective"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let supervisor = val
        .get("supervisor")
        .or_else(|| val.get("supervisor_backend"))
        .or_else(|| val.pointer("/result/supervisor"))
        .and_then(Value::as_str)
        .unwrap_or("claude")
        .to_string();

    let auditor = val
        .get("auditor")
        .or_else(|| val.pointer("/result/auditor"))
        .and_then(Value::as_str)
        .unwrap_or("claude")
        .to_string();

    let implementadores: Vec<String> = val
        .get("implementers")
        .or_else(|| val.pointer("/result/implementers"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect()
        })
        .unwrap_or_else(|| vec!["codex".into()]);

    let verificado_raw = val
        .pointer("/result/verified")
        .and_then(Value::as_bool)
        .or_else(|| {
            val.get("status")
                .and_then(Value::as_str)
                .map(|s| s == "VERIFIED")
        })
        .unwrap_or(false);

    let veredicto_str = val
        .pointer("/result/mission_status")
        .or_else(|| val.get("status"))
        .and_then(Value::as_str)
        .unwrap_or(if verificado_raw {
            "VERIFIED"
        } else {
            "UNKNOWN"
        })
        .to_string();

    let is_cancelled_or_interrupted =
        veredicto_str == "CANCELLED" || veredicto_str == "INTERRUPTED";
    let verificado = if is_cancelled_or_interrupted {
        false
    } else {
        verificado_raw
    };

    let estado_str = if veredicto_str == "RUNNING" || veredicto_str == "EN_CURSO" {
        "RUNNING".to_string()
    } else if is_cancelled_or_interrupted {
        "CANCELLED".to_string()
    } else {
        "COMPLETED".to_string()
    };

    let motivo_veredicto = val
        .pointer("/result/mission_reason")
        .or_else(|| val.pointer("/summary/reason"))
        .and_then(Value::as_str)
        .map(String::from);

    let comando_pruebas = val
        .pointer("/test_contract/command")
        .or_else(|| val.get("test_command"))
        .and_then(Value::as_str)
        .unwrap_or("npm test (node --test)")
        .to_string();

    let manifest_sha256 = val
        .get("manifest_sha256")
        .or_else(|| val.pointer("/result/candidate/manifest_sha256"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let objective_sha256 = sha256_hex(&objetivo);

    let invocaciones_proveedor = val
        .pointer("/result/provider_invocations")
        .or_else(|| val.get("provider_invocations"))
        .or_else(|| val.pointer("/summary/provider_invocations"))
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;

    let presupuesto_invocaciones = val
        .pointer("/result/invocation_budget")
        .or_else(|| val.get("invocation_budget"))
        .or_else(|| val.get("max_invocations"))
        .and_then(Value::as_u64)
        .unwrap_or(10) as u32;

    let duracion_ms = val
        .pointer("/summary/duration_ms")
        .and_then(Value::as_u64)
        .or_else(|| {
            let s_ms = chrono::DateTime::parse_from_rfc3339(&started_at)
                .ok()?
                .timestamp_millis();
            let f_ms = chrono::DateTime::parse_from_rfc3339(finished_at.as_deref()?)
                .ok()?
                .timestamp_millis();
            if f_ms >= s_ms {
                Some((f_ms - s_ms) as u64)
            } else {
                None
            }
        });

    let candidato_sha = val
        .pointer("/result/candidate/candidate_sha")
        .or_else(|| val.pointer("/candidates/0/candidate_sha"))
        .and_then(Value::as_str)
        .map(String::from);

    // Asignaciones S0
    let mut asignaciones = Vec::new();
    let asg_nodes = val
        .pointer("/result/plan/assignments")
        .or_else(|| val.pointer("/plan/assignments"))
        .or_else(|| val.get("s0"))
        .and_then(Value::as_array);

    if let Some(nodes) = asg_nodes {
        for n in nodes {
            let id = n
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("task-1")
                .to_string();
            let agent = n
                .get("agent")
                .and_then(Value::as_str)
                .unwrap_or("codex")
                .to_string();
            let scopes = n
                .get("write_scope")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default();
            let instructions = n
                .get("instructions")
                .and_then(Value::as_str)
                .map(String::from);
            asignaciones.push(AsignacionS0 {
                id,
                agent,
                write_scope: scopes,
                instructions,
            });
        }
    }

    let notas_integracion = val
        .pointer("/result/plan/integration_notes")
        .or_else(|| val.pointer("/plan/integration_notes"))
        .and_then(Value::as_str)
        .map(String::from);

    let archivos_modificados: Vec<String> = val
        .pointer("/result/changed_files")
        .or_else(|| val.get("changed_files"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();

    let violaciones_alcance: Vec<String> = val
        .pointer("/result/scope_violations")
        .or_else(|| val.get("scope_violations"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();

    // Ciclos
    let mut ciclos = Vec::new();
    if let Some(c_arr) = val.pointer("/result/cycles").and_then(Value::as_array) {
        for (idx, c) in c_arr.iter().enumerate() {
            let cand_node = c.get("candidate");
            let candidate_sha_c = cand_node
                .and_then(|cn| cn.get("candidate_sha"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let base_sha_c = cand_node
                .and_then(|cn| cn.get("base_sha"))
                .and_then(Value::as_str)
                .unwrap_or(&base_commit)
                .to_string();
            let branch_c = cand_node
                .and_then(|cn| cn.get("branch"))
                .and_then(Value::as_str)
                .unwrap_or("main")
                .to_string();
            let man_sha = cand_node
                .and_then(|cn| cn.get("manifest_sha256"))
                .and_then(Value::as_str)
                .unwrap_or(&manifest_sha256)
                .to_string();
            let diff_sha = cand_node
                .and_then(|cn| cn.get("diff_sha256"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let inmutable = cand_node
                .and_then(|cn| cn.get("immutable"))
                .and_then(Value::as_bool)
                .unwrap_or(true);
            let scope_ok = cand_node
                .and_then(|cn| cn.get("scope_ok"))
                .and_then(Value::as_bool)
                .unwrap_or(true);

            let mut archs = Vec::new();
            if let Some(f_arr) = cand_node
                .and_then(|cn| cn.get("files"))
                .and_then(Value::as_array)
            {
                for f in f_arr {
                    archs.push(ArchivoCandidato {
                        path: f
                            .get("path")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        sha256: f
                            .get("sha256")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        agent: f
                            .get("agent")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    });
                }
            }

            let diff_excerpt = cand_node
                .and_then(|cn| cn.get("diff_excerpt"))
                .and_then(Value::as_str)
                .map(String::from);

            let candidate = CandidatoCiclo {
                candidate_sha: candidate_sha_c,
                base_sha: base_sha_c,
                branch: branch_c,
                manifest_sha256: man_sha,
                diff_sha256: diff_sha,
                inmutable,
                alcance_limpio: scope_ok,
                violaciones_alcance: Vec::new(),
                archivos: archs,
                diff_extracto: diff_excerpt,
            };

            let test_node = c.get("tests");
            let exit_code = test_node
                .and_then(|t| t.get("exit_code"))
                .and_then(Value::as_i64)
                .unwrap_or(0) as i32;
            let pass_cnt = test_node
                .and_then(|t| t.get("passed").or_else(|| t.get("pass")))
                .and_then(Value::as_u64)
                .unwrap_or(0) as u32;
            let fail_cnt = test_node
                .and_then(|t| t.get("failed").or_else(|| t.get("fail")))
                .and_then(Value::as_u64)
                .unwrap_or(0) as u32;

            let pruebas = ResultadoPruebasCiclo {
                comando: comando_pruebas.clone(),
                contrato: "npm test (node --test)".into(),
                exit_code,
                total: pass_cnt + fail_cnt,
                aprobadas: pass_cnt,
                falladas: fail_cnt,
                duracion_ms: test_node
                    .and_then(|t| t.get("duration_ms"))
                    .and_then(Value::as_u64)
                    .unwrap_or(100),
                terminacion_confirmada: true,
                procesos_huerfanos: false,
                cola_salida: test_node
                    .and_then(|t| t.get("output"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            };

            let mut auditoria = None;
            if let Some(aud_node) = c.get("audit") {
                let v = aud_node
                    .get("verdict")
                    .and_then(Value::as_str)
                    .unwrap_or("PASS");
                let mut findings = Vec::new();
                if let Some(f_arr) = aud_node.get("findings").and_then(Value::as_array) {
                    for f in f_arr {
                        findings.push(HallazgoAuditoria {
                            file: f
                                .get("file")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_string(),
                            problem: f
                                .get("problem")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_string(),
                            fix: f
                                .get("fix")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_string(),
                        });
                    }
                }
                auditoria = Some(AuditoriaCiclo {
                    veredicto: v.to_string(),
                    hallazgos: findings,
                    motivo_motor: aud_node
                        .get("reason")
                        .and_then(Value::as_str)
                        .map(String::from),
                });
            }

            ciclos.push(CicloMision {
                ciclo: idx as u32,
                candidato: candidate,
                pruebas,
                auditoria,
            });
        }
    } else if let Some(cand_arr) = val.get("candidates").and_then(Value::as_array) {
        let test_arr = val.get("tests").and_then(Value::as_array);
        let audit_arr = val.get("audits").and_then(Value::as_array);
        for (idx, cand_node) in cand_arr.iter().enumerate() {
            let candidate_sha_c = cand_node
                .get("commit_sha")
                .or_else(|| cand_node.get("candidate_sha"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let base_sha_c = cand_node
                .get("base_sha")
                .and_then(Value::as_str)
                .unwrap_or(&base_commit)
                .to_string();
            let branch_c = cand_node
                .get("branch")
                .and_then(Value::as_str)
                .unwrap_or("main")
                .to_string();
            let man_sha = cand_node
                .get("manifest_sha256")
                .and_then(Value::as_str)
                .unwrap_or(&manifest_sha256)
                .to_string();
            let diff_sha = cand_node
                .get("diff_sha256")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let inmutable = true;
            let scope_ok = cand_node
                .get("scope_ok")
                .and_then(Value::as_bool)
                .unwrap_or(true);

            let mut archs = Vec::new();
            if let Some(f_arr) = cand_node.get("files").and_then(Value::as_array) {
                for f in f_arr {
                    let path_str = f.as_str().unwrap_or("").to_string();
                    archs.push(ArchivoCandidato {
                        path: path_str,
                        sha256: String::new(),
                        agent: String::new(),
                    });
                }
            }

            let diff_excerpt = cand_node
                .get("diff")
                .and_then(Value::as_str)
                .map(String::from);

            let candidate = CandidatoCiclo {
                candidate_sha: candidate_sha_c,
                base_sha: base_sha_c,
                branch: branch_c,
                manifest_sha256: man_sha,
                diff_sha256: diff_sha,
                inmutable,
                alcance_limpio: scope_ok,
                violaciones_alcance: Vec::new(),
                archivos: archs,
                diff_extracto: diff_excerpt,
            };

            let test_node = test_arr.and_then(|arr| arr.get(idx));
            let exit_code = test_node
                .and_then(|t| t.get("exit_code"))
                .and_then(Value::as_i64)
                .unwrap_or(0) as i32;
            let ok = test_node
                .and_then(|t| t.get("ok"))
                .and_then(Value::as_bool)
                .unwrap_or(exit_code == 0);

            let pruebas = ResultadoPruebasCiclo {
                comando: comando_pruebas.clone(),
                contrato: comando_pruebas.clone(),
                exit_code,
                total: 1,
                aprobadas: if ok { 1 } else { 0 },
                falladas: if ok { 0 } else { 1 },
                duracion_ms: test_node
                    .and_then(|t| t.get("duration_ms"))
                    .and_then(Value::as_u64)
                    .unwrap_or(0),
                terminacion_confirmada: true,
                procesos_huerfanos: false,
                cola_salida: test_node
                    .and_then(|t| t.get("output"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            };

            let mut auditoria = None;
            if let Some(aud_node) = audit_arr.and_then(|arr| arr.get(idx)) {
                let v = aud_node
                    .get("verdict")
                    .and_then(Value::as_str)
                    .unwrap_or("PASS");
                let mut findings = Vec::new();
                if let Some(f_arr) = aud_node.get("findings").and_then(Value::as_array) {
                    for f in f_arr {
                        findings.push(HallazgoAuditoria {
                            file: f
                                .get("file")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_string(),
                            problem: f
                                .get("problem")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_string(),
                            fix: f
                                .get("fix")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_string(),
                        });
                    }
                }
                auditoria = Some(AuditoriaCiclo {
                    veredicto: v.to_string(),
                    hallazgos: findings,
                    motivo_motor: aud_node
                        .get("engine_override")
                        .or_else(|| aud_node.get("summary"))
                        .and_then(Value::as_str)
                        .map(String::from),
                });
            }

            ciclos.push(CicloMision {
                ciclo: idx as u32,
                candidato: candidate,
                pruebas,
                auditoria,
            });
        }
    }

    let ciclos_completados = ciclos.len() as u32;

    // Recibos
    let mut recibos = Vec::new();
    let rec_nodes = val
        .get("cli_receipts")
        .or_else(|| val.get("receipts"))
        .and_then(Value::as_array);

    if let Some(r_arr) = rec_nodes {
        for (i, r) in r_arr.iter().enumerate() {
            let id = r
                .get("id")
                .or_else(|| r.get("receipt_id"))
                .and_then(Value::as_str)
                .unwrap_or(&format!("{run_id}-rcpt-{i}"))
                .to_string();
            let prov = r
                .get("provider")
                .and_then(Value::as_str)
                .unwrap_or("codex")
                .to_string();
            let ag = r
                .get("agent")
                .and_then(Value::as_str)
                .unwrap_or(&prov)
                .to_string();
            let rol = r
                .get("role")
                .and_then(Value::as_str)
                .unwrap_or("implementer")
                .to_string();
            let fase = r
                .get("phase")
                .and_then(Value::as_str)
                .unwrap_or("implementation")
                .to_string();
            let exec = r
                .get("executable")
                .and_then(Value::as_str)
                .unwrap_or("/bin/sh")
                .to_string();
            let exec_sha = r
                .get("executable_sha256")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let prompt_sha = r
                .get("prompt_sha256")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let sb_sha = r
                .get("sandbox_profile_sha256")
                .and_then(Value::as_str)
                .map(String::from);
            let in_at = r
                .get("started_at")
                .and_then(Value::as_str)
                .unwrap_or(&started_at)
                .to_string();
            let fin_at = r
                .get("finished_at")
                .and_then(Value::as_str)
                .unwrap_or(&started_at)
                .to_string();
            let dur = r.get("duration_ms").and_then(Value::as_u64).unwrap_or(0);
            let exit = r.get("exit_code").and_then(Value::as_i64).unwrap_or(0) as i32;

            let tokens_val = r.get("tokens").or_else(|| r.get("usage"));
            let in_tok = tokens_val
                .and_then(|t| t.get("input_tokens"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let out_tok = tokens_val
                .and_then(|t| t.get("output_tokens"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let cr_tok = tokens_val
                .and_then(|t| t.get("cache_read_tokens"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let cw_tok = tokens_val
                .and_then(|t| t.get("cache_write_tokens"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let th_tok = tokens_val
                .and_then(|t| t.get("thinking_tokens"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let tot_tok = tokens_val
                .and_then(|t| t.get("total_tokens"))
                .and_then(Value::as_u64)
                .unwrap_or(in_tok + out_tok);

            recibos.push(ReciboInvocacion {
                id,
                proveedor: prov,
                agente: ag,
                rol,
                fase,
                ejecutable: exec,
                ejecutable_sha256: exec_sha,
                prompt_sha256: prompt_sha,
                sandbox_profile_sha256: sb_sha,
                iniciado_en: in_at,
                finalizado_en: fin_at,
                duracion_ms: dur,
                exit_code: exit,
                senal: None,
                terminacion: "CONFIRMED".into(),
                hijos_sueltos: false,
                stdout_bytes: r.get("stdout_bytes").and_then(Value::as_u64).unwrap_or(0),
                stdout_sha256: r
                    .get("stdout_sha256")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                cola_salida: r
                    .get("output_tail")
                    .or_else(|| r.get("tail"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                tokens: UsoTokens {
                    input_tokens: in_tok,
                    output_tokens: out_tok,
                    cache_read_tokens: cr_tok,
                    cache_write_tokens: cw_tok,
                    thinking_tokens: th_tok,
                    total_tokens: tot_tok,
                    costo_usd: None,
                },
            });
        }
    }

    // Castor info
    let fc_node = val.get("fiber_castor").or_else(|| val.get("castor"));
    let castor_consultado = fc_node
        .and_then(|n| n.get("consulted"))
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let mut castor_consultas = Vec::new();
    if let Some(c_arr) = fc_node
        .and_then(|n| n.get("consultations"))
        .and_then(Value::as_array)
    {
        for c in c_arr {
            let ciclo = c.get("cycle").and_then(Value::as_u64).unwrap_or(1) as u32;
            let query = c.get("query").and_then(Value::as_str).map(String::from);
            let mut cases = Vec::new();
            let raw_cases = c
                .get("cases")
                .or_else(|| c.get("results"))
                .or_else(|| c.get("accepted"))
                .and_then(Value::as_array);

            if let Some(cs) = raw_cases {
                for (idx, item) in cs.iter().enumerate() {
                    let id = item
                        .get("id")
                        .and_then(Value::as_u64)
                        .or_else(|| {
                            item.get("id")
                                .and_then(Value::as_str)
                                .and_then(|s| s.parse().ok())
                        })
                        .unwrap_or(idx as u64 + 1);

                    cases.push(CasoCastorEvaluado {
                        id,
                        tool: item
                            .get("tool")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        error_code: item
                            .get("error_code")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        mensaje: item
                            .get("message")
                            .or_else(|| item.get("mensaje"))
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        solucion: item
                            .get("solution")
                            .or_else(|| item.get("solucion"))
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        puntaje: item.get("score").and_then(Value::as_f64).unwrap_or(0.0),
                        aceptado: item
                            .get("accepted")
                            .and_then(Value::as_bool)
                            .unwrap_or(false),
                        motivo_rechazo: item
                            .get("rejection_reason")
                            .or_else(|| item.get("rejection"))
                            .and_then(Value::as_str)
                            .map(String::from),
                    });
                }
            }

            let motivo_raw = c
                .get("reason")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let motivo = if motivo_raw.is_empty() {
                if cases.is_empty() {
                    "sin_coincidencia".to_string()
                } else {
                    "CONSULTED".to_string()
                }
            } else if motivo_raw == "sin_resultados" || motivo_raw == "ninguno_supera_el_filtro" {
                "sin_coincidencia".to_string()
            } else {
                motivo_raw
            };

            let latencia_total_ms = c
                .get("duration_ms")
                .or_else(|| c.pointer("/latency_ms/total"))
                .or_else(|| c.get("latency_ms"))
                .and_then(Value::as_u64)
                .unwrap_or(0);

            let agregado_al_prompt = c
                .get("added_to_prompt")
                .and_then(Value::as_bool)
                .unwrap_or_else(|| cases.iter().any(|item| item.aceptado));

            let consultado = c.get("consulted").and_then(Value::as_bool).unwrap_or(true);

            castor_consultas.push(ConsultaCastor {
                ciclo,
                consultado,
                motivo,
                consulta: query,
                codigos_error: Vec::new(),
                frases_herramienta: Vec::new(),
                fuente_puntaje: None,
                umbral: 3.0,
                latencia_total_ms,
                agregado_al_prompt,
                casos_evaluados: cases,
            });
        }
    }

    let castor = InfoCastorMision {
        habilitado: fc_node.is_some(),
        consultado: castor_consultado || !castor_consultas.is_empty(),
        consultas: castor_consultas,
    };

    // Eventos
    let mut eventos = Vec::new();
    if let Some(e_arr) = val.get("events").and_then(Value::as_array) {
        for (i, e) in e_arr.iter().enumerate() {
            let id = e
                .get("id")
                .or_else(|| e.get("seq"))
                .and_then(Value::as_u64)
                .unwrap_or(i as u64 + 1);
            let tipo = e
                .get("type")
                .or_else(|| e.get("kind"))
                .and_then(Value::as_str)
                .unwrap_or("event")
                .to_string();
            let en = e
                .get("at")
                .and_then(Value::as_str)
                .unwrap_or(&started_at)
                .to_string();
            let fase = e.get("phase").and_then(Value::as_str).map(String::from);
            let agente = e.get("agent").and_then(Value::as_str).map(String::from);
            let rol = e.get("role").and_then(Value::as_str).map(String::from);
            let ciclo = e.get("cycle").and_then(Value::as_u64).map(|n| n as u32);
            let resumen = e
                .get("summary")
                .and_then(Value::as_str)
                .unwrap_or(&tipo)
                .to_string();
            let detalle = e
                .get("detail")
                .or_else(|| e.get("data"))
                .map(|d| d.to_string());

            eventos.push(EventoMision {
                id,
                tipo,
                en,
                fase,
                agente,
                rol,
                ciclo,
                resumen,
                detalle,
            });
        }
    }

    let resumen = ResumenMision {
        id: run_id.to_string(),
        proyecto_id: project_id,
        proyecto_nombre: project_nombre,
        modo: mode,
        estado: estado_str,
        veredicto: veredicto_str.clone(),
        motivo_veredicto: motivo_veredicto.clone(),
        objetivo,
        iniciado_en: started_at,
        finalizado_en: finished_at,
        duracion_ms,
        supervisor,
        implementadores,
        auditor,
        invocaciones_proveedor,
        presupuesto_invocaciones,
        ciclos_completados,
        castor_consultado: castor.consultado,
        candidato_sha,
    };

    let veredicto = VeredictoMision {
        estado: veredicto_str,
        verificado,
        motivo: motivo_veredicto.unwrap_or_else(|| {
            if verificado {
                "PASSED".into()
            } else {
                "FAILED".into()
            }
        }),
        explicacion: "Resultado importado de la evidencia histórica de Weir/Fiber.".into(),
    };

    Some(DetalleMision {
        resumen,
        base_commit,
        ruta_repo: repo,
        comando_pruebas,
        manifest_sha256,
        objective_sha256,
        asignaciones,
        notas_integracion,
        archivos_modificados,
        violaciones_alcance,
        ciclos,
        veredicto,
        recibos,
        castor,
        eventos,
    })
}

impl FiberBackend for RealFiberBackend {
    fn ejecutor_objetivos_habilitado(&self) -> bool { self.is_real_executor() }
    fn concurrencia_objetivos(&self) -> usize {
        self.live_runner.concurrencia()
    }

    fn preflight_objetivo(&self, manifiesto: &Value, agente: &str) -> Result<bool, BackendError> {
        let error = |e: String| BackendError::ConfiguracionInvalida(e);
        let proyecto = manifiesto.pointer("/project/id").and_then(Value::as_str)
            .ok_or_else(|| error("Falta proyecto en el manifiesto".into()))?;
        let base = manifiesto.pointer("/project/base_commit").and_then(Value::as_str)
            .ok_or_else(|| error("Falta base en el manifiesto".into()))?;
        if !self.live_runner.proyecto_disponible(proyecto) {
            return Ok(false);
        }
        self.live_runner.mission_preflight(&[agente.to_owned()])
            .map_err(|e| error(e.code))?;
        self.verificar_base_integrada(proyecto, base, &[])?;
        Ok(true)
    }

    fn despachar_objetivo(&self, id: &str, manifiesto: &Value, traspaso: Option<crate::objetivos::Traspaso>) -> Result<(), BackendError> {
        if !self.is_real_executor() || uuid::Uuid::parse_str(id).is_err() {
            return Err(BackendError::ConfiguracionInvalida("Ejecutor o identificador de objetivo inválido".into()));
        }
        self.iniciar_mision_real(&manifiesto.to_string(), Some(id), traspaso).map(|_| ())
    }

    fn resultado_objetivo(&self, id: &str, manifiesto: &Value, recuperar: bool)
        -> Result<Option<DetalleMision>, BackendError>
    {
        let dir = self.data_dir.join("objetivos-resultados");
        let result = crate::objetivo_resultado::leer(&dir, id, manifiesto)
            .map_err(BackendError::EstadoInterno)?;
        if let Some(evidence) = result {
            return Ok(Some(detalle_from_run_evidence(&evidence, self.puente_castor.load(Ordering::SeqCst))));
        }
        if !recuperar && self.objetivos_despachos_sin_resultado.lock().unwrap().remove(id) {
            return Err(BackendError::EstadoInterno("El ejecutor terminó sin un resultado durable confirmado".into()));
        }
        Ok(None)
    }

    fn verificar_base_integrada(&self, proyecto: &str, base: &str, candidatos: &[String])
        -> Result<(), BackendError>
    {
        let error = |e: String| BackendError::ConfiguracionInvalida(e);
        let guard = self.live_projects.lock()
            .map_err(|_| error("No se pudo leer el registro de proyectos".into()))?;
        let proyecto = guard.as_ref().ok_or_else(|| error("Registro no disponible".into()))?
            .get(proyecto).map_err(error)?;
        if proyecto.head != base {
            return Err(error("La base debe ser el HEAD del proyecto registrado".into()));
        }
        let identidad = crate::safe_git::repository_identity(&proyecto.repo_path)
            .map_err(|e| error(e.to_string()))?;
        let git = crate::safe_git::create_safe_git(identidad)
            .map_err(|e| error(e.to_string()))?;
        for candidato in candidatos {
            let ancestro = git.run(&["merge-base", base, candidato])
                .map_err(|e| error(format!("No se pudo comprobar el candidato: {e}")))?;
            if ancestro.trim() != candidato {
                return Err(error(format!("El candidato {candidato} no está en el historial de la base")));
            }
        }
        Ok(())
    }

    fn preparar_reversion(&self, proyecto: &str, base: &str, candidato: &str, mision: &str)
        -> Result<crate::objetivos::CandidatoReversion, BackendError>
    {
        let error = |e: String| BackendError::ConfiguracionInvalida(e);
        let guard = self.live_projects.lock().map_err(|e| error(e.to_string()))?;
        let proyecto = guard.as_ref().ok_or_else(|| error("Registro no disponible".into()))?
            .get(proyecto).map_err(error)?;
        let _reserva = self.live_runner.reservar_git(&proyecto.id, &proyecto.root, mision)
            .map_err(|e| error(e.into()))?;
        let identidad = crate::safe_git::repository_identity(&proyecto.repo_path)
            .map_err(|e| error(e.to_string()))?;
        let git = crate::safe_git::create_safe_git(identidad).map_err(|e| error(e.to_string()))?;
        crate::objetivo_reversion::preparar(&git, base, candidato, mision).map_err(error)
    }

    fn verificar_solucion_vigente(&self, proyecto: &str, base: &str, candidato: &str)
        -> Result<(), BackendError>
    {
        self.verificar_base_integrada(proyecto, base, &[candidato.to_owned()])?;
        let error = |e: String| BackendError::ConfiguracionInvalida(e);
        let guard = self.live_projects.lock().map_err(|e| error(e.to_string()))?;
        let proyecto = guard.as_ref().ok_or_else(|| error("Registro no disponible".into()))?
            .get(proyecto).map_err(error)?;
        if proyecto.head != base {
            return Err(error("El HEAD cambió durante la comprobación".into()));
        }
        let identidad = crate::safe_git::repository_identity(&proyecto.repo_path)
            .map_err(|e| error(e.to_string()))?;
        let git = crate::safe_git::create_safe_git(identidad).map_err(|e| error(e.to_string()))?;
        let padre = format!("{candidato}^");
        let rutas = git.run_bytes(
            &["diff", "--no-renames", "--name-only", "-z", &padre, candidato, "--"],
            &crate::safe_git::GitRunOptions::default(),
        ).map_err(|e| error(e.to_string()))?;
        let rutas = std::str::from_utf8(&rutas).map_err(|e| error(e.to_string()))?;
        let rutas: Vec<_> = rutas.split_terminator('\0')
            .map(|ruta| format!(":(literal){ruta}")).collect();
        if rutas.is_empty() {
            return Err(error("No hay cambios verificables para este candidato".into()));
        }
        for lote in rutas.chunks(100) {
            let mut args = vec!["diff", "--no-renames", "--name-only", "-z", candidato, base, "--"];
            args.extend(lote.iter().map(String::as_str));
            if !git.run(&args).map_err(|e| error(e.to_string()))?.is_empty() {
                return Err(error("Los archivos del candidato cambiaron en la base actual".into()));
            }
        }
        Ok(())
    }

    fn objetivos(&self, accion: &str, datos: Value) -> Result<Value, BackendError> {
        if accion == "comprobar_plan_host" {
            let id = datos["id"].as_str().ok_or_else(|| BackendError::ConfiguracionInvalida("Falta id".into()))?;
            let objetivo = crate::objetivos_store::ObjetivosStore::abrir(&self.data_dir)
                .and_then(|db| db.obtener(id)).map_err(BackendError::ConfiguracionInvalida)?;
            let proveedores = self.live_runner.providers_status();
            let mut requeridos = std::collections::BTreeSet::from(["claude"]);
            for variante in objetivo.tareas.iter().flat_map(|t| &t.entrada.variantes) {
                requeridos.insert(variante.agente.as_str());
            }
            let sesiones: Vec<_> = requeridos.iter().map(|&id| serde_json::json!({
                "proveedor": id, "estado": crate::objetivo_proveedores::sesion(id, proveedores.get(id)),
            })).collect();
            let proyectos: std::collections::BTreeSet<_> = objetivo.tareas.iter().flat_map(|t| &t.entrada.variantes)
                .filter_map(|v| v.manifiesto.pointer("/project/id").and_then(Value::as_str)).collect();
            let espera = proyectos.iter().any(|proyecto| !self.live_runner.proyecto_disponible(proyecto));
            return Ok(serde_json::json!({"proveedores":sesiones,"espera_turno":espera,"sistema":std::env::consts::OS}));
        }
        if accion == "comprobar_proveedores" {
            let proveedores = self.live_runner.providers_status();
            let disponible = |id: &str| proveedores.get(id).is_some_and(|p| p.available);
            let git_confiable = crate::safe_git::comprobar_git_del_host().is_ok();
            let aislamiento = crate::providers::is_executable_file(
                &self.live_runner.config().sandbox_exec_path,
            );
            let motivo_aislamiento = (!aislamiento).then_some(if cfg!(target_os = "macos") {
                "Falta el ejecutable sandbox-exec de macOS."
            } else {
                "El ejecutor actual requiere Seatbelt (sandbox-exec de macOS)."
            });
            return Ok(serde_json::json!({
                "ejecutor_real": self.is_real_executor(),
                "claude": disponible("claude"),
                "codex": disponible("codex"),
                "antigravity": disponible("antigravity"),
                "aislamiento": aislamiento,
                "git_confiable": git_confiable,
                "sistema": std::env::consts::OS,
                "motivo_aislamiento": motivo_aislamiento,
                "motivo_git": (!git_confiable).then(crate::safe_git::motivo_git_no_confiable),
            }));
        }
        if !self.is_real_executor() && !["listar", "eventos", "reporte", "crear", "previsualizar", "proponer_division", "aplicar_division", "memoria", "buscar_memoria", "pausar", "cancelar", "guardar_plantilla", "listar_plantillas", "previsualizar_plantilla", "crear_desde_plantilla", "registrar_validacion_host"].contains(&accion) {
            return Err(BackendError::ConfiguracionInvalida("Para ejecutar objetivos configure WEIR_EJECUTOR=real; no se aceptan resultados simulados".into()));
        }
        crate::autonomia::comando(&self.data_dir, self, accion, datos)
    }

    fn estado_servicios(&self) -> Result<EstadoServicios, BackendError> {
        let castor_url = crate::config::resolver_castor_url(Some(&self.data_dir)).0;
        let (mut castor, mut pc) = consultar_salud_castor(&castor_url, self.timeout);
        if castor.estado != "caido" {
            let token = crate::config::resolver_castor_token(Some(&self.data_dir))
                .0
                .unwrap_or_default();
            if let Ok(prueba) = self.probar_token_castor(&castor_url, &token) {
                if let Some(error) = prueba.error {
                    if error.contains("pide cuenta") || error.contains("revocada") {
                        castor.estado = "cuenta".into();
                        castor.detalle = error;
                    }
                }
            }
        }

        let (ollama_cfg, _origen) = crate::config::resolver_ollama_url(Some(&self.data_dir));
        if let Some(target_url) = ollama_cfg {
            let castor_url = pc.ollama.url.clone();
            if castor_usa_otro_servidor(&castor, castor_url.as_deref(), &target_url) {
                castor.detalle = "Castor usa otro servidor de modelos".into();
            }
            pc.ollama.url = Some(target_url.clone());
            // Si Castor no reporta Ollama o su URL reportada no coincide, verificar directamente
            let castor_mismo_url = castor.estado == "ok"
                && pc.ollama.disponible
                && castor_url.as_deref() == Some(&target_url);
            if !castor_mismo_url {
                let (disponible, latencia_ms) =
                    verificar_salud_ollama_remoto(&target_url, self.timeout);
                pc.ollama.disponible = disponible;
                pc.ollama.latencia_ms = latencia_ms;
                if disponible {
                    pc.accesible = true;
                }
            }
        }

        let misiones = self.listar_misiones(None)?;
        let invocaciones_proveedor: u32 = misiones.iter().map(|m| m.invocaciones_proveedor).sum();

        Ok(EstadoServicios {
            motor: EstadoMotor {
                estado: "ok".into(),
                modo: "produccion".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                checkpoint: ENGINE_CHECKPOINT.into(),
                invocaciones_proveedor,
                puente_castor: self.puente_castor.load(Ordering::SeqCst),
                agentes_configurados: vec![
                    "claude (Supervisor / Auditor)".into(),
                    "codex (Implementador)".into(),
                    "antigravity (Implementador)".into(),
                ],
            },
            castor,
            pc,
        })
    }

    fn listar_proyectos(&self) -> Result<Vec<ResumenProyecto>, BackendError> {
        let mut map: HashMap<String, ResumenProyecto> = HashMap::new();

        // 1. Proyectos desde LiveProjects
        if let Ok(guard) = self.live_projects.lock() {
            if let Some(lp) = guard.as_ref() {
                for p in lp.list() {
                    map.insert(
                        p.id.clone(),
                        ResumenProyecto {
                            id: p.id.clone(),
                            nombre: p.label.clone(),
                            ruta_repo: p.repo_path.to_string_lossy().to_string(),
                            rama: "main".into(),
                            base_commit: p.head,
                            estado: p.status,
                            comando_pruebas: "npm test (node --test)".into(),
                            total_misiones: 0,
                            ultima_mision_estado: None,
                        },
                    );
                }
            }
        }

        // 2. Proyectos descubiertos a través de la evidencia
        let misiones = self.listar_misiones(None)?;
        for m in &misiones {
            let pid = &m.proyecto_id;
            let entry = map.entry(pid.clone()).or_insert_with(|| ResumenProyecto {
                id: pid.clone(),
                nombre: m.proyecto_nombre.clone(),
                ruta_repo: String::new(),
                rama: "main".into(),
                base_commit: String::new(),
                estado: "AVAILABLE".into(),
                comando_pruebas: "npm test (node --test)".into(),
                total_misiones: 0,
                ultima_mision_estado: None,
            });
            entry.total_misiones += 1;
            if entry.ultima_mision_estado.is_none() {
                entry.ultima_mision_estado = Some(m.estado.clone());
            }
        }

        // Si ruta_repo está vacía, intentamos rellenarla desde el detalle de la primera misión
        for proj in map.values_mut() {
            if proj.ruta_repo.is_empty() {
                if let Some(m) = misiones.iter().find(|m| m.proyecto_id == proj.id) {
                    if let Ok(det) = self.detalle_mision(&m.id) {
                        proj.ruta_repo = det.ruta_repo;
                        proj.base_commit = det.base_commit;
                        proj.comando_pruebas = det.comando_pruebas;
                    }
                }
            }
        }

        let mut res: Vec<ResumenProyecto> = map.into_values().collect();
        res.sort_by(|a, b| {
            b.total_misiones
                .cmp(&a.total_misiones)
                .then_with(|| a.id.cmp(&b.id))
        });
        Ok(res)
    }

    fn listar_misiones(
        &self,
        proyecto_id: Option<&str>,
    ) -> Result<Vec<ResumenMision>, BackendError> {
        let mut deduplicated: HashMap<String, DetalleMision> = HashMap::new();

        // 1. Misiones activas en memoria
        if let Ok(active) = self.active_runs.lock() {
            for (id, run) in active.iter() {
                deduplicated.insert(id.clone(), run.detalle.clone());
            }
        }

        // 2. Misiones desde LiveRunner en memoria
        let puente_habilitado = self.puente_castor.load(Ordering::SeqCst);
        for evidence in self.live_runner.list() {
            let det = detalle_from_run_evidence(&evidence, puente_habilitado);
            deduplicated.entry(det.resumen.id.clone()).or_insert(det);
        }

        // 3. Misiones desde directorios de evidencia
        for dir in &self.evidence_dirs {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("json") {
                        if let Ok(content) = fs::read_to_string(&path) {
                            if let Ok(val) = serde_json::from_str::<Value>(&content) {
                                if let Some(det) = parse_evidence_to_detalle(&val) {
                                    deduplicated.entry(det.resumen.id.clone()).or_insert(det);
                                }
                            }
                        }
                    }
                }
            }
        }

        let filtro = proyecto_id.map(str::trim).filter(|s| !s.is_empty());
        let mut list: Vec<ResumenMision> = deduplicated
            .into_values()
            .filter(|m| filtro.is_none_or(|pid| m.resumen.proyecto_id == pid))
            .map(|m| m.resumen)
            .collect();

        list.sort_by(|a, b| b.iniciado_en.cmp(&a.iniciado_en));
        Ok(list)
    }

    fn detalle_mision(&self, mision_id: &str) -> Result<DetalleMision, BackendError> {
        let clean = mision_id.trim();

        // 1. Verificar si está activa en memoria
        if let Ok(active) = self.active_runs.lock() {
            if let Some(run) = active.get(clean) {
                return Ok(run.detalle.clone());
            }
        }

        // 2. Verificar en LiveRunner
        if let Some(evidence) = self.live_runner.get(clean) {
            let det =
                detalle_from_run_evidence(&evidence, self.puente_castor.load(Ordering::SeqCst));
            return Ok(det);
        }

        // 3. Buscar en directorios de evidencia por nombre <clean>.json
        for dir in &self.evidence_dirs {
            let direct = dir.join(format!("{clean}.json"));
            if direct.exists() {
                if let Ok(content) = fs::read_to_string(&direct) {
                    if let Ok(val) = serde_json::from_str::<Value>(&content) {
                        if let Some(det) = parse_evidence_to_detalle(&val) {
                            return Ok(det);
                        }
                    }
                }
            }
        }

        // 3. Búsqueda exhaustiva por si el nombre de archivo difiere
        for dir in &self.evidence_dirs {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("json") {
                        if let Ok(content) = fs::read_to_string(&path) {
                            if let Ok(val) = serde_json::from_str::<Value>(&content) {
                                if let Some(det) = parse_evidence_to_detalle(&val) {
                                    if det.resumen.id == clean {
                                        return Ok(det);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Err(BackendError::MisionNoEncontrada(clean.to_string()))
    }

    fn validar_manifiesto(
        &self,
        manifiesto_json: &str,
    ) -> Result<ResultadoValidacionManifiesto, BackendError> {
        let trimmed = manifiesto_json.trim();
        if trimmed.is_empty() {
            return Ok(ResultadoValidacionManifiesto {
                valido: false,
                errores: vec!["El manifiesto está vacío.".into()],
                resumen: None,
            });
        }

        let parsed: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                return Ok(ResultadoValidacionManifiesto {
                    valido: false,
                    errores: vec![format!("JSON inválido: {e}")],
                    resumen: None,
                });
            }
        };

        // Validador canónico de S0 desde `fiber::contracts`
        match validate_manifest(&parsed) {
            Ok(s0) => {
                let manifest_sha256 = sha256_hex(trimmed.as_bytes());
                let objective_sha256 = sha256_hex(s0.objective.as_bytes());

                let asignaciones: Vec<AsignacionS0> = s0
                    .assignments
                    .iter()
                    .map(|a| AsignacionS0 {
                        id: a.id.clone(),
                        agent: a.agent.clone(),
                        write_scope: a.write_scope.clone(),
                        instructions: Some(format!(
                            "Implementar los cambios del contrato S0 exclusivamente en: {}.",
                            a.write_scope.join(", ")
                        )),
                    })
                    .collect();

                let presupuesto_calc = 1
                    + (s0.assignments.len() as u32)
                    + 1
                    + (s0.limits.max_repairs as u32) * (s0.assignments.len() as u32 + 1);

                let presupuesto = PresupuestoS0 {
                    max_provider_invocations: s0.limits.max_provider_invocations as u32,
                    max_repairs: s0.limits.max_repairs as u32,
                    timeout_per_invocation_ms: s0.limits.timeout_per_invocation_ms,
                    presupuesto_calculado: presupuesto_calc,
                };

                let mut impl_set = HashSet::new();
                let implementadores: Vec<String> = s0
                    .assignments
                    .iter()
                    .filter_map(|a| {
                        if impl_set.insert(a.agent.clone()) {
                            Some(a.agent.clone())
                        } else {
                            None
                        }
                    })
                    .collect();

                let resumen = ResumenManifiestoS0 {
                    proyecto_id: s0.project_id,
                    repo: s0.repo.unwrap_or_default(),
                    base_commit: s0.base_commit,
                    comando_pruebas: s0.test.command,
                    objetivo: s0.objective,
                    implementadores,
                    asignaciones,
                    presupuesto,
                    manifest_sha256,
                    objective_sha256,
                };

                Ok(ResultadoValidacionManifiesto {
                    valido: true,
                    errores: Vec::new(),
                    resumen: Some(resumen),
                })
            }
            Err(err) => Ok(ResultadoValidacionManifiesto {
                valido: false,
                errores: vec![err.to_string()],
                resumen: None,
            }),
        }
    }

    fn crear_proyecto_tickets(&self) -> Result<String, BackendError> {
        let proyecto = {
            let guard = self
                .live_projects
                .lock()
                .map_err(|_| BackendError::EstadoInterno("Candado envenenado".into()))?;
            let lp = guard
                .as_ref()
                .ok_or_else(|| BackendError::EstadoInterno("LiveProjects no disponible.".into()))?;
            lp.create_tickets_project("tickets-ejemplo").map_err(|e| {
                BackendError::EstadoInterno(format!("No se pudo crear el proyecto: {e}"))
            })?
        };
        let repo = proyecto.repo_path.to_string_lossy().to_string();
        let manifiesto = serde_json::json!({
            "schema": "orchestor.e2e-manifest/v1",
            "name": "Tickets y citas (ejemplo)",
            "mode": "mission",
            "objective": "Mejorar la app de tickets y citas: validar que la prioridad de un ticket sea baja, normal o alta (lanzar error si no), agregar cancelarCita(cita) en src/citas.js que no permita cancelar una cita ya cancelada, y cubrir todo con pruebas en tests/tickets.test.js sin romper las existentes.",
            "implementers": ["codex"],
            "project": {
                "id": proyecto.id,
                "repo": repo,
                "base_commit": proyecto.head,
                "test_command": "npm test (node --test)"
            },
            "assignments": [{
                "id": "task-a",
                "agent": "codex",
                "write_scope": ["src/tickets.js", "src/citas.js", "tests/tickets.test.js"]
            }],
            "authorized_files": ["src/tickets.js", "src/citas.js", "tests/tickets.test.js"],
            "budget": {
                "max_provider_invocations": 6,
                "max_repairs": 2,
                "timeout_per_invocation_ms": 180000
            }
        });
        serde_json::to_string_pretty(&manifiesto)
            .map_err(|e| BackendError::EstadoInterno(e.to_string()))
    }

    fn crear_mision(&self, manifiesto_json: &str) -> Result<DetalleMision, BackendError> {
        if self.is_real_executor() {
            self.crear_mision_real(manifiesto_json)
        } else {
            self.crear_mision_simulada(manifiesto_json)
        }
    }

    fn cancelar_mision(&self, mision_id: &str) -> Result<DetalleMision, BackendError> {
        let clean = mision_id.trim();

        if self.is_real_executor() {
            let _ = self.live_runner.cancel(clean);
        }

        let mut guard = self.active_runs.lock().unwrap();

        let active = match guard.get_mut(clean) {
            Some(a) => a,
            None => {
                if let Some(mut evidence) = self.live_runner.get(clean) {
                    evidence.status = "CANCELLED".to_string();
                    let mut det = detalle_from_run_evidence(
                        &evidence,
                        self.puente_castor.load(Ordering::SeqCst),
                    );
                    det.resumen.estado = "CANCELLED".into();
                    det.resumen.veredicto = "CANCELLED".into();
                    det.resumen.motivo_veredicto = Some("OPERATOR_CANCELLED".into());
                    det.veredicto = VeredictoMision {
                        estado: "CANCELLED".into(),
                        verificado: false,
                        motivo: "OPERATOR_CANCELLED".into(),
                        explicacion: "Corrida cancelada por el operador. Una corrida cancelada o interrumpida nunca queda VERIFIED.".into(),
                    };
                    return Ok(det);
                }
                return Err(BackendError::MisionNoActiva(clean.to_string()));
            }
        };

        if active.detalle.resumen.estado != "RUNNING" {
            return Err(BackendError::MisionNoActiva(clean.to_string()));
        }

        // 1. Activar bandera atómica de cancelación
        active.cancel_flag.store(true, Ordering::SeqCst);

        // 2. Si hay PGID asociado, matar grupo de procesos de forma segura
        if let Some(pgid) = active.pgid {
            crate::processes::signal_process_group(pgid, crate::platform::TERM_SIGNAL);
            thread::sleep(Duration::from_millis(50));
            if crate::processes::is_process_group_alive(pgid) {
                crate::processes::signal_process_group(pgid, crate::platform::KILL_SIGNAL);
            }
        }

        // 3. Regla no negociable: una corrida cancelada NUNCA queda VERIFIED
        let timestamp = chrono::Utc::now().to_rfc3339();
        active.detalle.resumen.estado = "CANCELLED".into();
        active.detalle.resumen.veredicto = "CANCELLED".into();
        active.detalle.resumen.motivo_veredicto = Some("OPERATOR_CANCELLED".into());
        active.detalle.resumen.finalizado_en = Some(timestamp.clone());

        active.detalle.veredicto = VeredictoMision {
            estado: "CANCELLED".into(),
            verificado: false,
            motivo: "OPERATOR_CANCELLED".into(),
            explicacion: "Corrida cancelada por el operador. Una corrida cancelada o interrumpida nunca queda VERIFIED.".into(),
        };

        let next_id = active.detalle.eventos.len() as u64 + 1;
        let ev_cancel = EventoMision {
            id: next_id,
            tipo: "mission_finished".into(),
            en: timestamp,
            fase: Some("cancelled".into()),
            agente: None,
            rol: None,
            ciclo: None,
            resumen: "Misión cancelada; grupos de procesos terminados y confirmados.".into(),
            detalle: Some("Estado final: CANCELLED (nunca VERIFIED).".into()),
        };
        active.detalle.eventos.push(ev_cancel.clone());

        let result = active.detalle.clone();
        drop(guard);

        self.emit_event(ev_cancel);

        // Guardar evidencia actualizada como CANCELLED
        if let Some(dir) = self.evidence_dirs.first() {
            let evidence_path = dir.join(format!("{clean}.json"));
            if let Ok(json_str) = serde_json::to_string_pretty(&result) {
                let _ = fs::write(evidence_path, json_str);
            }
        }

        Ok(result)
    }

    fn configurar_puente_castor(&self, activo: bool) -> Result<EstadoServicios, BackendError> {
        self.puente_castor.store(activo, Ordering::SeqCst);
        self.estado_servicios()
    }

    fn obtener_configuracion(&self) -> Result<ConfiguracionUsuario, BackendError> {
        let ruta = crate::config::resolver_ruta_config(Some(&self.data_dir));
        let (ollama_url, origen) = crate::config::resolver_ollama_url(Some(&self.data_dir));
        let (castor_url, origen_castor) = crate::config::resolver_castor_url(Some(&self.data_dir));
        let (token, origen_token) = crate::config::resolver_castor_token(Some(&self.data_dir));
        Ok(ConfiguracionUsuario {
            castor_url,
            origen_castor: origen_castor.into(),
            castor_token_configurado: token.is_some(),
            origen_castor_token: origen_token.into(),
            ollama_url,
            origen: origen.to_string(),
            archivo_ruta: Some(ruta.to_string_lossy().to_string()),
        })
    }

    fn guardar_configuracion_ollama(
        &self,
        url: &str,
    ) -> Result<ConfiguracionUsuario, BackendError> {
        let url_validada =
            crate::config::validar_url_ollama(url).map_err(BackendError::ConfiguracionInvalida)?;

        let mut cfg = crate::config::leer_configuracion(Some(&self.data_dir));
        cfg.ollama_url = Some(url_validada);
        let ruta = crate::config::guardar_configuracion(Some(&self.data_dir), &cfg)
            .map_err(BackendError::ConfiguracionInvalida)?;

        let (actual, origen) = crate::config::resolver_ollama_url(Some(&self.data_dir));
        let (castor_url, origen_castor) = crate::config::resolver_castor_url(Some(&self.data_dir));
        Ok(ConfiguracionUsuario {
            castor_url,
            origen_castor: origen_castor.into(),
            castor_token_configurado: crate::config::resolver_castor_token(Some(&self.data_dir))
                .0
                .is_some(),
            origen_castor_token: crate::config::resolver_castor_token(Some(&self.data_dir))
                .1
                .into(),
            ollama_url: actual,
            origen: origen.to_string(),
            archivo_ruta: Some(ruta.to_string_lossy().to_string()),
        })
    }

    fn guardar_configuracion_castor(
        &self,
        url: &str,
    ) -> Result<ConfiguracionUsuario, BackendError> {
        let url =
            crate::config::validar_url_ollama(url).map_err(BackendError::ConfiguracionInvalida)?;
        let mut cfg = crate::config::leer_configuracion(Some(&self.data_dir));
        cfg.castor_url = Some(url);
        crate::config::guardar_configuracion(Some(&self.data_dir), &cfg)
            .map_err(BackendError::ConfiguracionInvalida)?;
        self.obtener_configuracion()
    }

    fn guardar_token_castor(&self, token: &str) -> Result<ConfiguracionUsuario, BackendError> {
        let mut cfg = crate::config::leer_configuracion(Some(&self.data_dir));
        cfg.castor_token = if token.is_empty() {
            None
        } else {
            Some(token.to_string())
        };
        crate::config::guardar_configuracion(Some(&self.data_dir), &cfg)
            .map_err(BackendError::ConfiguracionInvalida)?;
        self.obtener_configuracion()
    }

    fn probar_conexion_ollama(&self, url: &str) -> Result<ResultadoPruebaConexion, BackendError> {
        let url_validada = match crate::config::validar_url_ollama(url) {
            Ok(u) => u,
            Err(e) => {
                return Ok(ResultadoPruebaConexion {
                    disponible: false,
                    url: url.to_string(),
                    latencia_ms: None,
                    error: Some(format!("URL inválida: {e}")),
                    version: None,
                });
            }
        };

        let target = format!("{url_validada}/api/version");
        let start = Instant::now();
        let timeout = Duration::from_millis(3000);
        let client = match reqwest::blocking::Client::builder()
            .connect_timeout(timeout)
            .timeout(timeout)
            .build()
        {
            Ok(c) => c,
            Err(e) => {
                return Ok(ResultadoPruebaConexion {
                    disponible: false,
                    url: url_validada,
                    latencia_ms: None,
                    error: Some(format!("Error inicializando cliente HTTP: {e}")),
                    version: None,
                });
            }
        };

        match client.get(&target).send() {
            Ok(resp) => {
                let lat = start.elapsed().as_secs_f64() * 1000.0;
                let lat_redondeada = (lat * 10.0).round() / 10.0;
                if resp.status().is_success() {
                    let version = resp
                        .json::<serde_json::Value>()
                        .ok()
                        .and_then(|v| v.get("version").and_then(|s| s.as_str()).map(String::from));
                    Ok(ResultadoPruebaConexion {
                        disponible: true,
                        url: url_validada,
                        latencia_ms: Some(lat_redondeada),
                        error: None,
                        version,
                    })
                } else {
                    Ok(ResultadoPruebaConexion {
                        disponible: false,
                        url: url_validada,
                        latencia_ms: Some(lat_redondeada),
                        error: Some(format!("Ollama devolvió código HTTP {}.", resp.status())),
                        version: None,
                    })
                }
            }
            Err(e) => {
                let msg = if e.is_timeout() {
                    format!("Tiempo de espera agotado al conectar a {url_validada}. Compruebe que la máquina remota esté encendida y Tailscale conectado.")
                } else if e.is_connect() {
                    format!("No se pudo conectar a {url_validada}. Compruebe la dirección IP, que Ollama esté ejecutándose y que no haya cortafuegos bloqueando el puerto 11434.")
                } else {
                    format!("Error al conectar con Ollama: {e}")
                };
                Ok(ResultadoPruebaConexion {
                    disponible: false,
                    url: url_validada,
                    latencia_ms: None,
                    error: Some(msg),
                    version: None,
                })
            }
        }
    }

    fn set_event_sink(&self, sink: Arc<dyn Fn(EventoMision) + Send + Sync>) {
        let mut guard = self.event_sink.lock().unwrap();
        *guard = Some(sink);
    }
}

fn castor_usa_otro_servidor(castor: &EstadoCastor, actual: Option<&str>, esperado: &str) -> bool {
    castor.estado != "caido" && actual.is_some_and(|url| url != esperado)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advierte_url_distinta_solo_si_castor_responde() {
        let castor = EstadoCastor {
            estado: "ok".into(),
            url: String::new(),
            version: None,
            casos: None,
            vectores: None,
            cobertura: None,
            modelo: None,
            latencia_ms: None,
            detalle: String::new(),
        };
        assert!(castor_usa_otro_servidor(
            &castor,
            Some("http://a:11434"),
            "http://b:11434"
        ));
        assert!(!castor_usa_otro_servidor(
            &castor,
            Some("http://a:11434"),
            "http://a:11434"
        ));
        assert!(!castor_usa_otro_servidor(&castor, None, "http://b:11434"));
    }
    use tempfile::tempdir;

    #[test]
    fn lee_evidencia_real_de_la_carpeta_evidence() {
        let backend = RealFiberBackend::new();
        let misiones = backend
            .listar_misiones(None)
            .expect("listar misiones debe funcionar");
        assert!(
            !misiones.is_empty(),
            "debe encontrar al menos una misión real en evidence/"
        );

        // Verificar que la misión de la 006 esté presente
        let m006 = misiones
            .iter()
            .find(|m| m.id == "79e410c6-3911-4f36-b9bd-1e907fc8e723");
        assert!(m006.is_some(), "debe encontrar la misión 79e410c6");
        let m006_item = m006.unwrap();
        assert_eq!(m006_item.veredicto, "VERIFIED");
        assert_eq!(
            m006_item.proyecto_id,
            "project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b"
        );

        let detalle = backend
            .detalle_mision("79e410c6-3911-4f36-b9bd-1e907fc8e723")
            .expect("detalle debe resolverse");
        assert_eq!(detalle.resumen.id, "79e410c6-3911-4f36-b9bd-1e907fc8e723");
        assert!(detalle.veredicto.verificado);
        assert!(!detalle.asignaciones.is_empty());
        assert!(!detalle.eventos.is_empty());
    }

    #[test]
    fn lista_proyectos_reales_con_conteo_de_misiones() {
        let backend = RealFiberBackend::new();
        let proyectos = backend
            .listar_proyectos()
            .expect("listar proyectos debe funcionar");
        assert!(!proyectos.is_empty());

        let proj006 = proyectos
            .iter()
            .find(|p| p.id == "project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b");
        assert!(proj006.is_some(), "debe encontrar el proyecto de la 006");
        assert!(proj006.unwrap().total_misiones >= 20);
    }

    #[test]
    fn valida_manifiestos_s0_con_el_validador_de_fiber() {
        let backend = RealFiberBackend::new();
        let m006 = include_str!("../../../evidence-mvp-real/E2E_MANIFEST_006.json");
        let res_006 = backend.validar_manifiesto(m006).unwrap();
        assert!(res_006.valido, "006 debe ser válido: {:?}", res_006.errores);
        assert!(res_006.resumen.is_some());
        let s0 = res_006.resumen.unwrap();
        assert_eq!(
            s0.proyecto_id,
            "project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b"
        );
        assert_eq!(s0.implementadores, vec!["codex", "antigravity"]);

        // Manifiesto inválido
        let res_mal = backend.validar_manifiesto("{ invalid").unwrap();
        assert!(!res_mal.valido);
        assert!(!res_mal.errores.is_empty());
    }

    #[test]
    fn creacion_cancelacion_y_eventos_de_mision() {
        let temp = tempdir().unwrap();
        let data_dir = temp.path().join("weir");
        let evidence_dir = data_dir.join("evidence");
        let backend = RealFiberBackend::with_config(
            data_dir,
            vec![evidence_dir],
            "http://127.0.0.1:1".into(),
            Duration::from_millis(100),
        );

        let eventos_recibidos = Arc::new(Mutex::new(Vec::new()));
        let ev_clone = Arc::clone(&eventos_recibidos);
        backend.set_event_sink(Arc::new(move |ev| {
            ev_clone.lock().unwrap().push(ev);
        }));

        let m006 = include_str!("../../../evidence-mvp-real/E2E_MANIFEST_006.json");
        let creada = backend
            .crear_mision(m006)
            .expect("crear misión debe tener éxito");
        assert_eq!(creada.resumen.estado, "RUNNING");
        assert_eq!(creada.veredicto.estado, "EN_CURSO");
        assert!(!creada.veredicto.verificado);

        // Cancelar la misión
        let cancelada = backend
            .cancelar_mision(&creada.resumen.id)
            .expect("cancelar misión debe tener éxito");
        assert_eq!(cancelada.resumen.estado, "CANCELLED");
        assert_eq!(cancelada.veredicto.estado, "CANCELLED");
        assert_eq!(cancelada.resumen.veredicto, "CANCELLED");
        assert!(
            !cancelada.veredicto.verificado,
            "Una corrida cancelada NUNCA debe quedar VERIFIED"
        );

        // Intentar cancelar de nuevo debe fallar con MisionNoActiva
        let err = backend.cancelar_mision(&creada.resumen.id);
        assert_eq!(err, Err(BackendError::MisionNoActiva(creada.resumen.id)));

        // Verificar que los eventos se emitieron al sumidero
        let evs = eventos_recibidos.lock().unwrap();
        assert!(
            !evs.is_empty(),
            "debe haber emitido eventos hacia el sumidero"
        );
        assert!(evs.iter().any(|e| e.tipo == "mission_started"));
        assert!(evs.iter().any(|e| e.tipo == "mission_finished"));
    }
}
