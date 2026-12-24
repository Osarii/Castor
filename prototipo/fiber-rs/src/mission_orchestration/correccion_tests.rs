use super::{super::*, JUNTAR_NOTAS, MODO, RETOMADA};
use crate::chat_nuevo::Sesion as Chat;
use std::cell::RefCell;
use std::{fs, path::Path};

#[derive(Clone, Copy, PartialEq)]
enum Cierre {
    /// Resuelve todo sin llegar al umbral.
    Corta,
    /// Llega al umbral y declara puntos pendientes en cada sesión.
    SiemprePendiente,
    /// Llega al umbral con todo resuelto.
    TodoResuelto,
    /// Declara pendientes sin haber cambiado nada.
    SinCambios,
}

struct Doble<'a> {
    repo: &'a Path,
    cierre: Cierre,
    hallazgos: Vec<HallazgoAuditor>,
    falla_pruebas: bool,
    /// (corrección, ciclo, consigna) de cada sesión de escritura.
    sesiones: RefCell<Vec<(bool, u32, String)>>,
}

impl Doble<'_> {
    fn correcciones(&self) -> Vec<String> {
        self.sesiones.borrow().iter().filter(|s| s.0).map(|s| s.2.clone()).collect()
    }

    fn escribir(&self, ruta: &str, texto: &str) {
        let ruta = self.repo.join(ruta);
        fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        fs::write(ruta, texto).unwrap();
    }
}

impl ProveedorMision for Doble<'_> {
    fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> {
        Ok(PlanSupervisor { instrucciones_por_agente: BTreeMap::from([("principal".into(), "PLAN ORIGINAL".into())]) })
    }

    fn implementar(&self, _: &AsignacionMision, _: &str, _: &str, _: u32) -> Result<SalidaImplementador, String> {
        unreachable!()
    }

    fn implementar_sesion(&self, _: &AsignacionMision, _: &str, prompt: &str, ciclo: u32, _: Option<&Chat>) -> Result<SalidaImplementador, String> {
        self.sesiones.borrow_mut().push((false, ciclo, prompt.into()));
        self.escribir("src/a.js", "const MARCA_DEL_DIFF = 1;\n");
        self.escribir("src/otro.js", "const NO_SENALADO = 1;\n");
        self.escribir("src/grande.js", &"const relleno = 1;\n".repeat(2_000));
        self.escribir(crate::relevo_fase::ARCHIVO, "Notas de construcción");
        Ok(SalidaImplementador { archivos_modificados: vec!["src/a.js".into(), "src/grande.js".into(), "src/otro.js".into()], exit_code: 0 })
    }

    fn implementar_correccion(&self, _: &AsignacionMision, _: &str, prompt: &str, ciclo: u32, chat: Option<&Chat>) -> Result<SalidaImplementador, String> {
        self.sesiones.borrow_mut().push((true, ciclo, prompt.into()));
        let n = self.sesiones.borrow().len();
        assert!(!self.repo.join(".quimera/correccion.json").exists(), "Cada sesión empieza sin pendientes heredados");
        assert!(!self.repo.join(".quimera/cerrar-sesion").exists());
        if let Some(chat) = chat.filter(|_| self.cierre != Cierre::Corta) {
            chat.comenzar(prompt);
            for _ in 0..40 {
                chat.observar(&serde_json::json!({"type": "item.completed", "item": {
                    "type": "command_execution", "command": "probar", "aggregated_output": "x".repeat(4_000)}}).to_string());
            }
            assert_eq!(self.repo.join(".quimera/cerrar-sesion").exists(), chat.puede_pedir_cierre);
        }
        self.escribir(crate::relevo_fase::ARCHIVO, &format!("Notas de la sesión {n}"));
        if matches!(self.cierre, Cierre::SiemprePendiente | Cierre::SinCambios) {
            self.escribir(".quimera/correccion.json", r#"{"pendientes":["el segundo punto"]}"#);
        }
        if self.cierre == Cierre::SinCambios {
            return Ok(SalidaImplementador { archivos_modificados: vec![], exit_code: 0 });
        }
        self.escribir("src/a.js", &format!("const MARCA_DEL_DIFF = {n};\n"));
        Ok(SalidaImplementador { archivos_modificados: vec!["src/a.js".into()], exit_code: 0 })
    }

    fn hay_presupuesto_para_auditar(&self, disponibles: u32) -> bool { disponibles > 0 }

    fn correr_pruebas(&self, _: &[String]) -> Result<ResultadoPruebasAisladas, String> {
        if self.falla_pruebas && self.correcciones().is_empty() {
            return Ok(ResultadoPruebasAisladas { ok: false, passed: 0, failed: 1, output: "(fail) src/a.js: suma mal\n1 fail".into() });
        }
        Ok(ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: "1 pass".into() })
    }

    fn auditar(&self, _: &[String], _: &ResultadoPruebasAisladas, _: u32) -> Result<RespuestaAuditor, String> {
        let pendiente = self.correcciones().is_empty();
        Ok(RespuestaAuditor {
            verdict: if pendiente { VeredictoAuditoria::Repair } else { VeredictoAuditoria::Pass },
            findings: if pendiente { self.hallazgos.clone() } else { vec![] },
        })
    }
}

fn hallazgo(file: &str, message: &str) -> HallazgoAuditor {
    HallazgoAuditor { file: file.into(), message: message.into(), severity: Some("high".into()) }
}

struct Caso {
    cierre: Cierre,
    presupuesto: u32,
    agente: &'static str,
    falla_pruebas: bool,
    retomada: bool,
}

impl Default for Caso {
    fn default() -> Self {
        Self { cierre: Cierre::Corta, presupuesto: 20, agente: "codex", falla_pruebas: false, retomada: false }
    }
}

fn correr(caso: Caso) -> (ResultadoMisionS0, Vec<(bool, u32, String)>) {
    let data = std::env::temp_dir().join(format!("fase-correccion-{}", uuid::Uuid::new_v4()));
    let repo = data.join("repo");
    let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
    let run = uuid::Uuid::new_v4().to_string();
    let fase = crate::fases_git::FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
    let alcance = serde_json::json!(["src/a.js", "src/grande.js", "src/otro.js"]);
    let plan = crate::planificacion_fases::FasePrevista { id: "1".into(), pasos: vec!["Paso 0".into(), "Paso 1".into()], ..Default::default() };
    let m: ManifiestoMision = serde_json::from_value(serde_json::json!({
        "schema": "orchestor.mission/v1", "name": null, "objective": "Construir la fase",
        "project": {"id": "p", "repo": fase.ruta, "base_commit": base, "test_command": "bun test"},
        "assignments": [{"id": "principal", "agent": caso.agente, "write_scope": alcance}],
        "authorized_files": alcance,
        "budget": {"max_provider_invocations": caso.presupuesto, "max_repairs": 2},
        "datos_proyecto": {"plan_fase": plan},
    })).unwrap();
    let doble = Doble {
        repo: fase.ruta(), cierre: caso.cierre, falla_pruebas: caso.falla_pruebas, sesiones: RefCell::default(),
        hallazgos: vec![
            hallazgo("src/a.js", &format!("{} FINAL_LARGO", "á".repeat(2_500))),
            hallazgo("src/grande.js", "Falta validar el lote. FINAL_SEGUNDO"),
        ],
    };
    if caso.retomada {
        doble.escribir("src/a.js", "const PREVIO = 1;\n");
        let mut relevo = crate::relevo_fase::Relevo::default();
        doble.escribir(crate::relevo_fase::ARCHIVO, "Todo quedó hecho");
        relevo.capturar(fase.ruta(), Some("codex"));
        relevo.guardar(&data, &run).unwrap();
    }
    let resultado = ejecutar_mision_s0(&m, &doble);
    let sesiones = doble.sesiones.borrow().clone();
    fase.eliminar_todo(&data);
    fs::remove_dir_all(data).unwrap();
    (resultado, sesiones)
}

#[test]
fn la_correccion_recibe_todos_los_hallazgos_y_solo_el_diff_senalado() {
    let (resultado, sesiones) = correr(Caso::default());
    assert_eq!(resultado.reason, "AUDITOR_PASS", "{resultado:?}");
    assert_eq!(sesiones.len(), 2);
    let (correccion, ciclo, prompt) = &sesiones[1];
    assert!(*correccion && *ciclo == 1);
    assert!(prompt.starts_with(MODO));
    assert!(prompt.contains("PLAN ORIGINAL"));
    assert!(prompt.contains("FINAL_LARGO") && prompt.contains("FINAL_SEGUNDO"));
    assert!(prompt.contains("+const MARCA_DEL_DIFF"));
    assert!(!prompt.contains("NO_SENALADO"));
    // Un parche que no entra completo se nombra, nunca se corta.
    assert!(!prompt.contains("const relleno"));
    assert!(prompt.contains("no se adjuntan por su tamaño") && prompt.contains("src/grande.js."));
    assert!(prompt.contains("una sola vez, al terminar") && !prompt.contains("al terminar cada paso"));
    assert!(prompt.contains("Notas de construcción"));
}

#[test]
fn la_correccion_larga_sigue_en_un_solo_chat_nuevo_y_no_entra_en_ciclo() {
    let (resultado, sesiones) = correr(Caso { cierre: Cierre::SiemprePendiente, ..Default::default() });
    assert_eq!(resultado.reason, "AUDITOR_PASS", "{resultado:?}");
    // El límite de correcciones no cambia: ambas sesiones pertenecen al mismo ciclo.
    assert_eq!(sesiones.iter().map(|s| (s.0, s.1)).collect::<Vec<_>>(), [(false, 0), (true, 1), (true, 1)]);
    assert_eq!(resultado.cycles, 2);
    assert_eq!(resultado.provider_invocations, 1 + 3 + 2);
    let segunda = &sesiones[2].2;
    assert!(segunda.contains("FINAL_LARGO") && segunda.contains("FINAL_SEGUNDO"));
    assert!(segunda.contains("Notas de la sesión 2"));
}

#[test]
fn sin_pendientes_sin_cambios_o_sin_codex_no_abre_otro_chat() {
    let (_, sesiones) = correr(Caso { cierre: Cierre::TodoResuelto, ..Default::default() });
    assert_eq!(sesiones.len(), 2);
    let (resultado, sesiones) = correr(Caso { cierre: Cierre::SinCambios, ..Default::default() });
    assert_eq!((resultado.reason.as_str(), sesiones.len()), ("REPAIR_NO_CHANGES", 2));
    for agente in ["claude", "antigravity"] {
        let (resultado, sesiones) = correr(Caso { cierre: Cierre::SiemprePendiente, agente, ..Default::default() });
        assert_eq!((resultado.reason.as_str(), sesiones.len()), ("AUDITOR_PASS", 2));
        assert!(!sesiones[1].2.contains(crate::chat_nuevo::CONSIGNA_CORRECCION));
        assert!(!sesiones[0].2.contains(JUNTAR_NOTAS));
        assert!(sesiones[1].2.contains(crate::relevo_fase::CONSIGNA));
    }
}

#[test]
fn el_chat_nuevo_no_gasta_las_invocaciones_de_las_correcciones_restantes() {
    // Supervisor, construcción, auditoría y corrección usan 4. Quedan 1 auditoría y 2 para otro ciclo.
    let (resultado, sesiones) = correr(Caso { cierre: Cierre::SiemprePendiente, presupuesto: 7, ..Default::default() });
    assert_eq!((resultado.reason.as_str(), sesiones.len()), ("AUDITOR_PASS", 2));
    let (_, sesiones) = correr(Caso { cierre: Cierre::SiemprePendiente, presupuesto: 8, ..Default::default() });
    assert_eq!(sesiones.len(), 3);
}

#[test]
fn el_fallo_de_pruebas_tambien_se_corrige_con_la_consigna_corta() {
    let (resultado, sesiones) = correr(Caso { falla_pruebas: true, ..Default::default() });
    assert_eq!(resultado.reason, "AUDITOR_PASS", "{resultado:?}");
    assert!(sesiones[1].0);
    assert!(sesiones[1].2.contains("(fail) src/a.js: suma mal"));
    assert!(sesiones[1].2.contains("+const MARCA_DEL_DIFF"));
}

#[test]
fn una_fase_retomada_no_repite_la_verificacion_y_una_nueva_no_cambia() {
    let (resultado, sesiones) = correr(Caso { retomada: true, ..Default::default() });
    assert_eq!(resultado.reason, "AUDITOR_PASS", "{resultado:?}");
    assert!(!sesiones[0].0);
    assert!(sesiones[0].2.contains(RETOMADA) && sesiones[0].2.contains("Todo quedó hecho"));
    let (_, sesiones) = correr(Caso::default());
    assert!(!sesiones[0].2.contains(RETOMADA) && sesiones[0].2.starts_with("PLAN ORIGINAL"));
}
