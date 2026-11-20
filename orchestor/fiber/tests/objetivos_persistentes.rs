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
}
impl Motor {
    fn nuevo(ambiguo: bool) -> Self {
        Self {
            mock: MockFiberBackend::new(),
            llamadas: AtomicUsize::new(0),
            ambiguo,
            autoridad: true,
            resultado_guardado: None,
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
        if (recuperar && self.resultado_guardado.as_deref() != Some(id))
            || !self.autoridad
        {
            return Ok(None);
        }
        self.detalle_mision(id).map(Some)
    }
    fn ejecutor_objetivos_habilitado(&self) -> bool {
        true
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
    fn despachar_objetivo(&self, _: &str, _: &serde_json::Value) -> Result<(), BackendError> {
        self.llamadas.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
    fn crear_mision(&self, _: &str) -> Result<DetalleMision, BackendError> {
        self.llamadas.fetch_add(1, Ordering::SeqCst);
        self.detalle_mision("fake")
    }
    fn cancelar_mision(&self, id: &str) -> Result<DetalleMision, BackendError> {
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
