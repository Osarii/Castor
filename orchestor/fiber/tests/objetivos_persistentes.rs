use fiber::{
    autonomia::{paso, recuperar},
    backend::*,
    objetivos::*,
    objetivos_store::ObjetivosStore,
};
use serde_json::json;
use std::sync::atomic::{AtomicUsize, Ordering};

fn entrada() -> NuevoObjetivo {
    serde_json::from_value(json!({"solicitud_id":uuid::Uuid::new_v4().to_string(),"titulo":"Objetivo durable", "politica": {
        "modo":"autonomo_controlado","intentos_por_agente":3,"intentos_totales":6,"sustituciones":1,"estancamiento":3
    }, "tareas":[{"id":"a","criterio":"Pruebas y auditoría pasan", "variantes":[
        {"agente":"codex","manifiesto":{"implementers":["codex"],"budget":{"max_repairs":0}}},
        {"agente":"antigravity","manifiesto":{"implementers":["antigravity"],"budget":{"max_repairs":0}}}
    ]}]})).unwrap()
}
fn reservado(o: &mut Objetivo) {
    o.tareas[0].intentos += 1;
    o.tareas[0].intentos_agente += 1;
}
#[test]
fn tres_fallos_sustituyen_y_seis_detienen_sin_reiniciar_total() {
    let mut o = entrada().construir();
    for i in 0..3 {
        reservado(&mut o);
        o.fallo(0, format!("distinto-{i}"), false);
    }
    assert_eq!(o.tareas[0].variante, 1);
    assert_eq!(o.tareas[0].intentos, 3);
    assert_eq!(o.tareas[0].intentos_agente, 0);
    for i in 3..6 {
        reservado(&mut o);
        o.fallo(0, format!("distinto-{i}"), false);
    }
    assert_eq!(o.tareas[0].estado, EstadoTarea::EsperandoHumano);
    assert_eq!(o.tareas[0].intentos, 6);
}
#[test]
fn seguridad_y_estancamiento_bloquean_antes_del_limite() {
    let mut o = entrada().construir();
    o.politica.estancamiento = 2;
    for _ in 0..2 {
        reservado(&mut o);
        o.fallo(0, "mismo".into(), false);
    }
    assert_eq!(o.tareas[0].estado, EstadoTarea::EsperandoHumano);
    let mut o = entrada().construir();
    reservado(&mut o);
    o.fallo(0, "BLOQUEO: alcance".into(), true);
    assert_eq!(o.tareas[0].variante, 0);
    assert_eq!(o.tareas[0].estado, EstadoTarea::EsperandoHumano);
}
#[test]
fn semiautonomo_no_reintenta_y_dependencias_exigen_verificacion() {
    let mut input = entrada();
    input.politica.modo = Modo::Semiautonomo;
    let mut b = input.tareas[0].clone();
    b.id = "b".into();
    b.depende_de = vec!["a".into()];
    input.tareas.push(b);
    input.validar().unwrap();
    let mut o = input.construir();
    o.pausado = false;
    assert!(o.lista(0));
    assert!(!o.lista(1));
    reservado(&mut o);
    o.fallo(0, "fallo".into(), false);
    assert_eq!(o.tareas[0].estado, EstadoTarea::EsperandoHumano);
    assert!(!o.lista(1));
    o.tareas[0].estado = EstadoTarea::Verificada;
    assert!(o.lista(1));
}
#[test]
fn contratos_rechazan_ciclos_permisos_distintos_y_reparaciones_anidadas() {
    let mut i = entrada();
    i.tareas[0].depende_de = vec!["a".into()];
    assert!(i.validar().is_err());
    let mut i = entrada();
    i.tareas[0].variantes[1].manifiesto["authorized_files"] = json!(["secreto"]);
    assert!(i.validar().is_err());
    let mut i = entrada();
    i.tareas[0].variantes[0].manifiesto["budget"]["max_repairs"] = json!(2);
    assert!(i.validar().is_err());
}
#[test]
fn transaccion_fallida_no_cambia_estado_ni_diario_y_reapertura_conserva_contadores() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    let o = entrada().construir();
    db.crear(&o).unwrap();
    let result = db.cambiar(&o.id, "no_debe_existir", |o| {
        o.tareas[0].intentos = 99;
        Err("fallo".into())
    });
    assert!(result.is_err());
    assert_eq!(db.listar().unwrap()[0].tareas[0].intentos, 0);
    assert_eq!(db.eventos(&o.id).unwrap().as_array().unwrap().len(), 1);
    db.cambiar(&o.id, "reserva", |o| {
        reservado(o);
        o.tareas[0].estado = EstadoTarea::Preparando;
        Ok(())
    })
    .unwrap();
    drop(db);
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    recuperar(&mut db, &Motor::nuevo(false)).unwrap();
    recuperar(&mut db, &Motor::nuevo(false)).unwrap();
    let o = db.listar().unwrap().remove(0);
    assert_eq!(o.tareas[0].intentos, 1);
    assert_eq!(o.tareas[0].estado, EstadoTarea::BloqueadaRecuperacion);
    assert_eq!(db.eventos(&o.id).unwrap().as_array().unwrap().len(), 3);
}

struct Motor {
    mock: MockFiberBackend,
    llamadas: AtomicUsize,
    ambiguo: bool,
    autoridad: bool,
    resultado_guardado: Option<String>,
    integracion: bool,
    vigente: bool,
    concurrencia: usize,
    orden_memoria: Option<Vec<usize>>,
    preflight: bool,
    cancelaciones: AtomicUsize,
}
impl Motor {
    fn nuevo(ambiguo: bool) -> Self {
        Self {
            mock: MockFiberBackend::new(),
            llamadas: AtomicUsize::new(0),
            ambiguo,
            autoridad: true,
            resultado_guardado: None,
            integracion: false,
            vigente: false,
            concurrencia: 1,
            orden_memoria: None,
            preflight: true,
            cancelaciones: AtomicUsize::new(0),
        }
    }
}
impl FiberBackend for Motor {
    fn resultado_objetivo(
        &self,
        id: &str,
        _: &serde_json::Value,
        recuperar: bool,
    ) -> Result<Option<DetalleMision>, BackendError> {
        if (recuperar && self.resultado_guardado.as_deref() != Some(id)) || !self.autoridad {
            return Ok(None);
        }
        self.detalle_mision(id).map(Some)
    }
    fn ejecutor_objetivos_habilitado(&self) -> bool {
        true
    }
    fn concurrencia_objetivos(&self) -> usize {
        self.concurrencia
    }

    fn ordenar_memoria(&self, _: &str, _: &[String]) -> Result<Vec<usize>, BackendError> {
        self.orden_memoria
            .clone()
            .ok_or_else(|| BackendError::EstadoInterno("Castor no disponible".into()))
    }

    fn agrupar_alcance(
        &self,
        consulta: &str,
        archivos: &[String],
    ) -> Result<Vec<usize>, BackendError> {
        assert!(!consulta.is_empty());
        Ok((0..archivos.len()).rev().collect())
    }

    fn preparar_reversion(
        &self,
        proyecto: &str,
        _: &str,
        candidato: &str,
        mision: &str,
    ) -> Result<CandidatoReversion, BackendError> {
        if proyecto != "p" || candidato != "b".repeat(40) {
            return Err(BackendError::EstadoInterno("Candidato incorrecto".into()));
        }
        Ok(CandidatoReversion {
            commit: "c".repeat(40),
            referencia: format!("refs/weir/reversiones/{mision}"),
        })
    }

    fn preflight_objetivo(
        &self,
        _: &serde_json::Value,
        agente: &str,
    ) -> Result<bool, BackendError> {
        if self.preflight || agente != "codex" {
            Ok(true)
        } else {
            Err(BackendError::ConfiguracionInvalida(
                "Proveedor no disponible".into(),
            ))
        }
    }
    fn verificar_base_integrada(
        &self,
        proyecto: &str,
        base: &str,
        candidatos: &[String],
    ) -> Result<(), BackendError> {
        if self.integracion
            && proyecto == "p"
            && base == "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            && (candidatos.is_empty() || candidatos == ["bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"])
        {
            Ok(())
        } else {
            Err(BackendError::ConfiguracionInvalida(
                "Candidato ausente del historial".into(),
            ))
        }
    }
    fn verificar_solucion_vigente(
        &self,
        proyecto: &str,
        base: &str,
        candidato: &str,
    ) -> Result<(), BackendError> {
        self.verificar_base_integrada(proyecto, base, &[candidato.to_owned()])?;
        if self.vigente {
            Ok(())
        } else {
            Err(BackendError::ConfiguracionInvalida(
                "Los archivos de la solución ya cambiaron".into(),
            ))
        }
    }
    fn estado_servicios(&self) -> Result<EstadoServicios, BackendError> {
        self.mock.estado_servicios()
    }
    fn listar_proyectos(&self) -> Result<Vec<ResumenProyecto>, BackendError> {
        self.mock.listar_proyectos()
    }
    fn listar_misiones(&self, p: Option<&str>) -> Result<Vec<ResumenMision>, BackendError> {
        self.mock.listar_misiones(p)
    }
    fn validar_manifiesto(&self, m: &str) -> Result<ResultadoValidacionManifiesto, BackendError> {
        self.mock.validar_manifiesto(m)
    }
    fn despachar_objetivo(
        &self,
        _: &str,
        _: &serde_json::Value,
        _: Option<Traspaso>,
    ) -> Result<(), BackendError> {
        self.llamadas.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
    fn crear_mision(&self, _: &str) -> Result<DetalleMision, BackendError> {
        self.llamadas.fetch_add(1, Ordering::SeqCst);
        self.detalle_mision("fake")
    }
    fn cancelar_mision(&self, id: &str) -> Result<DetalleMision, BackendError> {
        self.cancelaciones.fetch_add(1, Ordering::SeqCst);
        self.detalle_mision(id)
    }
    fn configurar_puente_castor(&self, b: bool) -> Result<EstadoServicios, BackendError> {
        self.mock.configurar_puente_castor(b)
    }
    fn detalle_mision(&self, mision: &str) -> Result<DetalleMision, BackendError> {
        let id = self
            .mock
            .listar_misiones(None)?
            .into_iter()
            .find(|m| m.veredicto == "VERIFIED")
            .unwrap()
            .id;
        let mut d = self.mock.detalle_mision(&id)?;
        d.resumen.id = mision.into();
        d.resumen.candidato_sha = Some("b".repeat(40));
        for r in &mut d.recibos {
            r.terminacion = if self.ambiguo {
                "UNCONFIRMED"
            } else {
                "CONFIRMED"
            }
            .into();
            r.hijos_sueltos = false;
        }
        Ok(d)
    }
}
#[test]
fn despacha_una_vez_verifica_y_no_repite_mision() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    let mut o = entrada().construir();
    o.pausado = false;
    db.crear(&o).unwrap();
    let m = Motor::nuevo(false);
    paso(&mut db, &m).unwrap();
    paso(&mut db, &m).unwrap();
    paso(&mut db, &m).unwrap();
    assert_eq!(m.llamadas.load(Ordering::SeqCst), 1);
    assert_eq!(
        db.listar().unwrap()[0].tareas[0].estado,
        EstadoTarea::Verificada
    );
}
#[test]
fn procesos_inciertos_impiden_sustitucion_y_despacho_adicional() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    let mut o = entrada().construir();
    o.pausado = false;
    db.crear(&o).unwrap();
    let m = Motor::nuevo(true);
    for _ in 0..4 {
        paso(&mut db, &m).unwrap();
    }
    assert_eq!(m.llamadas.load(Ordering::SeqCst), 1);
    assert_eq!(
        db.listar().unwrap()[0].tareas[0].estado,
        EstadoTarea::BloqueadaRecuperacion
    );
}
#[test]
fn proceso_hijo_reserva() {
    let Some(path) = std::env::var_os("FIBER_TEST_CRASH_PATH") else {
        return;
    };
    let path = std::path::Path::new(&path);
    let mut db = ObjetivosStore::abrir(path).unwrap();
    let o = entrada().construir();
    db.crear(&o).unwrap();
    db.cambiar(&o.id, "antes_despacho", |o| {
        reservado(o);
        o.tareas[0].estado = EstadoTarea::Preparando;
        Ok(())
    })
    .unwrap();
    std::fs::write(path.join("ready"), "ok").unwrap();
    std::thread::sleep(std::time::Duration::from_secs(30));
}
#[test]
fn matar_proceso_y_reabrir_no_duplica_reserva() {
    let dir = tempfile::tempdir().unwrap();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "proceso_hijo_reserva"])
        .env("FIBER_TEST_CRASH_PATH", dir.path())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let start = std::time::Instant::now();
    while !dir.path().join("ready").exists() && start.elapsed().as_secs() < 5 {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let ready = dir.path().join("ready").exists();
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(ready);
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    recuperar(&mut db, &Motor::nuevo(false)).unwrap();
    let m = Motor::nuevo(false);
    paso(&mut db, &m).unwrap();
    assert_eq!(m.llamadas.load(Ordering::SeqCst), 0);
    assert_eq!(db.listar().unwrap()[0].tareas[0].intentos, 1);
}

#[test]
fn trabajador_unico_y_mock_no_despacha() {
    let dir = tempfile::tempdir().unwrap();
    let backend = std::sync::Arc::new(MockFiberBackend::new());
    let worker = fiber::autonomia::iniciar(dir.path().to_path_buf(), backend.clone()).unwrap();
    assert!(fiber::autonomia::iniciar(dir.path().to_path_buf(), backend.clone()).is_err());
    drop(worker);
    let worker = fiber::autonomia::iniciar(dir.path().to_path_buf(), backend).unwrap();
    drop(worker);
}

#[test]
fn autorizacion_no_borra_contadores_ni_salta_bloqueos() {
    let dir = tempfile::tempdir().unwrap();
    let m = Motor::nuevo(false);
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    let mut o = entrada().construir();
    o.tareas[0].estado = EstadoTarea::EsperandoHumano;
    o.tareas[0].intentos = 3;
    o.tareas[0].intentos_agente = 3;
    db.crear(&o).unwrap();
    fiber::autonomia::comando(
        dir.path(),
        &m,
        "aprobar_tarea",
        json!({"id":o.id,"tarea":"a"}),
    )
    .unwrap();
    let saved = db.listar().unwrap().remove(0);
    assert_eq!(saved.tareas[0].intentos, 3);
    assert_eq!(saved.tareas[0].variante, 1);
    db.cambiar(&o.id, "bloqueo", |o| {
        o.tareas[0].estado = EstadoTarea::BloqueadaRecuperacion;
        Ok(())
    })
    .unwrap();
    assert!(fiber::autonomia::comando(
        dir.path(),
        &m,
        "aprobar_tarea",
        json!({"id":o.id,"tarea":"a"})
    )
    .is_err());
}

#[test]
fn solicitud_id_es_estable_y_politica_no_cambia_por_reinicio() {
    let input = entrada();
    input.validar().unwrap();
    let other = input.clone();
    let a = input.construir();
    let b = other.construir();
    assert_eq!(a.id, b.id);
    assert_eq!(a.firma_solicitud, b.firma_solicitud);
}

#[test]
fn cancelar_no_libera_un_proceso_cuya_terminacion_se_desconoce() {
    let dir = tempfile::tempdir().unwrap();
    let m = Motor::nuevo(false);
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    let mut o = entrada().construir();
    o.tareas[0].estado = EstadoTarea::BloqueadaRecuperacion;
    db.crear(&o).unwrap();
    fiber::autonomia::comando(dir.path(), &m, "cancelar", json!({"id":o.id})).unwrap();
    assert_eq!(
        db.listar().unwrap()[0].tareas[0].estado,
        EstadoTarea::BloqueadaRecuperacion
    );
    paso(&mut db, &m).unwrap();
    assert_eq!(m.llamadas.load(Ordering::SeqCst), 0);
}

#[test]
fn dependencia_verificada_no_se_confunde_con_candidato_integrado() {
    let dir = tempfile::tempdir().unwrap();
    let m = Motor::nuevo(false);
    let mut input = entrada();
    let mut b = input.tareas[0].clone();
    b.id = "b".into();
    b.depende_de = vec!["a".into()];
    input.tareas.push(b);
    let mut o = input.construir();
    o.pausado = false;
    o.tareas[0].estado = EstadoTarea::Verificada;
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    db.crear(&o).unwrap();
    paso(&mut db, &m).unwrap();
    let saved = db.listar().unwrap().remove(0);
    assert_eq!(saved.tareas[1].estado, EstadoTarea::EsperandoHumano);
    assert_eq!(saved.tareas[1].intentos, 0);
    assert_eq!(m.llamadas.load(Ordering::SeqCst), 0);
}

#[test]
fn resumen_final_no_sustituye_confirmacion_del_ejecutor() {
    let dir = tempfile::tempdir().unwrap();
    let mut m = Motor::nuevo(false);
    m.autoridad = false;
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    let mut o = entrada().construir();
    o.pausado = false;
    db.crear(&o).unwrap();
    for _ in 0..3 {
        paso(&mut db, &m).unwrap();
    }
    assert_eq!(
        db.listar().unwrap()[0].tareas[0].estado,
        EstadoTarea::Ejecutando
    );
    assert_eq!(m.llamadas.load(Ordering::SeqCst), 1);
}

#[test]
fn recupera_resultado_de_reserva_sin_confirmacion_de_despacho() {
    let dir = tempfile::tempdir().unwrap();
    let mut motor = Motor::nuevo(false);
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    let mut objetivo = entrada().construir();
    objetivo.pausado = false;
    db.crear(&objetivo).unwrap();
    paso(&mut db, &motor).unwrap();
    let reservado = db.listar().unwrap().remove(0);
    let id = reservado.tareas[0].mision.clone().unwrap();
    uuid::Uuid::parse_str(&id).unwrap();
    motor.resultado_guardado = Some(id.clone());
    db.cambiar(&objetivo.id, "simular_ack_perdido", |o| {
        o.tareas[0].estado = EstadoTarea::Preparando;
        Ok(())
    })
    .unwrap();
    drop(db);

    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    recuperar(&mut db, &motor).unwrap();
    recuperar(&mut db, &motor).unwrap();
    paso(&mut db, &motor).unwrap();

    let tarea = db.listar().unwrap().remove(0).tareas.remove(0);
    assert_eq!(tarea.estado, EstadoTarea::Verificada);
    assert_eq!(tarea.intentos, 1);
    assert_eq!(tarea.historial_misiones, vec![id]);
    assert_eq!(motor.llamadas.load(Ordering::SeqCst), 1);
    let eventos = db.eventos(&objetivo.id).unwrap();
    assert_eq!(
        eventos
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["tipo"] == "resultado_recuperado")
            .count(),
        1
    );
}

#[test]
fn ventana_cruza_medianoche_y_presupuesto_persiste_tras_reabrir() {
    use fiber::{autonomia::paso_en, objetivo_horario::VentanaUtc};
    let dir = tempfile::tempdir().unwrap();
    let motor = Motor::nuevo(false);
    let mut input = entrada();
    let mut segunda = input.tareas[0].clone();
    segunda.id = "b".into();
    input.tareas.push(segunda);
    input.politica.ventanas_utc = vec![VentanaUtc {
        dias: vec![1],
        inicio: 1320,
        fin: 120,
    }];
    input.politica.max_invocaciones = Some(3);
    let mut o = input.construir();
    o.pausado = false;
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    db.crear(&o).unwrap();
    paso_en(&mut db, &motor, "2026-11-23T21:59:00Z".parse().unwrap()).unwrap();
    assert_eq!(motor.llamadas.load(Ordering::SeqCst), 0);
    let martes = "2026-11-24T01:59:00Z".parse().unwrap();
    paso_en(&mut db, &motor, martes).unwrap();
    paso_en(&mut db, &motor, martes).unwrap();
    drop(db);
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    paso_en(&mut db, &motor, martes).unwrap();
    let o = db.listar().unwrap().remove(0);
    assert_eq!(o.invocaciones_reservadas, 3);
    assert_eq!(o.tareas[1].intentos, 0);
    assert_eq!(o.tareas[1].estado, EstadoTarea::EsperandoHumano);
    assert_eq!(motor.llamadas.load(Ordering::SeqCst), 1);
}

#[test]
fn revision_manual_y_vencimiento_se_aplican_en_el_motor() {
    use fiber::autonomia::{comando, paso_en};
    let dir = tempfile::tempdir().unwrap();
    let mut motor = Motor::nuevo(false);
    motor.autoridad = false;
    let mut input = entrada();
    input.tareas[0].revision_manual = true;
    let ahora = chrono::Utc::now();
    let vence = ahora + chrono::Duration::minutes(1);
    input.politica.vence_en = Some(vence);
    let mut o = input.construir();
    o.pausado = false;
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    db.crear(&o).unwrap();
    paso_en(&mut db, &motor, ahora).unwrap();
    assert_eq!(motor.llamadas.load(Ordering::SeqCst), 0);
    comando(
        dir.path(),
        &motor,
        "aprobar_tarea",
        json!({"id":o.id,"tarea":"a"}),
    )
    .unwrap();
    paso_en(&mut db, &motor, ahora).unwrap();
    paso_en(&mut db, &motor, vence).unwrap();
    let o = db.listar().unwrap().remove(0);
    assert!(o.pausado && o.vencido);
    assert!(!o.tareas[0].intento_aprobado);
    assert_eq!(motor.llamadas.load(Ordering::SeqCst), 1);
    assert_eq!(motor.cancelaciones.load(Ordering::SeqCst), 1);
}

#[test]
fn integracion_exige_evidencia_y_conserva_el_alcance_de_la_tarea() {
    use fiber::autonomia::comando;
    let dir = tempfile::tempdir().unwrap();
    let mut motor = Motor::nuevo(false);
    let mut input = entrada();
    for variante in &mut input.tareas[0].variantes {
        variante.manifiesto["project"] = json!({"id":"p", "base_commit":"c".repeat(40)});
        variante.manifiesto["authorized_files"] = json!(["src/main.js"]);
    }
    let mut segunda = input.tareas[0].clone();
    segunda.id = "b".into();
    segunda.depende_de = vec!["a".into()];
    input.tareas.push(segunda);
    let mut o = input.construir();
    let mision = uuid::Uuid::new_v4().to_string();
    o.tareas[0].mision = Some(mision.clone());
    o.tareas[0].estado = EstadoTarea::Verificada;
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    db.crear(&o).unwrap();
    let args = json!({"id":o.id,"tarea":"b","base_commit":"a".repeat(40)});
    assert!(comando(dir.path(), &motor, "confirmar_integracion", args.clone()).is_err());
    motor.resultado_guardado = Some(mision);
    assert!(comando(dir.path(), &motor, "confirmar_integracion", args.clone()).is_err());
    motor.integracion = true;
    comando(dir.path(), &motor, "confirmar_integracion", args.clone()).unwrap();
    assert!(comando(dir.path(), &motor, "confirmar_integracion", args).is_err());
    let o = db.listar().unwrap().remove(0);
    let t = &o.tareas[1];
    assert_eq!(t.base_integrada, Some("a".repeat(40)));
    assert_eq!(
        t.entrada.variantes[0].manifiesto["authorized_files"],
        json!(["src/main.js"])
    );
    assert_eq!(t.intentos, 0);

    let consulta = json!({"proyecto":"p","base_commit":"a".repeat(40)});
    assert_eq!(
        comando(dir.path(), &motor, "memoria", consulta.clone()).unwrap(),
        json!([])
    );
    motor.vigente = true;
    let memoria = comando(dir.path(), &motor, "memoria", consulta).unwrap();
    assert_eq!(memoria.as_array().unwrap().len(), 1);
    assert_eq!(memoria[0]["tarea"], "a");
    let consulta = json!({"proyecto":"p","base_commit":"a".repeat(40),"consulta":"arreglo"});
    motor.orden_memoria = Some(vec![8]);
    let invalida = comando(dir.path(), &motor, "buscar_memoria", consulta.clone()).unwrap();
    assert_eq!(invalida["modo"], "lexico");
    motor.orden_memoria = Some(vec![0]);
    let ordenada = comando(dir.path(), &motor, "buscar_memoria", consulta).unwrap();
    assert_eq!(ordenada["modo"], "semantico");
    assert_eq!(ordenada["casos"], memoria);

    let sin_confirmar = json!({"id":o.id, "tarea":"a", "candidato":"0".repeat(40)});
    assert!(comando(dir.path(), &motor, "preparar_reversion", sin_confirmar).is_err());
    let confirmar = json!({"id":o.id, "tarea":"a", "candidato":"b".repeat(40)});
    let estado = comando(dir.path(), &motor, "preparar_reversion", confirmar).unwrap();
    assert_eq!(
        estado["tareas"][0]["candidato_reversion"]["commit"],
        "c".repeat(40)
    );
    assert_eq!(estado["tareas"][0]["estado"], "VERIFICADA");
}

#[test]
fn reordenar_rechaza_dependencias_fuera_de_orden_y_revision_obsoleta() {
    use fiber::autonomia::comando;
    let dir = tempfile::tempdir().unwrap();
    let motor = Motor::nuevo(false);
    let mut input = entrada();
    let mut segunda = input.tareas[0].clone();
    segunda.id = "b".into();
    segunda.depende_de = vec!["a".into()];
    input.tareas.push(segunda);
    let mut tercera = input.tareas[0].clone();
    tercera.id = "c".into();
    input.tareas.push(tercera);
    let o = input.construir();
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    db.crear(&o).unwrap();
    let mal = json!({"id":o.id,"revision":0,"orden":["b","a","c"]});
    assert!(comando(dir.path(), &motor, "reordenar_plan", mal).is_err());
    let bien = json!({"id":o.id,"revision":0,"orden":["c","a","b"]});
    comando(dir.path(), &motor, "reordenar_plan", bien.clone()).unwrap();
    assert!(comando(dir.path(), &motor, "reordenar_plan", bien).is_err());
    let o = db.listar().unwrap().remove(0);
    assert_eq!(o.revision_plan, 1);
    assert_eq!(o.tareas[0].entrada.id, "c");
}

#[test]
fn proveedor_ausente_no_gasta_intentos_ni_despacha() {
    let dir = tempfile::tempdir().unwrap();
    let mut motor = Motor::nuevo(false);
    motor.preflight = false;
    let mut o = entrada().construir();
    o.pausado = false;
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    db.crear(&o).unwrap();
    paso(&mut db, &motor).unwrap();
    paso(&mut db, &motor).unwrap();
    let o = db.listar().unwrap().remove(0);
    assert_eq!(o.tareas[0].intentos, 0);
    assert_eq!(o.tareas[0].estado, EstadoTarea::EsperandoHumano);
    assert_eq!(o.invocaciones_reservadas, 0);
    assert_eq!(motor.llamadas.load(Ordering::SeqCst), 0);
}

#[test]
fn descartar_fallo_no_gasta_nuevo_intento_ni_detiene_tarea_independiente() {
    use fiber::autonomia::comando;
    let dir = tempfile::tempdir().unwrap();
    let motor = Motor::nuevo(false);
    let mut input = entrada();
    let mut otra = input.tareas[0].clone();
    otra.id = "b".into();
    input.tareas.push(otra);
    let mut o = input.construir();
    o.pausado = false;
    o.tareas[0].intentos = 1;
    o.tareas[0].estado = EstadoTarea::EsperandoHumano;
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    db.crear(&o).unwrap();
    comando(
        dir.path(),
        &motor,
        "descartar_tarea",
        json!({"id":o.id,"tarea":"a"}),
    )
    .unwrap();
    paso(&mut db, &motor).unwrap();
    let o = db.listar().unwrap().remove(0);
    assert_eq!(o.tareas[0].estado, EstadoTarea::Cancelada);
    assert_eq!(o.tareas[0].intentos, 1);
    assert_eq!(o.tareas[1].estado, EstadoTarea::Ejecutando);
}

fn entrada_divisible() -> NuevoObjetivo {
    let mut input = entrada();
    let mut manifiesto: serde_json::Value = serde_json::from_str(include_str!(
        "../../../evidence-mvp-real/E2E_MANIFEST_006.json"
    ))
    .unwrap();
    manifiesto["implementers"] = json!(["codex"]);
    manifiesto["assignments"] = json!([{
        "id": "principal",
        "agent": "codex",
        "write_scope": manifiesto["authorized_files"],
    }]);
    manifiesto["budget"]["max_repairs"] = json!(0);
    manifiesto["budget"]["max_provider_invocations"] = json!(3);
    manifiesto["budget"]["expected_invocations"] = json!(3);
    input.tareas[0].revision_manual = true;
    input.tareas[0].archivos_aceptacion = vec!["tests/aceptacion.test.js".into()];
    let mut reemplazo = manifiesto.clone();
    reemplazo["implementers"] = json!(["antigravity"]);
    reemplazo["assignments"][0]["agent"] = json!("antigravity");
    input.tareas[0].variantes[0].manifiesto = manifiesto;
    input.tareas[0].variantes[1].manifiesto = reemplazo;
    input
}

#[test]
fn division_previsualiza_y_aplica_sin_ampliar_alcance_ni_cambiar_el_cierre() {
    use fiber::autonomia::comando;
    let dir = tempfile::tempdir().unwrap();
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    let motor = Motor::nuevo(false);
    let mut objetivo = entrada_divisible().construir();
    objetivo.tareas[0].intento_aprobado = true;
    let original = objetivo.tareas[0].entrada.clone();
    db.crear(&objetivo).unwrap();
    let solicitud = json!({"id": objetivo.id, "tarea": "a", "revision": 0, "grupos": 3});
    let propuesta = comando(dir.path(), &motor, "proponer_division", solicitud.clone()).unwrap();
    assert_eq!(db.listar().unwrap()[0].tareas.len(), 1);
    assert_eq!(
        db.eventos(&objetivo.id).unwrap().as_array().unwrap().len(),
        1
    );
    assert_eq!(propuesta["invocaciones_minimas_adicionales"], 6);
    let mut aplicar = solicitud.clone();
    aplicar["huella"] = json!("manipulada");
    assert!(comando(dir.path(), &motor, "aplicar_division", aplicar.clone()).is_err());
    aplicar["huella"] = propuesta["huella"].clone();
    comando(dir.path(), &motor, "aplicar_division", aplicar.clone()).unwrap();
    assert!(comando(dir.path(), &motor, "aplicar_division", aplicar).is_err());

    let actualizado = db.listar().unwrap().remove(0);
    assert!(actualizado.pausado);
    assert_eq!(actualizado.revision_plan, 1);
    assert_eq!(actualizado.invocaciones_reservadas, 0);
    assert_eq!(actualizado.tareas.len(), 3);
    let [primera, segunda, cierre] = actualizado.tareas.as_slice() else {
        panic!("División inesperada")
    };
    assert_eq!(segunda.entrada.depende_de, [primera.entrada.id.clone()]);
    assert_eq!(cierre.entrada.depende_de, [segunda.entrada.id.clone()]);
    assert_eq!(cierre.entrada.id, "a");
    assert_eq!(cierre.entrada.criterio, original.criterio);
    assert!(!cierre.intento_aprobado);
    assert_eq!(
        cierre.entrada.variantes[0].manifiesto,
        original.variantes[0].manifiesto
    );
    for (n, sub) in [primera, segunda].iter().enumerate() {
        assert!(sub.entrada.revision_manual);
        assert_eq!(
            sub.entrada.archivos_aceptacion,
            original.archivos_aceptacion
        );
        for (variante, antes) in sub.entrada.variantes.iter().zip(&original.variantes) {
            assert_eq!(variante.manifiesto["project"], antes.manifiesto["project"]);
            assert_eq!(variante.manifiesto["budget"], antes.manifiesto["budget"]);
            assert_eq!(
                variante.manifiesto["authorized_files"],
                propuesta["subtareas"][n]["archivos"]
            );
            assert_eq!(
                variante.manifiesto["assignments"][0]["write_scope"],
                variante.manifiesto["authorized_files"]
            );
        }
    }
    assert_eq!(motor.llamadas.load(Ordering::SeqCst), 0);
}

#[test]
fn division_rechaza_presupuesto_insuficiente_y_tareas_ya_intentadas() {
    use fiber::autonomia::comando;
    let dir = tempfile::tempdir().unwrap();
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    let motor = Motor::nuevo(false);
    let mut entrada = entrada_divisible();
    entrada.politica.max_invocaciones = Some(3);
    let objetivo = entrada.construir();
    db.crear(&objetivo).unwrap();
    let args = json!({"id": objetivo.id, "tarea": "a", "revision": 0, "grupos": 2});
    let error = comando(dir.path(), &motor, "proponer_division", args.clone()).unwrap_err();
    assert!(error.to_string().contains("presupuesto restante"));
    db.cambiar(&objetivo.id, "intento_previo", |o| {
        o.tareas[0].intentos = 1;
        o.politica.max_invocaciones = Some(9);
        Ok(())
    })
    .unwrap();
    let error = comando(dir.path(), &motor, "proponer_division", args).unwrap_err();
    assert!(error.to_string().contains("sin intentos"));
    assert_eq!(db.listar().unwrap()[0].tareas[0].intentos, 1);
}

#[test]
fn dos_proyectos_pueden_avanzar_y_el_mismo_proyecto_espera() {
    let dir = tempfile::tempdir().unwrap();
    let mut motor = Motor::nuevo(false);
    motor.concurrencia = 2;
    motor.autoridad = false;
    let mut input = entrada();
    let mut original = input.tareas.pop().unwrap();
    for variante in &mut original.variantes {
        variante.manifiesto["project"] = json!({"id":"uno"});
    }
    let mut mismo = original.clone();
    mismo.id = "b".into();
    let mut diferente = original.clone();
    diferente.id = "c".into();
    for variante in &mut diferente.variantes {
        variante.manifiesto["project"] = json!({"id":"dos"});
    }
    input.tareas = vec![original, mismo, diferente];
    let mut o = input.construir();
    o.pausado = false;
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    db.crear(&o).unwrap();
    for _ in 0..3 {
        paso(&mut db, &motor).unwrap();
    }
    let o = db.listar().unwrap().remove(0);
    assert_eq!(o.tareas[0].estado, EstadoTarea::Ejecutando);
    assert_eq!(o.tareas[1].estado, EstadoTarea::Pendiente);
    assert_eq!(o.tareas[2].estado, EstadoTarea::Ejecutando);
    assert_eq!(motor.llamadas.load(Ordering::SeqCst), 2);
}

#[test]
fn division_semantica_conserva_las_rutas_y_revalida_la_propuesta_al_confirmar() {
    use fiber::autonomia::comando;
    let dir = tempfile::tempdir().unwrap();
    let mut db = ObjetivosStore::abrir(dir.path()).unwrap();
    let motor = Motor::nuevo(false);
    let o = entrada_divisible().construir();
    db.crear(&o).unwrap();
    let args = json!({"id":o.id,"tarea":"a","revision":0,"grupos":2,"semantica":true});
    let preview = comando(dir.path(), &motor, "proponer_division", args.clone()).unwrap();
    let mut aplicar = args;
    aplicar["huella"] = preview["huella"].clone();
    aplicar["orden_archivos"] = preview["orden_archivos"].clone();
    let orden = aplicar["orden_archivos"].clone();
    assert_eq!(orden[0], "tests/run-insights.test.js");
    aplicar["orden_archivos"][0] = json!("src/no-autorizado.js");
    assert!(comando(dir.path(), &motor, "aplicar_division", aplicar.clone()).is_err());
    aplicar["orden_archivos"] = orden;
    let o = comando(dir.path(), &motor, "aplicar_division", aplicar).unwrap();
    assert_eq!(
        o["tareas"][0]["entrada"]["variantes"][0]["manifiesto"]["authorized_files"],
        preview["subtareas"][0]["archivos"]
    );
}
