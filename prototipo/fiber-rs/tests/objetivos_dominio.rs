//! Pruebas de dominio portadas de la rama original (amigo/feat-yubran) y
//! adaptadas al modelo de Quimera (`EjecutorMision`, `Bloqueada`, `Fallida`).
use fiber_rs::autonomia::comando;
use fiber_rs::misiones_activas::MisionesActivas;
use fiber_rs::objetivos::*;
use fiber_rs::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
use fiber_rs::runner::EjecutorMision;
use serde_json::json;
use std::sync::Arc;

fn manifiesto(agente: &str) -> serde_json::Value {
    json!({
        "schema":"orchestor.mission/v1","name":"Misión Test",
        "project":{"id":"p","repo":"/tmp/repo","base_commit":"0123456789abcdef0123456789abcdef01234567","test_command":"cargo test"},
        "objective":"Construir persistencia limpia",
        "assignments":[{"id":"asig-1","agent":agente,"write_scope":["src/main.rs"]}],
        "authorized_files":["src/main.rs"],
        "budget":{"max_provider_invocations":3,"max_repairs":0,"timeout_per_invocation_ms":60000}
    })
}

fn entrada() -> NuevoObjetivo {
    let i: NuevoObjetivo = serde_json::from_value(json!({"solicitud_id":uuid::Uuid::new_v4().to_string(),"titulo":"Objetivo durable", "politica": {
        "modo":"autonomo_controlado","intentos_por_agente":3,"intentos_totales":6,"sustituciones":1,"estancamiento":3
    }, "tareas":[{"id":"a","criterio":"Pruebas y auditoría pasan", "variantes":[
        {"agente":"codex","manifiesto":manifiesto("codex")},
        {"agente":"antigravity","manifiesto":manifiesto("antigravity")}
    ]}]})).unwrap();
    i.validar().expect("la entrada base debe ser válida");
    i
}

fn reservado(o: &mut Objetivo) {
    o.tareas[0].intentos += 1;
    o.tareas[0].intentos_agente += 1;
}

struct Temporal(std::path::PathBuf);
impl Temporal {
    fn nuevo() -> Self {
        let d = std::env::temp_dir().join(format!("quimera-dominio-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&d).unwrap();
        Self(d)
    }
}
impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct SinMision;
impl EjecutorMision for SinMision {
    fn ejecutar(
        &self,
        _: &str,
        _: &str,
        _: &str,
        _: &Arc<std::sync::atomic::AtomicBool>,
    ) -> Result<fiber_rs::evidence::EvidenciaCorrida, String> {
        Err("no debe ejecutarse".into())
    }
}

#[test]
fn crear_objetivo_fija_cuenta_elegida_respeta_explicita_y_es_idempotente() {
    use fiber_rs::cuentas_agente::AlmacenCuentas;
    let tmp = Temporal::nuevo();
    let cuentas = AlmacenCuentas::nuevo(&tmp.0, &tmp.0.join("usuario-falso"));
    cuentas.crear("uno").unwrap();
    cuentas.crear("dos").unwrap();
    cuentas.elegir("uno").unwrap();
    let mut datos = serde_json::to_value(entrada()).unwrap();
    datos["permisos_confirmados"] = json!(true);
    let resultado = comando(&tmp.0, Arc::new(SinMision), "crear", datos.clone()).unwrap();
    assert_eq!(resultado["cuenta_codex"], "uno");
    assert_eq!(resultado["pausado"], true);
    cuentas.elegir("dos").unwrap();
    let repetido = comando(&tmp.0, Arc::new(SinMision), "crear", datos).unwrap();
    assert_eq!(repetido, resultado);
    let mut explicita = entrada();
    explicita.cuenta_codex = Some("uno".into());
    let mut datos = serde_json::to_value(explicita).unwrap();
    datos["permisos_confirmados"] = json!(true);
    let resultado = comando(&tmp.0, Arc::new(SinMision), "crear", datos).unwrap();
    assert_eq!(resultado["cuenta_codex"], "uno");
    let mut invalida = entrada();
    invalida.cuenta_codex = Some("../fuera".into());
    assert!(comando(&tmp.0, Arc::new(SinMision), "crear", serde_json::to_value(&invalida).unwrap()).is_err());
    invalida.cuenta_codex = Some("inexistente".into());
    assert!(comando(&tmp.0, Arc::new(SinMision), "crear", serde_json::to_value(&invalida).unwrap()).is_err());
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
    assert_eq!(o.tareas[0].estado, EstadoTarea::Fallida);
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
    assert_eq!(o.tareas[0].estado, EstadoTarea::EsperandoAprobacion);
    let mut o = entrada().construir();
    reservado(&mut o);
    o.fallo(0, "BLOQUEO: alcance".into(), true);
    assert_eq!(o.tareas[0].variante, 0);
    assert_eq!(o.tareas[0].estado, EstadoTarea::Bloqueada);
}

#[test]
fn fallo_mantiene_firma_tecnica_y_expone_motivo_legible_limitado_en_utf8() {
    let mut o = entrada().construir();
    reservado(&mut o);
    let causa = format!("FAILED: razón {}", "á".repeat(700));
    let firma = format!("FAILED:{}", fiber_rs::contracts::sha256_hex(&causa));
    o.fallo_con_motivo(0, firma.clone(), causa, false);
    assert_eq!(o.tareas[0].firma_error.as_deref(), Some(firma.as_str()));
    assert_eq!(o.tareas[0].motivo.chars().count(), 600);
    assert!(o.tareas[0].motivo.starts_with("FAILED: razón"));
    assert!(!o.tareas[0].motivo.contains("BLOCKED:"));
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
    assert_eq!(o.tareas[0].estado, EstadoTarea::EsperandoAprobacion);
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
fn transaccion_fallida_no_cambia_estado_y_reapertura_conserva_contadores() {
    let dir = Temporal::nuevo();
    let mut db = JsonObjetivosStore::abrir(&dir.0).unwrap();
    let o = entrada().construir();
    db.crear(&o).unwrap();
    let eventos_antes = db.eventos(&o.id).unwrap().as_array().unwrap().len();
    let r = db.cambiar(&o.id, "no_debe_existir", &mut |o| {
        o.tareas[0].intentos = 99;
        Err("fallo".into())
    });
    assert!(r.is_err());
    assert_eq!(db.listar().unwrap()[0].tareas[0].intentos, 0);
    assert_eq!(db.eventos(&o.id).unwrap().as_array().unwrap().len(), eventos_antes);
    db.cambiar(&o.id, "reserva", &mut |o| {
        reservado(o);
        Ok(())
    })
    .unwrap();
    drop(db);
    let db = JsonObjetivosStore::abrir(&dir.0).unwrap();
    let o = db.listar().unwrap().remove(0);
    assert_eq!(o.tareas[0].intentos, 1);
    assert_eq!(o.tareas[0].intentos_agente, 1);
    assert_eq!(db.eventos(&o.id).unwrap().as_array().unwrap().len(), eventos_antes + 1);
}

#[test]
fn reordenar_rechaza_dependencias_fuera_de_orden_y_revision_obsoleta() {
    let dir = Temporal::nuevo();
    let ej: Arc<dyn EjecutorMision> = Arc::new(SinMision);
    let mut input = entrada();
    let mut segunda = input.tareas[0].clone();
    segunda.id = "b".into();
    segunda.depende_de = vec!["a".into()];
    input.tareas.push(segunda);
    let mut tercera = input.tareas[0].clone();
    tercera.id = "c".into();
    input.tareas.push(tercera);
    let o = input.construir();
    let mut db = JsonObjetivosStore::abrir(&dir.0).unwrap();
    db.crear(&o).unwrap();
    drop(db);
    let mal = json!({"id":o.id,"revision":0,"orden":["b","a","c"]});
    assert!(comando(&dir.0, ej.clone(), "reordenar_plan", mal).is_err());
    let bien = json!({"id":o.id,"revision":0,"orden":["c","a","b"]});
    comando(&dir.0, ej.clone(), "reordenar_plan", bien.clone()).unwrap();
    assert!(comando(&dir.0, ej, "reordenar_plan", bien).is_err());
    let db = JsonObjetivosStore::abrir(&dir.0).unwrap();
    let o = db.listar().unwrap().remove(0);
    assert_eq!(o.revision_plan, 1);
    assert_eq!(o.tareas[0].entrada.id, "c");
}

#[test]
fn paso_no_despacha_objetivo_pausado() {
    let dir = Temporal::nuevo();
    let mut db = JsonObjetivosStore::abrir(&dir.0).unwrap();
    let o = entrada().construir(); // nace pausado
    assert!(o.pausado);
    db.crear(&o).unwrap();
    let misiones = MisionesActivas::nueva(1);
    fiber_rs::autonomia::paso(&mut db, &SinMision, &dir.0, &misiones).unwrap();
    assert_eq!(db.listar().unwrap()[0].tareas[0].estado, EstadoTarea::Pendiente);
}

#[test]
fn cero_sustituciones_impide_rotar_aunque_queden_variantes() {
    let mut o = entrada().construir();
    o.politica.sustituciones = 0;
    for i in 0..3 {
        reservado(&mut o);
        o.fallo(0, format!("distinto-{i}"), false);
    }
    assert_eq!(o.tareas[0].variante, 0);
    assert_eq!(o.tareas[0].estado, EstadoTarea::Fallida);
}

#[test]
fn uso_observado_cuenta_recibos_y_no_inventa_tiempos() {
    let recibo = fiber_rs::evidence::ReciboInvocacion {
        rtk_tokens_ahorrados: None,
        contexto_codex: None,
        agent: "codex".into(), role: "implementer".into(), executable: "fake".into(),
        exit_code: 1, termination: "FAILED".into(), start_ms: Some(2), end_ms: Some(7),
        uso: None, modelo: None, costo_api: None, fecha_ms: None,
    };
    let mut recibos = vec![recibo.clone(), recibo];
    let uso = UsoObservado::desde_recibos(&recibos);
    assert_eq!(uso.invocaciones_por_proveedor["codex"], 2);
    assert_eq!(uso.duracion_ms, Some(10));
    recibos[1].end_ms = None;
    assert_eq!(UsoObservado::desde_recibos(&recibos).duracion_ms, None);
}

#[test]
fn estado_espera_integracion_de_fases_verificadas() {
    let mut o = entrada().construir();
    o.tareas[0].estado = EstadoTarea::Verificada;
    assert_eq!(o.estado(), EstadoObjetivo::Verificado);
    o.tareas[0].rama_fase = Some("fase-a".into());
    assert_eq!(o.estado(), EstadoObjetivo::EsperandoOperador);
    o.tareas[0].integrada_en = Some("commit-integrado".into());
    assert_eq!(o.estado(), EstadoObjetivo::Verificado);
}

#[test]
fn estado_sin_trabajo_despachable_espera_operador_y_respeta_pausa() {
    let mut o = entrada().construir();
    o.pausado = false;
    for estado in [EstadoTarea::Fallida, EstadoTarea::Parcial] {
        o.tareas[0].estado = estado;
        assert_eq!(o.estado(), EstadoObjetivo::EsperandoOperador);
    }
    o.pausado = true;
    assert_eq!(o.estado(), EstadoObjetivo::Pausado);
    o.pausado = false;
    o.tareas[0].estado = EstadoTarea::Pendiente;
    assert_eq!(o.estado(), EstadoObjetivo::EnCurso);
    o.tareas[0].estado = EstadoTarea::EnCurso;
    assert_eq!(o.estado(), EstadoObjetivo::EnCurso);
}
