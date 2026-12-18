use super::*;
use crate::mission::{AsignacionMision, VeredictoAuditoria};
use crate::mission_orchestration::{
    ejecutar_mision_s0, PlanSupervisor, ProveedorMision, RespuestaAuditor,
    ResultadoPruebasAisladas, SalidaImplementador,
};
use crate::objetivos_store::StorePorOperacion;
use std::fs;
use std::sync::{atomic::{AtomicBool, AtomicUsize, Ordering}, Arc};

#[test]
fn cancelar_fase_persiste_candidato_y_reanudar_lo_entrega_al_nuevo_intento() {
    struct CancelarUnaVez(AtomicUsize);
    impl EjecutorMision for CancelarUnaVez {
        fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> { unreachable!() }
        fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, cancelar: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
            let archivo = Path::new(&m.project.repo).join("candidato.txt");
            if self.0.fetch_add(1, Ordering::SeqCst) == 0 {
                fs::write(archivo, "trabajo cancelado\n").unwrap();
                cancelar.store(true, Ordering::SeqCst);
            } else {
                assert_eq!(fs::read_to_string(archivo).unwrap(), "trabajo cancelado\n");
            }
            Ok(evidencia_fallida(run, m, "RUN_CANCELLED".into()))
        }
    }
    let data = std::env::temp_dir().join(format!("cancelacion-fase-{}", Uuid::new_v4()));
    let repo = data.join("repo");
    let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
    let entrada: crate::objetivos::NuevoObjetivo = serde_json::from_value(json!({
        "titulo":"cancelación", "solicitud_id":Uuid::new_v4().to_string(),
        "politica":{"modo":"supervisado","intentos_totales":3,"intentos_por_agente":3,"sustituciones":0,"estancamiento":3},
        "tareas":[{"id":"fase","criterio":"guardar trabajo", "variantes":[{"agente":"codex", "manifiesto":{
            "schema":"orchestor.mission/v1","objective":"guardar trabajo",
            "project":{"id":"p","repo":repo,"base_commit":base,"test_command":"bun test"},
            "datos_proyecto":{"plan_fase": crate::planificacion_fases::FasePrevista {
                id:"fase".into(), titulo:"guardar trabajo".into(), area:"otro".into(),
                archivos:vec!["candidato.txt".into()], pruebas:vec!["conserva trabajo".into()], ..Default::default()
            }},
            "assignments":[{"id":"a","agent":"codex","write_scope":["candidato.txt"]}],
            "authorized_files":["candidato.txt"],"budget":{"max_provider_invocations":3,"max_repairs":0}
        }}]}]
    })).unwrap();
    let mut obj = entrada.construir();
    obj.pausado = false;
    obj.tareas[0].estado = EstadoTarea::Pendiente;
    obj.tareas[0].intento_aprobado = true;
    let mut store = StorePorOperacion::nuevo(data.clone());
    store.crear(&obj).unwrap();
    let ejecutor = Arc::new(CancelarUnaVez(AtomicUsize::new(0)));
    let misiones = MisionesActivas::nueva(1);
    assert!(super::super::paso_objetivo(&mut store, ejecutor.as_ref(), &data, &misiones, &obj.id).unwrap());
    let cancelada = store.obtener(&obj.id).unwrap().tareas.remove(0);
    let c = cancelada.checkpoint.unwrap();
    assert_eq!(c.archivos_tocados, ["candidato.txt"]);
    assert!(!data.join("fases-worktrees").join(&c.run_id).exists());
    assert!(data.join("fases-meta").join(format!("{}.json", c.run_id)).is_file());
    crate::autonomia::comando(&data, ejecutor.clone(), "reanudar_fase", json!({"id":obj.id,"tarea":"fase","confirmado":true})).unwrap();
    assert!(super::super::paso_objetivo(&mut store, ejecutor.as_ref(), &data, &misiones, &obj.id).unwrap());
    assert_eq!(ejecutor.0.load(Ordering::SeqCst), 2);
    for fase in crate::fases_git::listar_fases(&data) { fase.eliminar_todo(&data); }
    fs::remove_dir_all(data).unwrap();
}

#[derive(Default)]
struct MotorPrueba {
    ejecuciones: AtomicUsize,
    supervisor: AtomicUsize,
    implementador: AtomicUsize,
    pruebas: AtomicUsize,
    auditor: AtomicUsize,
}

impl EjecutorMision for MotorPrueba {
    fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        unreachable!("El despacho de fases usa el manifiesto")
    }

    fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        self.ejecuciones.fetch_add(1, Ordering::SeqCst);
        let ruta = Path::new(&m.project.repo);
        assert_eq!(crate::safe_git::git_seguro(ruta, &["branch", "--show-current"])?, crate::fases_git::nombre_rama(run));
        let res = ejecutar_mision_s0(m, &ProveedorPrueba(self, ruta));
        let mut ev = evidencia_fallida(run, m, String::new());
        ev.status = res.status;
        ev.reason = Some(res.reason);
        ev.error = res.error;
        ev.changed_files = res.changed_files;
        ev.provider_invocations = res.provider_invocations;
        ev.audit_verdict = res.audit_verdict.map(|v| format!("{v:?}").to_ascii_uppercase());
        ev.extra["test_output"] = json!(res.test_output);
        Ok(ev)
    }
}

struct ProveedorPrueba<'a>(&'a MotorPrueba, &'a Path);

impl ProveedorMision for ProveedorPrueba<'_> {
    fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> {
        self.0.supervisor.fetch_add(1, Ordering::SeqCst);
        Ok(PlanSupervisor { instrucciones_por_agente: BTreeMap::new() })
    }

    fn implementar(&self, a: &AsignacionMision, _: &str, _: &str, _: u32) -> Result<SalidaImplementador, String> {
        self.0.implementador.fetch_add(1, Ordering::SeqCst);
        fs::write(self.1.join("candidato.txt"), "resultado del implementador").unwrap();
        Ok(SalidaImplementador { archivos_modificados: a.write_scope.clone(), exit_code: 0 })
    }

    fn correr_pruebas(&self, archivos: &[String]) -> Result<ResultadoPruebasAisladas, String> {
        assert_eq!(archivos, ["candidato.txt"]);
        assert_eq!(fs::read_to_string(self.1.join("candidato.txt")).unwrap(), "resultado del implementador");
        match self.0.pruebas.fetch_add(1, Ordering::SeqCst) {
            0 => Err("AUDITOR_DIFF_UNAVAILABLE: no se pudo leer la diferencia".into()),
            _ => Err("TESTS_COMMAND_EMPTY".into()),
        }
    }

    fn auditar(&self, archivos: &[String], pruebas: &ResultadoPruebasAisladas, _: u32) -> Result<RespuestaAuditor, String> {
        self.0.auditor.fetch_add(1, Ordering::SeqCst);
        assert_eq!(archivos, ["candidato.txt"]);
        assert!(!pruebas.ok);
        assert_eq!(pruebas.output, "pruebas no ejecutables: TESTS_COMMAND_EMPTY");
        Ok(RespuestaAuditor { verdict: VeredictoAuditoria::Pass, findings: vec![] })
    }
}

#[test]
fn fase_con_limite_uno_conserva_el_candidato_y_continua_desde_pruebas() {
    let raiz = std::env::temp_dir().join(format!("despacho-fase-{}", Uuid::new_v4()));
    let (data, repo) = (raiz.join("datos"), raiz.join("repo"));
    let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
    let original = super::super::despacho::identidad_git_fase(&repo);
    fs::write(repo.join("del-usuario.txt"), "cambio local").unwrap();
    let entrada: NuevoObjetivo = serde_json::from_value(json!({
        "solicitud_id": Uuid::new_v4().to_string(), "titulo": "Plan de prueba",
        "politica": Politica { modo: Modo::AutonomoControlado, concurrencia_maxima_fases: 2, ..Politica::default() },
        "tareas": [{"id": "candidato", "criterio": "Crear candidato", "revision_manual": true,
            "variantes": [{"agente":"codex", "manifiesto": {
                "schema":"orchestor.mission/v1", "objective":"Crear candidato",
                "project":{"id":"p", "repo":repo, "base_commit":base},
                "datos_proyecto":{"plan_fase": crate::planificacion_fases::FasePrevista {
                    id: "candidato".into(), titulo: "Crear candidato".into(), area: "otro".into(),
                    archivos: vec!["candidato.txt".into()], pruebas: vec!["Comprobar el candidato".into()],
                    ..Default::default()
                }},
                "authorized_files":["candidato.txt"],
                "assignments":[{"id":"a","agent":"codex","write_scope":["candidato.txt"]}],
                "budget":{"max_provider_invocations":3,"max_repairs":0}
            }}]}]
    })).unwrap();
    let obj = entrada.construir();
    let mut store = StorePorOperacion::nuevo(data.clone());
    store.crear(&obj).unwrap();
    let ejecutor = Arc::new(MotorPrueba::default());
    let misiones = MisionesActivas::nueva(1);
    assert_eq!(limite_efectivo(&obj, &misiones), 1);
    let reanudar = || crate::autonomia::comando(&data, ejecutor.clone(), "reanudar_fase",
        json!({"id": obj.id, "tarea": "candidato", "confirmado":true})).unwrap();
    let paso = |store: &mut StorePorOperacion| super::super::paso_objetivo(store, ejecutor.as_ref(), &data, &misiones, &obj.id).unwrap();

    crate::autonomia::comando(&data, ejecutor.clone(), "continuar",
        json!({"id":obj.id,"confirmado":true,"plan_aprobado":true})).unwrap();
    assert!(paso(&mut store));
    let primero = store.obtener(&obj.id).unwrap().tareas.remove(0);
    let c = primero.checkpoint.unwrap();
    assert_eq!(primero.estado, EstadoTarea::EsperandoAprobacion);
    assert_eq!(c.base_commit, base);
    assert_eq!(c.archivos_tocados, ["candidato.txt"]);
    let worktrees = crate::fases_git::listar_fases(&data);
    assert_eq!(worktrees.len(), 1);
    assert_eq!(worktrees[0].run_id, c.run_id);
    assert!(worktrees[0].ruta().join("candidato.txt").is_file());
    assert!(!repo.join("candidato.txt").exists());
    assert_eq!(super::super::despacho::identidad_git_fase(&repo), original);

    reanudar();
    assert!(paso(&mut store));
    let segundo = store.obtener(&obj.id).unwrap().tareas.remove(0);
    assert_eq!(segundo.estado, EstadoTarea::EsperandoAprobacion);
    assert!(segundo.motivo.contains("pruebas no ejecutables"));
    assert!(segundo.motivo.contains("Auditoría: PASS"));
    assert_eq!(ejecutor.supervisor.load(Ordering::SeqCst), 1);
    assert_eq!(ejecutor.implementador.load(Ordering::SeqCst), 1);
    assert_eq!(ejecutor.pruebas.load(Ordering::SeqCst), 2);
    assert_eq!(ejecutor.auditor.load(Ordering::SeqCst), 1);
    let ruta = crate::objetivo_resultado::ruta_resultado(&data, segundo.mision.as_deref().unwrap()).unwrap();
    let ev: EvidenciaCorrida = serde_json::from_slice(&fs::read(ruta).unwrap()).unwrap();
    assert_eq!(ev.audit_verdict.as_deref(), Some("PASS"));
    assert_ne!(ev.status, "VERIFIED");

    let fase = crate::fases_git::listar_fases(&data).pop().unwrap();
    assert_ne!(fase.run_id, c.run_id);
    assert!(!worktrees[0].ruta().exists());
    fase.quitar_worktree();
    reanudar();
    assert!(paso(&mut store));
    let sin_copia = store.obtener(&obj.id).unwrap().tareas.remove(0);
    assert!(sin_copia.checkpoint.is_some(), "Se reconstruye desde los parches guardados");
    assert_eq!(ejecutor.ejecuciones.load(Ordering::SeqCst), 3);
    assert_eq!(fs::read_to_string(repo.join("del-usuario.txt")).unwrap(), "cambio local");
    assert_eq!(crate::safe_git::archivos_modificados(&repo).unwrap(), ["del-usuario.txt"]);
    fase.eliminar_todo(&data);
    for restante in crate::fases_git::listar_fases(&data) { restante.eliminar_todo(&data); }
    assert!(crate::fases_git::listar_fases(&data).is_empty());
    assert!(crate::safe_git::git_seguro(&repo, &["branch", "--list", "castor/fase/*"]).unwrap().is_empty());
    fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn corte_por_cuota_entrega_relevo_al_sustituto_y_a_su_reparacion() {
    const HALLAZGOS: [&str; 2] = ["corregir el candidato", "completar la entrega"];
    struct Ejecutor;
    struct Sesion<'a> {
        repo: &'a Path,
        run: &'a str,
    }

    impl EjecutorMision for Ejecutor {
        fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
            unreachable!()
        }

        fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
            let resultado = ejecutar_mision_s0(m, &Sesion { repo: Path::new(&m.project.repo), run });
            let mut evidencia = evidencia_fallida(run, m, resultado.error.unwrap_or_default());
            evidencia.status = resultado.status;
            evidencia.reason = Some(resultado.reason);
            evidencia.changed_files = resultado.changed_files;
            evidencia.provider_invocations = resultado.provider_invocations;
            evidencia.audit_verdict = resultado.audit_verdict.map(|v| format!("{v:?}").to_ascii_uppercase());
            Ok(evidencia)
        }
    }

    impl ProveedorMision for Sesion<'_> {
        fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> {
            Ok(PlanSupervisor { instrucciones_por_agente: Default::default() })
        }

        fn implementar(&self, a: &AsignacionMision, _: &str, prompt: &str, ciclo: u32) -> Result<SalidaImplementador, String> {
            let candidato = self.repo.join("candidato.txt");
            let notas = self.repo.join(crate::relevo_fase::ARCHIVO);
            assert!(prompt.contains(".quimera/estado.md"));
            assert!(prompt.contains("al terminar cada paso"));
            if a.agent == "codex" {
                fs::write(&candidato, "trabajo parcial").unwrap();
                fs::create_dir_all(notas.parent().unwrap()).unwrap();
                fs::write(&notas, "Hecho: descubrimiento del primer agente").unwrap();
                return Err("CUOTA_AGOTADA: codex; cuota de prueba".into());
            }
            assert!(prompt.contains("Continúa desde ahí sin reescribir lo que ya sirve"));
            assert!(prompt.contains("los archivos pueden haber cambiado"));
            assert!(!notas.exists());
            let data = self.repo.parent().unwrap().parent().unwrap();
            let copia = crate::relevo_fase::Relevo::leer(data, self.run)
                .unwrap().para_prompt().unwrap();
            assert!(copia.contains("\"notas_heredadas\": true"));
            if a.agent == "claude" {
                assert!(prompt.contains("descubrimiento del primer agente"));
                assert!(copia.contains("descubrimiento del primer agente"));
                return Err("CUOTA_AGOTADA: claude; cuota de prueba".into());
            }
            assert_eq!(a.agent, "antigravity");
            if ciclo == 0 {
                assert_eq!(fs::read_to_string(&candidato).unwrap(), "trabajo parcial");
                assert!(prompt.contains("descubrimiento del primer agente"));
                assert!(prompt.contains("CUOTA_AGOTADA"));
                assert!(prompt.contains("candidato.txt"));
                fs::create_dir_all(notas.parent().unwrap()).unwrap();
                fs::write(&notas, "Hallazgos: descubrimiento del sustituto").unwrap();
            } else {
                assert!(prompt.contains("descubrimiento del sustituto"));
                assert!(!prompt.contains("descubrimiento del primer agente"));
                assert!(prompt.contains(HALLAZGOS[(ciclo - 1) as usize]));
                assert!(copia.contains("descubrimiento del sustituto"));
                if ciclo == 1 {
                    fs::write(&notas, [0xff]).unwrap();
                }
            }
            fs::write(&candidato, format!("versión {ciclo}")).unwrap();
            Ok(SalidaImplementador { archivos_modificados: vec!["candidato.txt".into()], exit_code: 0 })
        }

        fn correr_pruebas(&self, _: &[String]) -> Result<ResultadoPruebasAisladas, String> {
            Ok(ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: String::new() })
        }

        fn auditar(&self, archivos: &[String], _: &ResultadoPruebasAisladas, ciclo: u32) -> Result<RespuestaAuditor, String> {
            assert_eq!(archivos, ["candidato.txt"]);
            if ciclo < 2 {
                return Ok(RespuestaAuditor { verdict: VeredictoAuditoria::Repair, findings: vec![
                    crate::mission_orchestration::HallazgoAuditor {
                        file: "candidato.txt".into(), message: HALLAZGOS[ciclo as usize].into(), severity: Some("high".into()),
                    }
                ] });
            }
            Ok(RespuestaAuditor { verdict: VeredictoAuditoria::Pass, findings: vec![] })
        }
    }

    let raiz = std::env::temp_dir().join(format!("relevo-cuota-{}", Uuid::new_v4()));
    let (data, repo) = (raiz.join("datos"), raiz.join("repo"));
    let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
    let variantes: Vec<_> = ["codex", "claude", "antigravity"].into_iter().map(|agente| json!({"agente":agente, "manifiesto":{
        "schema":"orchestor.mission/v1", "objective":"Crear candidato",
        "project":{"id":"p", "repo":repo, "base_commit":base},
        "datos_proyecto":{"plan_fase": crate::planificacion_fases::FasePrevista {
            id: "candidato".into(), titulo: "Crear candidato".into(), area: "otro".into(),
            archivos: vec!["candidato.txt".into()], ..Default::default()
        }},
        "authorized_files":["candidato.txt"],
        "assignments":[{"id":"a","agent":agente,"write_scope":["candidato.txt"]}],
        "budget":{"max_provider_invocations":7,"max_repairs":2}
    }})).collect();
    let entrada: NuevoObjetivo = serde_json::from_value(json!({
        "solicitud_id":Uuid::new_v4().to_string(), "titulo":"Relevo por cuota",
        "politica":Politica { modo: Modo::AutonomoControlado, sustituciones: 2, ..Politica::default() },
        "tareas":[{"id":"candidato","criterio":"Crear candidato","variantes":variantes}]
    })).unwrap();
    let mut obj = entrada.construir();
    obj.pausado = false;
    obj.tareas[0].estado = EstadoTarea::Pendiente;
    obj.tareas[0].intento_aprobado = true;
    let mut store = StorePorOperacion::nuevo(data.clone());
    store.crear(&obj).unwrap();
    let misiones = MisionesActivas::nueva(1);
    assert!(super::super::paso_objetivo(&mut store, &Ejecutor, &data, &misiones, &obj.id).unwrap());
    for _ in 0..2 {
        if store.obtener(&obj.id).unwrap().tareas[0].estado != EstadoTarea::Pendiente { break; }
        assert!(super::super::paso_objetivo(&mut store, &Ejecutor, &data, &misiones, &obj.id).unwrap());
    }
    let tarea = store.obtener(&obj.id).unwrap().tareas.remove(0);
    assert_eq!(tarea.estado, EstadoTarea::Verificada, "{}", tarea.motivo);
    assert_eq!(tarea.historial_misiones.len(), 3);
    assert_eq!(tarea.variante, 2);
    assert!(crate::relevo_fase::Relevo::leer(&data, &tarea.historial_misiones[0]).is_some());
    for fase in crate::fases_git::listar_fases(&data) { fase.eliminar_todo(&data); }
    fs::remove_dir_all(raiz).unwrap();
}
