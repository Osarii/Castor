use super::*;
use std::{cell::Cell, fs, path::Path};
use crate::chat_nuevo::Sesion;

#[derive(Clone, Copy)]
enum Conducta {
    Coopera,
    Ignora,
    SinAvance,
    PasoParcial,
    SinNotas,
    Cuota,
    Cancela,
}

struct Ejecutor<'a> {
    repo: &'a Path,
    conducta: Conducta,
    pasos: usize,
    activo: bool,
    llamadas: RefCell<Vec<&'static str>>,
    sesiones: Cell<usize>,
}

impl ProveedorMision for Ejecutor<'_> {
    fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> {
        self.llamadas.borrow_mut().push("supervisor");
        Ok(PlanSupervisor { instrucciones_por_agente: BTreeMap::new() })
    }

    fn implementar(&self, _: &AsignacionMision, _: &str, _: &str, _: u32) -> Result<SalidaImplementador, String> {
        unreachable!("La orquestación envía la sesión al proveedor")
    }

    fn implementar_sesion(
        &self, asignacion: &AsignacionMision, _: &str, prompt: &str, ciclo: u32, chat: Option<&Sesion>,
    ) -> Result<SalidaImplementador, String> {
        assert_eq!(ciclo, 0);
        self.llamadas.borrow_mut().push("implementación");
        let sesion = self.sesiones.get() + 1;
        self.sesiones.set(sesion);
        let senal = self.repo.join(".quimera/cerrar-sesion");
        assert!(!senal.exists());
        assert_eq!(chat.is_some(), self.activo && self.pasos > 0 && asignacion.agent == "codex");
        assert_eq!(prompt.contains(crate::chat_nuevo::CONSIGNA), chat.is_some());
        if sesion > 1 {
            assert!(prompt.contains(&format!("Notas de la sesión {}", sesion - 1)));
            assert!(!self.repo.join(crate::relevo_fase::ARCHIVO).exists());
        }
        if sesion == 2 && matches!(self.conducta, Conducta::Cuota) {
            return Err(crate::cuota_espera::formatear_error("codex", None, "usage limit"));
        }
        if let Some(chat) = chat {
            chat.comenzar(prompt);
            let evento = serde_json::json!({
                "type": "item.completed", "item": {"type": "agent_message", "text": "a".repeat(400_000)}
            }).to_string();
            chat.observar(&evento);
            assert_eq!(senal.is_file(), chat.puede_pedir_cierre);
        }
        fs::create_dir_all(self.repo.join(".quimera")).unwrap();
        let cantidad = match self.conducta {
            Conducta::Ignora => self.pasos,
            Conducta::SinAvance | Conducta::PasoParcial => 1,
            _ => sesion.min(self.pasos),
        };
        fs::write(self.repo.join(crate::avance_fase::ARCHIVO_AVANCE),
            serde_json::json!({"terminados": (0..cantidad).collect::<Vec<_>>()}).to_string()).unwrap();
        if !matches!(self.conducta, Conducta::SinNotas) {
            fs::write(self.repo.join(crate::relevo_fase::ARCHIVO), format!("Notas de la sesión {sesion}")).unwrap();
        }
        if sesion > 1 && matches!(self.conducta, Conducta::SinAvance) {
            return Ok(SalidaImplementador { archivos_modificados: Vec::new(), exit_code: 0 });
        }
        let archivo = &asignacion.write_scope[0];
        let ruta = self.repo.join(archivo);
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        fs::write(ruta, format!("Trabajo de la sesión {sesion}")).unwrap();
        Ok(SalidaImplementador { archivos_modificados: vec![archivo.clone()], exit_code: 0 })
    }

    fn verificar_continuacion(&self) -> Result<(), String> {
        if matches!(self.conducta, Conducta::Cancela) {
            return Err("RUN_CANCELLED: corrida cancelada por el operador".into());
        }
        Ok(())
    }

    fn correr_pruebas(&self, archivos: &[String]) -> Result<ResultadoPruebasAisladas, String> {
        assert_eq!(archivos, ["src/a.js"]);
        self.llamadas.borrow_mut().push("pruebas");
        Ok(ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: "1 pass".into() })
    }

    fn auditar(&self, archivos: &[String], pruebas: &ResultadoPruebasAisladas, ciclo: u32) -> Result<RespuestaAuditor, String> {
        assert_eq!(archivos, ["src/a.js"]);
        assert_eq!(ciclo, 0);
        assert!(pruebas.ok);
        self.llamadas.borrow_mut().push("auditoría");
        Ok(RespuestaAuditor { verdict: VeredictoAuditoria::Pass, findings: vec![] })
    }
}

fn correr(conducta: Conducta, pasos: usize, presupuesto: u32, tope: Option<u32>,
          activo: bool, agente: &str, sesiones: usize, motivo: &str) {
    let data = std::env::temp_dir().join(format!("fase-chat-{}", uuid::Uuid::new_v4()));
    let repo = data.join("repo");
    let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
    let run = uuid::Uuid::new_v4().to_string();
    let fase = crate::fases_git::FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
    let mut m = manifiesto_s0();
    m.assignments.truncate(1);
    m.assignments[0].agent = agente.into();
    m.authorized_files = m.assignments[0].write_scope.clone();
    m.project.repo = fase.ruta.clone();
    m.project.base_commit = base;
    m.budget.as_mut().unwrap().max_provider_invocations = presupuesto;
    m.turno.tope_invocaciones = tope;
    let plan = crate::planificacion_fases::FasePrevista {
        id: "1".into(), pasos: (0..pasos).map(|n| format!("Paso {n}")).collect(), ..Default::default()
    };
    m.datos_proyecto = Some(serde_json::json!({"plan_fase": plan}));
    assert!(crate::chat_nuevo::activo(&data));
    if !activo {
        crate::chat_nuevo::guardar(&data, false).unwrap();
        assert!(!crate::chat_nuevo::activo(&data));
    }
    let doble = Ejecutor { repo: fase.ruta(), conducta, pasos, activo,
        llamadas: RefCell::default(), sesiones: Cell::new(0) };
    let resultado = ejecutar_mision_s0(&m, &doble);
    fase.eliminar_todo(&data);
    fs::remove_dir_all(data).unwrap();
    assert_eq!(resultado.reason, motivo, "{resultado:?}");
    assert_eq!(resultado.cycles, 1);
    assert_eq!(doble.sesiones.get(), sesiones);
    let mut esperadas = vec!["supervisor"];
    esperadas.extend(std::iter::repeat_n("implementación", sesiones));
    if motivo == "AUDITOR_PASS" { esperadas.extend(["pruebas", "auditoría"]); }
    assert_eq!(*doble.llamadas.borrow(), esperadas);
    assert_eq!(resultado.provider_invocations, 1 + sesiones as u32 + u32::from(motivo == "AUDITOR_PASS"));
}

#[test]
fn continua_con_relevo_y_luego_prueba_y_audita_una_vez() {
    correr(Conducta::Coopera, 3, 5, None, true, "codex", 3, "AUDITOR_PASS");
}

#[test]
fn agente_que_ignora_la_senal_y_termina_todo_sigue_a_pruebas() {
    correr(Conducta::Ignora, 3, 10, None, true, "codex", 1, "AUDITOR_PASS");
}

#[test]
fn sin_avance_nuevo_o_sin_notas_de_la_sesion_no_abre_otro_chat() {
    correr(Conducta::SinAvance, 8, 10, None, true, "codex", 2, "AUDITOR_PASS");
    correr(Conducta::SinNotas, 8, 10, None, true, "codex", 1, "AUDITOR_PASS");
}

#[test]
fn archivos_nuevos_sin_completar_un_paso_abren_otro_chat_hasta_el_tope() {
    correr(Conducta::PasoParcial, 8, 20, None, true, "codex", 6, "AUDITOR_PASS");
}

#[test]
fn abre_como_maximo_seis_sesiones() {
    correr(Conducta::Coopera, 12, 20, None, true, "codex", 6, "AUDITOR_PASS");
}

#[test]
fn presupuesto_justo_reserva_la_auditoria_y_respeta_el_tope_del_operador() {
    correr(Conducta::Coopera, 8, 3, None, true, "codex", 1, "AUDITOR_PASS");
    correr(Conducta::Coopera, 8, 10, Some(4), true, "codex", 2, "AUDITOR_PASS");
}

#[test]
fn cuota_en_la_segunda_sesion_conserva_el_resultado_de_cuota() {
    correr(Conducta::Cuota, 8, 10, None, true, "codex", 2, crate::cuota_espera::MOTIVO_CUOTA_AGOTADA);
}

#[test]
fn cancelacion_entre_sesiones_detiene_la_fase() {
    correr(Conducta::Cancela, 8, 10, None, true, "codex", 1, "IMPLEMENTER_FAILED");
}

#[test]
fn sin_pasos_sin_ajuste_o_sin_codex_no_se_ofrece_continuacion() {
    correr(Conducta::Coopera, 0, 10, None, true, "codex", 1, "AUDITOR_PASS");
    correr(Conducta::Coopera, 8, 10, None, false, "codex", 1, "AUDITOR_PASS");
    correr(Conducta::Coopera, 8, 10, None, true, "claude", 1, "AUDITOR_PASS");
    correr(Conducta::Coopera, 8, 10, None, true, "antigravity", 1, "AUDITOR_PASS");
}
