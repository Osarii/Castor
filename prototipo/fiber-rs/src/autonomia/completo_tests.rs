use super::*;
use crate::objetivos_store::StorePorOperacion;
use crate::permisos::ModoPermisos;
use crate::safe_git::{archivos_modificados, git_seguro, head_sha};
use std::{fs, path::PathBuf, sync::{Arc, atomic::AtomicBool}};
use crate::mission::{AsignacionMision, VeredictoAuditoria};
use crate::mission_orchestration::{
    ejecutar_mision_s0, PlanSupervisor, ProveedorMision, RespuestaAuditor,
    ResultadoPruebasAisladas, SalidaImplementador, MOTIVO_FALLO_PRUEBAS,
};

struct Simulado<F>(F);

impl<F> EjecutorMision for Simulado<F>
where F: Fn(&ManifiestoMision) + Send + Sync {
    fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        unreachable!()
    }

    fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        assert_eq!(head_sha(Path::new(&m.project.repo))?, m.project.base_commit);
        (self.0)(m);
        let mut evidencia = evidencia_fallida(run, m, String::new());
        evidencia.status = "VERIFIED".into();
        evidencia.audit_verdict = Some("PASS".into());
        evidencia.changed_files = m.authorized_files.clone();
        evidencia.reason = None;
        evidencia.error = None;
        Ok(evidencia)
    }
}

struct Entorno { raiz: PathBuf, repo: PathBuf, data: PathBuf }

impl Entorno {
    fn nuevo() -> Self {
        let raiz = std::env::temp_dir().join(format!("completo-{}", Uuid::new_v4()));
        let repo = raiz.join("repo");
        crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let data = raiz.join("datos");
        Self { raiz, repo, data }
    }

    fn commit(&self, ruta: &str, contenido: &str) -> String {
        fs::write(self.repo.join(ruta), contenido).unwrap();
        git_seguro(&self.repo, &["add", "--", ruta]).unwrap();
        git_seguro(&self.repo, &["commit", "-m", contenido]).unwrap();
        head_sha(&self.repo).unwrap()
    }

    fn crear(&self, permisos: ModoPermisos, fases: &[(&str, &str, &[&str])]) -> (StorePorOperacion, Objetivo) {
        let base = head_sha(&self.repo).unwrap();
        let tareas = fases.iter().map(|(id, archivo, deps)| json!({
            "id": id, "criterio": id, "depende_de": deps, "revision_manual": true,
            "variantes": [{ "agente": "codex", "manifiesto": {
                "schema": "orchestor.mission/v1", "objective": id,
                "project": {"id": "proyecto", "repo": self.repo, "base_commit": base, "test_command": "true"},
                "authorized_files": [archivo],
                "assignments": [{"id": "a", "agent": "codex", "write_scope": [archivo]}],
                "datos_proyecto": {"plan_fase": {
                    "id": id, "titulo": id, "area": "otro", "archivos": [archivo], "pruebas": ["Comprueba el resultado"]
                }}
            }}]
        })).collect::<Vec<_>>();
        let mut entrada: NuevoObjetivo = serde_json::from_value(json!({
            "solicitud_id": Uuid::new_v4().to_string(), "titulo": "Plan",
            "politica": Politica { permisos: Some(permisos), modo: Modo::AutonomoControlado,
                concurrencia_maxima_fases: 2, ..Default::default() },
            "tareas": tareas
        })).unwrap();
        crate::permisos::aplicar(&mut entrada, true).unwrap();
        let mut o = entrada.construir();
        o.autorizar_plan_inicial().unwrap();
        o.pausado = false;
        let mut store = StorePorOperacion::nuevo(self.data.clone());
        store.crear(&o).unwrap();
        (store, o)
    }

    fn paso(&self, store: &mut StorePorOperacion, motor: &dyn EjecutorMision, id: &str, limite: usize) -> bool {
        super::super::paso_objetivo(store, motor, &self.data, &MisionesActivas::nueva(limite), id).unwrap()
    }
}

impl Drop for Entorno {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.raiz); }
}

fn escribir(m: &ManifiestoMision) {
    fs::write(Path::new(&m.project.repo).join(&m.authorized_files[0]), &m.objective).unwrap();
}

const FALLO_SIMULADO: &str = "test contrato_anterior ... FAILED";
const FASES_PRUEBAS: &[(&str, &str, &[&str])] = &[("candidato", "uno.txt", &[]), ("independiente", "dos.txt", &[])];

struct MotorPruebas { falla_siempre: bool }

impl EjecutorMision for MotorPruebas {
    fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        unreachable!()
    }

    fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        let res = ejecutar_mision_s0(m, &CandidatoEnPruebas { m, falla_siempre: self.falla_siempre });
        let mut evidencia = evidencia_fallida(run, m, String::new());
        evidencia.status = res.status;
        evidencia.reason = Some(res.reason);
        evidencia.error = res.error;
        evidencia.changed_files = res.changed_files;
        evidencia.audit_verdict = res.audit_verdict.map(|v| format!("{v:?}").to_ascii_uppercase());
        evidencia.receipts = serde_json::from_value(json!([{
            "agent":"codex", "role":"implementer", "executable":"simulado", "exit_code":0, "termination":"CLEAN"
        }])).unwrap();
        evidencia.extra = json!({
            "cycles": res.cycles, "test_output": res.test_output, "failed_test_output": res.failed_test_output
        });
        Ok(evidencia)
    }
}

struct CandidatoEnPruebas<'a> { m: &'a ManifiestoMision, falla_siempre: bool }

impl ProveedorMision for CandidatoEnPruebas<'_> {
    fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> {
        Ok(PlanSupervisor { instrucciones_por_agente: BTreeMap::new() })
    }

    fn implementar(&self, a: &AsignacionMision, _: &str, instrucciones: &str, ciclo: u32) -> Result<SalidaImplementador, String> {
        let archivo = Path::new(&self.m.project.repo).join(&a.write_scope[0]);
        if ciclo > 0 {
            assert!(archivo.exists(), "la reparación usa el mismo worktree");
            assert!(instrucciones.contains(FALLO_SIMULADO));
        }
        let corregido = instrucciones.contains(FALLO_SIMULADO) || instrucciones.contains(MOTIVO_FALLO_PRUEBAS);
        if instrucciones.contains(MOTIVO_FALLO_PRUEBAS) {
            assert_eq!(fs::read_to_string(&archivo).unwrap(), "checkpoint anterior");
        }
        fs::write(&archivo, if corregido { "corregido" } else { "por comprobar" }).unwrap();
        Ok(SalidaImplementador { archivos_modificados: a.write_scope.clone(), exit_code: 0 })
    }

    fn correr_pruebas(&self, archivos: &[String]) -> Result<ResultadoPruebasAisladas, String> {
        let archivo = Path::new(&self.m.project.repo).join(&archivos[0]);
        let ok = self.m.objective != "candidato" || (!self.falla_siempre && fs::read_to_string(archivo).unwrap() == "corregido");
        Ok(ResultadoPruebasAisladas {
            ok, passed: u32::from(ok), failed: u32::from(!ok),
            output: if ok { "test contrato_vigente ... ok" } else { FALLO_SIMULADO }.into(),
        })
    }

    fn auditar(&self, _: &[String], pruebas: &ResultadoPruebasAisladas, _: u32) -> Result<RespuestaAuditor, String> {
        assert!(pruebas.ok);
        Ok(RespuestaAuditor { verdict: VeredictoAuditoria::Pass, findings: vec![] })
    }
}

fn evidencia_pruebas(e: &Entorno, run: &str) -> EvidenciaCorrida {
    let ruta = crate::objetivo_resultado::ruta_resultado(&e.data, run).unwrap();
    serde_json::from_slice(&fs::read(ruta).unwrap()).unwrap()
}

#[test]
fn repara_o_reintenta_segun_el_modo_y_conserva_la_salida() {
    for (modo, intentos, ciclos) in [(ModoPermisos::Completo, 1, 2), (ModoPermisos::Estricto, 2, 1)] {
        let e = Entorno::nuevo();
        let (mut store, o) = e.crear(modo, &FASES_PRUEBAS[..1]);
        assert!(e.paso(&mut store, &MotorPruebas { falla_siempre: false }, &o.id, 1));
        let finalizado = store.obtener(&o.id).unwrap();
        let tarea = &finalizado.tareas[0];
        assert!(!finalizado.pausado);
        assert_eq!(tarea.intentos, intentos);
        assert_eq!(tarea.estado, EstadoTarea::Verificada);
        assert!(tarea.integrada_en.is_some());
        let primera = evidencia_pruebas(&e, &tarea.historial_misiones[0]);
        assert_eq!(primera.extra["cycles"], ciclos);
        let clave = if intentos == 1 { "failed_test_output" } else { "test_output" };
        assert_eq!(primera.extra[clave], FALLO_SIMULADO);
    }
}

#[test]
fn agota_reparaciones_e_intentos_sin_detener_la_fase_independiente() {
    let e = Entorno::nuevo();
    let (mut store, o) = e.crear(ModoPermisos::Medio, FASES_PRUEBAS);
    store.cambiar(&o.id, "limites_de_prueba", &mut |o| {
        o.politica.intentos_por_agente = 2;
        o.politica.intentos_totales = 2;
        o.politica.estancamiento = 1;
        Ok(())
    }).unwrap();
    assert!(e.paso(&mut store, &MotorPruebas { falla_siempre: true }, &o.id, 2));
    let finalizado = store.obtener(&o.id).unwrap();
    let tarea = &finalizado.tareas[0];
    assert!(!finalizado.pausado);
    assert_eq!(tarea.estado, EstadoTarea::EsperandoAprobacion);
    assert_eq!(tarea.intentos, 1);
    for run in &tarea.historial_misiones {
        let evidencia = evidencia_pruebas(&e, run);
        assert_eq!(evidencia.extra["cycles"], 2);
        assert_eq!(evidencia.extra["test_output"], FALLO_SIMULADO);
        assert!(evidencia.audit_verdict.is_none());
    }
    assert!(finalizado.tareas[1].integrada_en.is_some());
}

#[test]
fn retoma_el_fallo_legado_desde_su_checkpoint_al_abrir_o_reanudar() {
    for al_abrir in [true, false] {
        let e = Entorno::nuevo();
        let (mut store, o) = e.crear(ModoPermisos::Medio, &FASES_PRUEBAS[..1]);
        let run = Uuid::new_v4().to_string();
        let mut m: ManifiestoMision = serde_json::from_value(o.tareas[0].entrada.variantes[0].manifiesto.clone()).unwrap();
        let fase = FaseWorktree::crear(&e.data, &e.repo, &run, &m.project.base_commit).unwrap();
        m.project.repo.clone_from(&fase.ruta);
        fs::write(fase.ruta().join("uno.txt"), "checkpoint anterior").unwrap();
        let (meta, _) = crate::fase_silencio::metadato_mision(&m).unwrap().unwrap();
        crate::fase_silencio::guardar(&meta, &fase, &m, 3, &PlanSupervisor { instrucciones_por_agente: BTreeMap::new() }).unwrap();
        store.cambiar(&o.id, "despacho_detenido", &mut |o| {
            o.pausado = true;
            let t = &mut o.tareas[0];
            t.estado = EstadoTarea::EsperandoAprobacion;
            t.motivo = MOTIVO_FALLO_PRUEBAS.into();
            t.intentos = 1;
            t.intentos_agente = 1;
            t.mision = Some(run.clone());
            t.historial_misiones.push(run.clone());
            t.checkpoint = crate::fase_silencio::checkpoint(&e.data, &fase)?;
            Ok(())
        }).unwrap();
        let motor = Arc::new(MotorPruebas { falla_siempre: false });
        if al_abrir {
            crate::objetivo_reinicio::recuperar(&mut store, &e.data).unwrap();
            crate::fases_reconciliar::reconciliar(&mut store, &e.data).unwrap();
        } else {
            crate::autonomia::comando(&e.data, motor.clone(), "continuar", json!({"id": o.id, "confirmado": true})).unwrap();
        }
        assert!(e.paso(&mut store, motor.as_ref(), &o.id, 1));
        let finalizado = store.obtener(&o.id).unwrap();
        assert!(!finalizado.pausado);
        assert_eq!(finalizado.tareas[0].intentos, 2);
        assert!(finalizado.tareas[0].integrada_en.is_some());
        assert_eq!(evidencia_pruebas(&e, finalizado.tareas[0].mision.as_deref().unwrap()).extra["cycles"], 1);
    }
}

#[test]
fn cuatro_fases_completas_sin_acciones_humanas() {
    verificar_cuatro_fases(ModoPermisos::Completo);
}

#[test]
fn migra_reservas_y_reanuda_fase_cuatro_desde_su_checkpoint() {
    let e = Entorno::nuevo();
    let (mut store, o) = e.crear(ModoPermisos::Completo, &[("fase-4", "uno.txt", &[])]);
    let run = Uuid::new_v4().to_string();
    let mut m: ManifiestoMision = serde_json::from_value(o.tareas[0].entrada.variantes[0].manifiesto.clone()).unwrap();
    let fase = FaseWorktree::crear(&e.data, &e.repo, &run, &m.project.base_commit).unwrap();
    m.project.repo.clone_from(&fase.ruta);
    fs::write(fase.ruta().join("uno.txt"), "checkpoint anterior").unwrap();
    let (meta, _) = crate::fase_silencio::metadato_mision(&m).unwrap().unwrap();
    crate::fase_silencio::guardar(&meta, &fase, &m, 3, &PlanSupervisor { instrucciones_por_agente: BTreeMap::new() }).unwrap();
    store.cambiar(&o.id, "despacho_detenido", &mut |o| {
        o.pausado = true;
        o.politica.max_invocaciones = Some(600);
        o.invocaciones_reservadas = 576;
        let t = &mut o.tareas[0];
        t.estado = EstadoTarea::EsperandoAprobacion;
        t.motivo = "BLOQUEO: presupuesto de invocaciones agotado".into();
        t.intentos = 2;
        t.intentos_agente = 2;
        t.mision = Some(run.clone());
        t.checkpoint = crate::fase_silencio::checkpoint(&e.data, &fase)?;
        for (id, llamadas) in [(Uuid::new_v4().to_string(), Some(2)), (Uuid::new_v4().to_string(), None), (run.clone(), Some(9))] {
            t.historial_misiones.push(id.clone());
            t.uso_intentos.push(UsoIntento { mision: id, agente: "codex".into(), reservadas: 96,
                reservadas_por_proveedor: Default::default(), uso_observado: llamadas.map(|n| UsoObservado { rtk_tokens_ahorrados: None,
                    invocaciones_por_proveedor: BTreeMap::from([("codex".into(), n)]), duracion_ms: None,
                }),
            });
        }
        Ok(())
    }).unwrap();

    crate::objetivo_reinicio::recuperar(&mut store, &e.data).unwrap();
    crate::fases_reconciliar::reconciliar(&mut store, &e.data).unwrap();
    let recuperado = store.obtener(&o.id).unwrap();
    assert_eq!(recuperado.invocaciones_reservadas, 11);
    assert_eq!(recuperado.tareas[0].estado, EstadoTarea::Pendiente);
    assert_eq!(recuperado.tareas[0].checkpoint.as_ref().unwrap().run_id, run);
    assert!(!recuperado.pausado);
    assert!(e.paso(&mut store, &MotorPruebas { falla_siempre: false }, &o.id, 1));
    assert!(store.obtener(&o.id).unwrap().tareas[0].integrada_en.is_some());
}

#[test]
fn cuatro_fases_en_medio_sin_acciones_humanas() {
    verificar_cuatro_fases(ModoPermisos::Medio);
}

#[test]
fn cuatro_fases_en_estricto_sin_acciones_humanas() {
    verificar_cuatro_fases(ModoPermisos::Estricto);
}

const FASES: &[(&str, &str, &[&str])] = &[
    ("fase-1", "uno.txt", &[]), ("fase-2", "dos.txt", &["fase-1"]),
    ("fase-3", "tres.txt", &[]), ("fase-4", "cuatro.txt", &["fase-2", "fase-3"]),
];

fn verificar_cuatro_fases(modo: ModoPermisos) {
    let e = Entorno::nuevo();
    let suelto = e.repo.join(".serena/project.yml");
    fs::create_dir(suelto.parent().unwrap()).unwrap();
    fs::write(&suelto, "project_name: proyecto\n").unwrap();
    let (mut store, o) = e.crear(modo, FASES);
    if modo == ModoPermisos::Estricto {
        store.cambiar(&o.id, "tope_legado", &mut |o| {
            o.politica.max_fases_por_corrida = Some(1);
            Ok(())
        }).unwrap();
    }
    assert!(o.tareas.iter().all(|t| !t.entrada.revision_manual && !t.intento_aprobado));
    let raices = (std::sync::Mutex::new(0), std::sync::Condvar::new());
    let motor = Simulado(|m: &ManifiestoMision| {
        let ruta = Path::new(&m.project.repo);
        assert!(m.turno.preparacion_automatica);
        assert_eq!(m.turno.permisos, Some(modo));
        if modo != ModoPermisos::Estricto && matches!(m.objective.as_str(), "fase-1" | "fase-3") {
            let mut juntas = raices.0.lock().unwrap();
            *juntas += 1;
            raices.1.notify_all();
            let (_raices, espera) = raices.1.wait_timeout_while(juntas, Duration::from_secs(10), |n| *n < 2).unwrap();
            assert!(!espera.timed_out(), "Las fases independientes deben correr en paralelo");
        }
        if m.objective == "fase-2" { assert!(ruta.join("uno.txt").is_file()); }
        if m.objective == "fase-4" { assert!(ruta.join("dos.txt").is_file() && ruta.join("tres.txt").is_file()); }
        escribir(m);
    });
    assert!(e.paso(&mut store, &motor, &o.id, 2));
    let finalizado = store.obtener(&o.id).unwrap();
    assert_eq!(finalizado.estado(), crate::objetivos::EstadoObjetivo::Verificado);
    assert!(finalizado.tareas.iter().all(|t| t.estado == EstadoTarea::Verificada
        && t.integrada_en.is_some() && t.rama_integracion.as_deref() == Some("main")));
    assert_eq!(finalizado.tareas[3].integrada_en, Some(head_sha(&e.repo).unwrap()));
    assert_eq!(fs::read_to_string(suelto).unwrap(), "project_name: proyecto\n");
    assert_eq!(archivos_modificados(&e.repo).unwrap(), [".serena/project.yml"]);
}

#[test]
fn conflicto_repite_la_fase_sobre_el_head_nuevo() {
    let e = Entorno::nuevo();
    let base = e.commit("compartido.txt", "inicial");
    let (mut store, o) = e.crear(ModoPermisos::Completo, &[("editar", "compartido.txt", &[])]);
    let nueva_base = std::sync::OnceLock::new();
    let motor = Simulado(|m: &ManifiestoMision| {
        if let Some(nueva) = nueva_base.get() {
            assert_eq!(&m.project.base_commit, nueva);
            let ruta = Path::new(&m.project.repo).join("compartido.txt");
            assert_eq!(fs::read_to_string(&ruta).unwrap(), "cambio externo confirmado");
            fs::write(ruta, "cambio externo confirmado\nresultado de la fase").unwrap();
        } else {
            assert_eq!(m.project.base_commit, base);
            nueva_base.set(e.commit("compartido.txt", "cambio externo confirmado")).unwrap();
            escribir(m);
        }
    });
    assert!(e.paso(&mut store, &motor, &o.id, 1));
    let fase = store.obtener(&o.id).unwrap().tareas.remove(0);
    assert_eq!(fase.intentos, 2, "{}", fase.motivo);
    assert_eq!(fase.integrada_en, Some(head_sha(&e.repo).unwrap()));
    assert_eq!(fs::read_to_string(e.repo.join("compartido.txt")).unwrap(), "cambio externo confirmado\nresultado de la fase");
    assert!(archivos_modificados(&e.repo).unwrap().is_empty());
}

#[test]
fn cambios_locales_esperan_y_se_conservan_hasta_el_siguiente_despertar() {
    let e = Entorno::nuevo();
    let base = e.commit("usuario.txt", "original");
    let (mut store, o) = e.crear(ModoPermisos::Completo, &[("fase", "fase.txt", &[]), ("legada", "legada.txt", &["fase"])]);
    store.cambiar(&o.id, "fixture_legacy", &mut |o| {
        let legada = &mut o.tareas[1];
        legada.estado = EstadoTarea::EsperandoAprobacion;
        legada.entrada.revision_manual = true;
        legada.motivo = "BLOQUEO: integre la rama de la dependencia con confirmar_integracion antes de ejecutar esta fase".into();
        Ok(())
    }).unwrap();
    fs::write(e.repo.join("usuario.txt"), "cambio sin confirmar").unwrap();
    let motor = Simulado(escribir);
    assert!(e.paso(&mut store, &motor, &o.id, 1));
    let espera = store.obtener(&o.id).unwrap();
    assert!(crate::fases_integracion::tiene_integracion_pendiente(&espera));
    assert!(espera.tareas[0].motivo.contains("cambios sin confirmar"));
    assert!(espera.tareas[0].motivo.contains("archivos con seguimiento (usuario.txt)"));
    assert_eq!(espera.tareas[0].estado, EstadoTarea::Verificada);
    assert!(espera.tareas[0].integrada_en.is_none());
    assert_eq!(head_sha(&e.repo).unwrap(), base);
    assert_eq!(fs::read_to_string(e.repo.join("usuario.txt")).unwrap(), "cambio sin confirmar");
    assert!(!e.repo.join("fase.txt").exists());
    e.commit("usuario.txt", "cambio sin confirmar");
    e.paso(&mut store, &motor, &o.id, 1);
    assert!(store.obtener(&o.id).unwrap().tareas.iter().all(|t| t.integrada_en.is_some()));
    assert_eq!(fs::read_to_string(e.repo.join("usuario.txt")).unwrap(), "cambio sin confirmar");
}

fn verificar_en_rama(e: &Entorno, tarea: &mut Tarea) {
    let base = head_sha(&e.repo).unwrap();
    let fase = crate::fases_git::FaseWorktree::crear(&e.data, &e.repo, &Uuid::new_v4().to_string(), &base).unwrap();
    let archivo = tarea.entrada.variantes[0].manifiesto["authorized_files"][0].as_str().unwrap();
    let ruta = fase.ruta().join(archivo);
    fs::create_dir_all(ruta.parent().unwrap()).unwrap();
    fs::write(ruta, &tarea.entrada.id).unwrap();
    tarea.estado = EstadoTarea::Verificada;
    tarea.intentos = 1;
    tarea.commit_fase = Some(fase.confirmar("Candidato verificado").unwrap());
    tarea.rama_fase = Some(fase.rama.clone());
    fase.quitar_worktree();
}

#[test]
fn un_suelto_en_choque_espera_sin_repetir_la_fase_y_luego_integra() {
    let e = Entorno::nuevo();
    let base = head_sha(&e.repo).unwrap();
    let (mut store, o) = e.crear(ModoPermisos::Completo, &[("fase", "backend/app.py", &[])]);
    store.cambiar(&o.id, "candidato_verificado", &mut |o| {
        verificar_en_rama(&e, &mut o.tareas[0]);
        Ok(())
    }).unwrap();
    let suelto = e.repo.join("backend/app.py");
    fs::create_dir(suelto.parent().unwrap()).unwrap();
    fs::write(&suelto, "contenido local").unwrap();
    fs::write(e.repo.join("notas.txt"), "apuntes locales").unwrap();

    let motor = Simulado(|_: &ManifiestoMision| panic!("La fase ya se verificó"));
    e.paso(&mut store, &motor, &o.id, 2);
    let fase = store.obtener(&o.id).unwrap().tareas.remove(0);
    assert_eq!(fase.estado, EstadoTarea::Verificada);
    assert!(fase.integrada_en.is_none());
    assert!(fase.motivo.contains("archivos sin seguimiento (backend/app.py)"), "{}", fase.motivo);
    assert!(!fase.motivo.contains("notas.txt"));
    assert_eq!(head_sha(&e.repo).unwrap(), base);
    assert_eq!(fs::read_to_string(&suelto).unwrap(), "contenido local");

    fs::rename(&suelto, e.repo.join("backend/respaldo.py")).unwrap();
    fs::write(e.repo.join(".git/info/exclude"), "backend/\n").unwrap();
    e.paso(&mut store, &motor, &o.id, 2);
    assert_eq!(store.obtener(&o.id).unwrap().tareas[0].motivo, fase.motivo);
    assert_eq!(fs::read_to_string(e.repo.join("backend/respaldo.py")).unwrap(), "contenido local");

    fs::rename(e.repo.join("backend"), e.raiz.join("respaldo")).unwrap();
    e.paso(&mut store, &motor, &o.id, 2);
    let fase = store.obtener(&o.id).unwrap().tareas.remove(0);
    assert!(fase.integrada_en.is_some(), "{}", fase.motivo);
    assert_eq!(fase.intentos, 1);
    assert_eq!(fs::read_to_string(suelto).unwrap(), "fase");
    assert_eq!(archivos_modificados(&e.repo).unwrap(), ["notas.txt"]);
}

#[test]
fn reanudar_migra_un_plan_pausado_como_el_generador_de_publicidad() {
    let e = Entorno::nuevo();
    let (mut store, o) = e.crear(ModoPermisos::Completo, FASES);
    store.cambiar(&o.id, "estado_legado", &mut |o| {
        o.pausado = true;
        verificar_en_rama(&e, &mut o.tareas[0]);
        verificar_en_rama(&e, &mut o.tareas[2]);
        for t in &mut o.tareas { t.entrada.revision_manual = true; }
        let segunda = &mut o.tareas[1];
        segunda.estado = EstadoTarea::EsperandoAprobacion;
        segunda.motivo = "BLOQUEO: integre la rama de la dependencia con confirmar_integracion antes de ejecutar esta fase".into();
        o.tareas[3].motivo = "Revisión manual activa: autoriza el primer intento cuando esté listo.".into();
        Ok(())
    }).unwrap();
    let motor = Simulado(|m: &ManifiestoMision| {
        let repo = Path::new(&m.project.repo);
        assert!(repo.join("uno.txt").is_file());
        assert!(repo.join("tres.txt").is_file());
        if m.objective == "fase-4" { assert!(repo.join("dos.txt").is_file()); }
        else { assert_eq!(m.objective, "fase-2"); }
        escribir(m);
    });
    assert!(!e.paso(&mut store, &motor, &o.id, 1));
    crate::autonomia::comando(&e.data, Arc::new(crate::runner::EjecutorFailClosed),
        "continuar", json!({"id":o.id,"confirmado":true})).unwrap();
    let reanudado = store.obtener(&o.id).unwrap();
    assert!(!reanudado.pausado);
    assert!(reanudado.tareas.iter().all(|t| !t.entrada.revision_manual));
    assert_eq!(reanudado.tareas[1].estado, EstadoTarea::Pendiente);
    assert_eq!(reanudado.tareas[3].motivo, "Pendiente de despacho automático");
    assert!(e.paso(&mut store, &motor, &o.id, 1));
    let finalizado = store.obtener(&o.id).unwrap();
    assert!(finalizado.tareas.iter().all(|t| t.estado == EstadoTarea::Verificada && t.integrada_en.is_some()));
    assert!(finalizado.tareas.iter().all(|t| t.intentos == 1));
}

#[test]
fn arranque_integra_una_fase_verificada_sin_repetirla() {
    let e = Entorno::nuevo();
    let (mut store, o) = e.crear(ModoPermisos::Medio, &FASES[..1]);
    store.cambiar(&o.id, "verificada_antes_del_reinicio", &mut |o| {
        verificar_en_rama(&e, &mut o.tareas[0]);
        Ok(())
    }).unwrap();
    let mut store = StorePorOperacion::nuevo(e.data.clone());
    crate::autonomia::paso(&mut store, &Simulado(|_: &ManifiestoMision| panic!("La entrega ya estaba verificada")),
        &e.data, &MisionesActivas::nueva(1)).unwrap();
    let tarea = store.obtener(&o.id).unwrap().tareas.remove(0);
    assert_eq!(tarea.integrada_en, Some(head_sha(&e.repo).unwrap()));
    assert_eq!(tarea.intentos, 1);
}

#[test]
fn recupera_la_base_faltante_desde_una_dependencia_ya_integrada() {
    let e = Entorno::nuevo();
    let (mut store, o) = e.crear(ModoPermisos::Medio, &FASES[..2]);
    let sha = e.commit("uno.txt", "fase-1");
    store.cambiar(&o.id, "base_legada_faltante", &mut |o| {
        o.tareas[0].estado = EstadoTarea::Verificada;
        o.tareas[0].integrada_en = Some(sha.clone());
        Ok(())
    }).unwrap();
    let motor = Simulado(|m: &ManifiestoMision| {
        assert_eq!(m.objective, "fase-2");
        assert_eq!(m.project.base_commit, sha);
        assert!(Path::new(&m.project.repo).join("uno.txt").is_file());
        escribir(m);
    });
    assert!(e.paso(&mut store, &motor, &o.id, 1));
    assert_eq!(store.obtener(&o.id).unwrap().tareas[1].estado, EstadoTarea::Verificada);
}

struct ConDestrabador<M>(M);

impl<M: EjecutorMision> EjecutorMision for ConDestrabador<M> {
    fn destrabador_disponible(&self) -> bool { true }
    fn ejecutar(&self, run: &str, p: &str, o: &str, c: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> { self.0.ejecutar(run, p, o, c) }
    fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, c: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        self.0.ejecutar_manifiesto(m, run, c)
    }
}

/// Falla las lecturas indicadas del objetivo, como cuando otro proceso tiene el almacén ocupado.
struct StoreTropieza { real: StorePorOperacion, lecturas: std::sync::atomic::AtomicUsize, fallan: &'static [usize] }

impl ObjetivosStore for StoreTropieza {
    fn obtener(&self, id: &str) -> Result<Objetivo, String> {
        let lectura = self.lecturas.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        if self.fallan.contains(&lectura) { return Err("STORE_LOCKED: ocupado".into()); }
        self.real.obtener(id)
    }
    fn crear(&mut self, o: &Objetivo) -> Result<(), String> { self.real.crear(o) }
    fn listar(&self) -> Result<Vec<Objetivo>, String> { self.real.listar() }
    fn cambiar(&mut self, id: &str, tipo: &str, f: &mut dyn FnMut(&mut Objetivo) -> Result<(), String>) -> Result<Objetivo, String> { self.real.cambiar(id, tipo, f) }
    fn cambiar_con_detalle(&mut self, id: &str, tipo: &str, d: Value, f: &mut dyn FnMut(&mut Objetivo) -> Result<(), String>) -> Result<Objetivo, String> { self.real.cambiar_con_detalle(id, tipo, d, f) }
    fn eventos(&self, id: &str) -> Result<Value, String> { self.real.eventos(id) }
    fn eliminar(&mut self, id: &str) -> Result<(), String> { self.real.eliminar(id) }
    fn reporte(&self, id: &str) -> Result<Value, String> { self.real.reporte(id) }
    fn guardar_plantilla(&mut self, n: &str, o: &Objetivo) -> Result<Value, String> { self.real.guardar_plantilla(n, o) }
    fn listar_plantillas(&self) -> Result<Value, String> { self.real.listar_plantillas() }
    fn obtener_plantilla(&self, n: &str) -> Result<NuevoObjetivo, String> { self.real.obtener_plantilla(n) }
}

#[test]
fn un_tropiezo_del_destrabador_no_detiene_las_fases() {
    // La lectura 1 es del destrabador antes de despachar (hace dos); la 4, dentro del despacho concurrente.
    for fallan in [&[1][..], &[4][..]] {
        let e = Entorno::nuevo();
        let (real, o) = e.crear(ModoPermisos::Completo, &FASES[..1]);
        let mut store = StoreTropieza { real, lecturas: Default::default(), fallan };
        let motor = ConDestrabador(Simulado(escribir));
        super::super::paso_objetivo(&mut store, &motor, &e.data, &MisionesActivas::nueva(1), &o.id).unwrap();
        assert!(store.real.obtener(&o.id).unwrap().tareas[0].integrada_en.is_some());
    }
}

#[path = "no_frenar_tests.rs"]
mod no_frenar;
