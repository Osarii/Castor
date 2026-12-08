use super::*;
use crate::{agents::{ConfigAgentes, EjecutorAgentes}, isolation::{Aislamiento, SalidaAislada, SolicitudAislada},
    mission::ManifiestoMision, objetivos::{NuevoObjetivo, Politica, TareaInput, Variante, UsoIntento}, runner::EjecutorMision};
use std::sync::{Arc, atomic::AtomicBool};

struct Entorno { raiz: std::path::PathBuf, repo: std::path::PathBuf, data: std::path::PathBuf, m: ManifiestoMision }
impl Entorno {
    fn nuevo() -> Self {
        let raiz = std::env::temp_dir().join(format!("preguntas-{}", uuid::Uuid::new_v4()));
        let repo = raiz.join("repo");
        fs::create_dir_all(&repo).unwrap();
        let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let m = serde_json::from_value(json!({"schema":"orchestor.e2e-manifest/v1", "project":{
            "id":"p", "repo":repo, "base_commit":base, "test_command":"true"}, "objective":"Resolver",
            "assignments":[{"id":"a", "agent":"codex", "write_scope":["src/**"]}],
            "authorized_files":["src/**"]})).unwrap();
        Self { data: raiz.join("datos"), raiz, repo, m }
    }
    fn objetivo(&self) -> Objetivo {
        NuevoObjetivo { solicitud_id:uuid::Uuid::new_v4().to_string(), titulo:"Pregunta real del turno".into(),
            cuenta_codex:None, cuenta_claude:None, cuenta_agy:None, politica:Politica::default(),
            tareas:vec![TareaInput { id:"a".into(), criterio:"Resolver".into(), depende_de:vec![],
                variantes:vec![Variante { agente:"codex".into(), manifiesto:serde_json::to_value(&self.m).unwrap() }],
                revision_manual:false, archivos_aceptacion:vec![], prueba_aceptacion:None, cuenta:None }],
        }.construir()
    }
    fn ejecutar(&self, mision: &str, turno: crate::turno_operador::TurnoOperador) -> EvidenciaCorrida {
        struct AgentePregunta;
        impl Aislamiento for AgentePregunta {
            fn nombre(&self) -> &'static str { "prueba-pregunta" }
            fn ejecutar(&self, s: &SolicitudAislada) -> Result<SalidaAislada, String> {
                if s.programa == "supervisor-prueba" {
                    if s.args.iter().any(|p| p.contains("DIFF") || p.contains("diff")) {
                        return Ok(SalidaAislada { exit_code:0, stderr:String::new(), stdout:r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[],\"reviewed_files\":[\"src/nombre.txt\"]}"}"#.into() });
                    }
                    return Ok(SalidaAislada { exit_code:0, stderr:String::new(), stdout:r#"{"result":"{\"instrucciones_por_agente\":{\"codex\":\"Resolver\"}}"}"#.into() });
                }
                if s.programa == "pruebas-prueba" {
                    assert_eq!(fs::read_to_string(s.cwd.join("src/nombre.txt")).unwrap(), "Quimera");
                    return Ok(SalidaAislada { exit_code:0, stderr:String::new(), stdout:"test nombre ... ok\n1 passed; 0 failed".into() });
                }
                assert_eq!(s.programa, "implementador-prueba", "No debe haber pruebas ni auditoría durante la espera");
                let p = s.args.iter().find(|a| a.contains("Resolver")).unwrap();
                if p.contains("Respuesta del operador") { assert!(p.contains("¿Qué nombre") && p.contains("Quimera")); }
                if p.contains("Terminar") {
                    fs::create_dir_all(s.cwd.join("src")).unwrap();
                    fs::write(s.cwd.join("src/nombre.txt"), "Quimera").unwrap();
                    return Ok(SalidaAislada { exit_code:0, stdout:String::new(), stderr:String::new() });
                }
                if p.contains("Fuera del alcance") { fs::write(s.cwd.join("fuera.txt"), "Cambio no autorizado").unwrap(); }
                fs::create_dir_all(s.cwd.join(".quimera")).unwrap();
                fs::write(s.cwd.join(ARCHIVO), "¿Qué nombre debe mostrar el proyecto?").unwrap();
                Ok(SalidaAislada { exit_code:0, stdout:String::new(), stderr:String::new() })
            }
        }
        let cfg = ConfigAgentes { claude_bin:"supervisor-prueba".into(), codex_bin:"implementador-prueba".into(), agy_bin:"no-usar".into(),
            home_dir:self.raiz.clone(), codex_home:self.raiz.clone(), claude_config_dir:self.raiz.clone(), agy_home:self.raiz.clone(),
            worktree:self.repo.clone(), permitir_llavero_agy:false};
        let mut m = self.m.clone(); m.turno = turno;
        EjecutorAgentes::nuevo(cfg, m, vec!["pruebas-prueba".into()], false, Arc::new(AgentePregunta))
            .con_directorio_actividad(Some(self.data.clone()))
            .ejecutar(mision, "p", "Resolver", &Arc::new(AtomicBool::new(false))).unwrap()
    }
    fn reservar(&self, o: &mut Objetivo, id: &str) {
        o.pausado = false;
        o.invocaciones_reservadas += 3;
        let t = &mut o.tareas[0];
        t.estado = EstadoTarea::EnCurso; t.mision = Some(id.into()); t.intentos += 1; t.intentos_agente += 1;
        t.historial_misiones.push(id.into());
        t.uso_intentos.push(UsoIntento { mision:id.into(), agente:"codex".into(), reservadas:3,
            reservadas_por_proveedor:Default::default(), uso_observado:None });
    }
    fn datos(&self, o: &Objetivo, id: &str) -> Value {
        json!({"repo":self.repo, "objetivo":o.id, "tarea":"a", "mision":id, "respuesta":"Quimera"})
    }
}
impl Drop for Entorno { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.raiz); } }

#[test]
fn motor_comando_reinicio_respuesta_y_pregunta_repetida() {
    let e = Entorno::nuevo();
    assert_eq!(comando(&e.data.join("cerebro"), "preguntas", json!({"repo":e.repo})).unwrap(), json!([]));
    assert!(!e.data.exists());
    let id = uuid::Uuid::new_v4().to_string();
    let ev = e.ejecutar(&id, Default::default());
    assert!(es_pregunta(&ev), "{ev:?}");
    assert_eq!(ev.receipts.len(), 2);
    assert!(ev.audit_verdict.is_none()); assert!(ev.changed_files.is_empty());
    let mut o = e.objetivo(); e.reservar(&mut o, &id);
    let mut store = JsonObjetivosStore::abrir(&e.data).unwrap(); store.crear(&o).unwrap();
    crate::objetivo_resultado::guardar_resultado(&e.data, &ev).unwrap();
    drop(store);
    // Reinicio después de guardar evidencia, antes de conciliarla con la tarea.
    let mut store = JsonObjetivosStore::abrir(&e.data).unwrap();
    crate::objetivo_reinicio::recuperar(&mut store, &e.data).unwrap();
    let o = store.obtener(&o.id).unwrap();
    assert!(esperando(&o.tareas[0])); assert!(!o.lista(0));
    assert_eq!((o.tareas[0].intentos, o.tareas[0].intentos_agente, o.tareas[0].repetidos), (0,0,0));
    assert_eq!(o.invocaciones_reservadas, 2);
    crate::objetivo_reinicio::recuperar(&mut store, &e.data).unwrap();
    assert_eq!(store.obtener(&o.id).unwrap().invocaciones_reservadas, 2, "Reabrir una espera no cambia su cuota");
    drop(store);
    let data = e.data.join("cerebro");
    let lista = comando(&data, "preguntas", json!({"repo":e.repo})).unwrap();
    assert_eq!(lista[0]["mision"], id); assert!(lista[0]["pregunta"].as_str().unwrap().contains("¿Qué nombre"));
    let v = e.datos(&o, &id);
    comando(&data, "responder", v.clone()).unwrap();
    assert!(comando(&data, "responder", v.clone()).is_err());
    let mut store = JsonObjetivosStore::abrir(&e.data).unwrap();
    let mut o = store.obtener(&o.id).unwrap(); assert!(o.lista(0));
    let id2 = uuid::Uuid::new_v4().to_string();
    let turno = crate::mensajes_cola::tomar(&mut o, "a", &id2);
    let ev2 = e.ejecutar(&id2, turno); assert!(es_pregunta(&ev2));
    e.reservar(&mut o, &id2);
    assert!(conciliar(&mut o, 0, &ev2, false));
    assert!(!conciliar(&mut o, 0, &ev2, false), "Conciliar dos veces no devuelve cuota dos veces");
    store.cambiar(&o.id, "segunda_pregunta", &mut |actual| { *actual = o.clone(); Ok(()) }).unwrap(); drop(store);
    assert!(comando(&data, "responder", v).is_err(), "Una respuesta vieja no responde una pregunta repetida");
    comando(&data, "cancelar_pregunta", e.datos(&o, &id2)).unwrap();
    assert!(comando(&data, "responder", e.datos(&o, &id2)).is_err());
    let store = JsonObjetivosStore::abrir(&e.data).unwrap();
    let o = store.obtener(&o.id).unwrap(); assert_eq!(o.tareas[0].estado, EstadoTarea::Descartada);
    assert_eq!(o.tareas[0].repetidos, 0); assert_eq!(o.invocaciones_reservadas, 4);
}

#[test]
fn validacion_redaccion_sin_pregunta_y_entrega_vieja() {
    let e = Entorno::nuevo(); assert_eq!(recoger(&e.repo).unwrap(), None);
    fs::create_dir_all(e.repo.join(".quimera")).unwrap();
    for bytes in [vec![], b" \n".to_vec(), vec![255], b"a\0b".to_vec(), vec![b'a';2049]] {
        fs::write(e.repo.join(ARCHIVO), &bytes).unwrap(); assert!(recoger(&e.repo).is_err());
        assert_eq!(fs::read(e.repo.join(ARCHIVO)).unwrap(), bytes);
    }
    let clave = format!("privada-{}", uuid::Uuid::new_v4());
    crate::secretos::guardar("PREGUNTA_PRUEBA", &clave).unwrap();
    fs::write(e.repo.join(ARCHIVO), format!("¿Sirve {clave}? ghp_secretoNoGuardar123")).unwrap();
    let p = recoger(&e.repo).unwrap().unwrap(); assert!(!p.contains(&clave)); assert!(!p.contains("secretoNoGuardar"));
    crate::secretos::borrar("PREGUNTA_PRUEBA");
    preparar(&e.repo).unwrap(); assert_eq!(recoger(&e.repo).unwrap(), None);
}

#[cfg(unix)]
#[test]
fn rechaza_enlaces_y_no_lee_fuera_del_worktree() {
    let e = Entorno::nuevo(); let fuera = e.raiz.join("fuera"); fs::create_dir_all(&fuera).unwrap();
    fs::write(fuera.join("pregunta.md"), "No leer").unwrap();
    std::os::unix::fs::symlink(&fuera, e.repo.join(".quimera")).unwrap();
    assert!(recoger(&e.repo).is_err()); assert!(preparar(&e.repo).is_err());
    assert_eq!(fs::read_to_string(fuera.join("pregunta.md")).unwrap(), "No leer");
}

#[test]
fn cancelar_gana_y_respuestas_invalidas_no_alteran_el_almacen() {
    let e = Entorno::nuevo(); let id = uuid::Uuid::new_v4().to_string();
    let ev = e.ejecutar(&id, Default::default());
    let mut o = e.objetivo(); e.reservar(&mut o, &id);
    let mut cancelado = o.clone(); cancelado.cancelado = true;
    assert!(conciliar(&mut cancelado, 0, &ev, false)); assert!(!esperando(&cancelado.tareas[0]));
    assert_eq!(cancelado.invocaciones_reservadas, 2);
    assert_eq!(cancelado.tareas[0].intentos, 0);
    let mut fase = o.clone(); assert!(conciliar(&mut fase, 0, &ev, true)); assert!(!esperando(&fase.tareas[0]));
    assert!(conciliar(&mut o, 0, &ev, false));
    let mut store = JsonObjetivosStore::abrir(&e.data).unwrap(); store.crear(&o).unwrap(); drop(store);
    let data = e.data.join("cerebro"); let antes = fs::read(e.data.join("objetivos.json")).unwrap();
    for respuesta in ["".into(), "a\0b".into(), "界".repeat(901)] {
        let mut v = e.datos(&o, &id); v["respuesta"] = json!(respuesta);
        assert!(comando(&data, "responder", v).is_err()); assert_eq!(fs::read(e.data.join("objetivos.json")).unwrap(), antes);
    }
    let mut store = JsonObjetivosStore::abrir(&e.data).unwrap();
    store.cambiar(&o.id, "cancelar", &mut |o| { o.cancelado = true; Ok(()) }).unwrap(); drop(store);
    assert!(comando(&data, "responder", e.datos(&o, &id)).is_err());
}

#[test]
fn despacho_espera_sin_consumir_y_termina_con_la_respuesta_tras_reabrir() {
    struct Ejecutor(Entorno);
    impl EjecutorMision for Ejecutor {
        fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> { panic!("Falta manifiesto") }
        fn ejecutar_manifiesto(&self, m: &ManifiestoMision, id: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
            Ok(self.0.ejecutar(id, m.turno.clone()))
        }
    }
    let ejecutor = Ejecutor(Entorno::nuevo()); let e = &ejecutor.0;
    let mut o = e.objetivo(); o.pausado = false;
    o.tareas[0].entrada.prueba_aceptacion = Some("nombre".into());
    let mut store = JsonObjetivosStore::abrir(&e.data).unwrap(); store.crear(&o).unwrap();
    let misiones = crate::misiones_activas::MisionesActivas::nueva(1);
    let paso = |store: &mut dyn ObjetivosStore| crate::autonomia::paso_objetivo(store, &ejecutor, &e.data, &misiones, &o.id).unwrap();
    assert!(paso(&mut store));
    let esperando = store.obtener(&o.id).unwrap(); assert!(super::esperando(&esperando.tareas[0]));
    let cuota = esperando.invocaciones_reservadas;
    assert_eq!(cuota, 2);
    for _ in 0..3 { assert!(!paso(&mut store)); }
    assert_eq!(store.obtener(&o.id).unwrap().invocaciones_reservadas, cuota);
    drop(store);
    let mut v = e.datos(&esperando, esperando.tareas[0].mision.as_deref().unwrap());
    v["respuesta"] = json!("Quimera. Terminar");
    comando(&e.data.join("cerebro"), "responder", v).unwrap();
    let mut store = JsonObjetivosStore::abrir(&e.data).unwrap();
    crate::objetivo_reinicio::recuperar(&mut store, &e.data).unwrap();
    assert!(paso(&mut store));
    let terminado = store.obtener(&o.id).unwrap();
    assert_eq!(terminado.tareas[0].estado, EstadoTarea::Verificada, "{}", terminado.tareas[0].motivo);
    assert_eq!(terminado.tareas[0].intentos, 1);
    assert_eq!(terminado.tareas[0].repetidos, 0);
    assert!(!paso(&mut store));
}

#[test]
fn pregunta_larga_y_respuesta_llegan_juntas_antes_de_notas_anteriores() {
    let e = Entorno::nuevo(); let id = uuid::Uuid::new_v4().to_string();
    let mut ev = e.ejecutar(&id, Default::default());
    ev.error = Some(format!("{PREFIJO}{}", "x".repeat(2048)));
    let mut o = e.objetivo(); e.reservar(&mut o, &id); assert!(conciliar(&mut o, 0, &ev, false));
    for _ in 0..3 { crate::mensajes_cola::encolar(&mut o, &"n".repeat(1000), Some("a"), super::super::lecciones::ahora()).unwrap(); }
    let mut store = JsonObjetivosStore::abrir(&e.data).unwrap(); store.crear(&o).unwrap(); drop(store);
    comando(&e.data.join("cerebro"), "responder", e.datos(&o, &id)).unwrap();
    let store = JsonObjetivosStore::abrir(&e.data).unwrap(); let mut o = store.obtener(&o.id).unwrap();
    let turno = crate::mensajes_cola::tomar(&mut o, "a", "siguiente");
    let texto = turno.notas.join("");
    assert!(texto.contains(&"x".repeat(2048)));
    assert!(texto.contains("Respuesta del operador a tu última pregunta: Quimera"));
    assert!(o.mensajes.iter().any(|m| m.estado == crate::mensajes_cola::EstadoMensaje::Pendiente));
}

#[test]
fn preguntar_no_permite_saltar_la_validacion_del_alcance() {
    let e = Entorno::nuevo();
    let mut turno = crate::turno_operador::TurnoOperador::default();
    turno.notas.push("Fuera del alcance".into());
    let ev = e.ejecutar(&uuid::Uuid::new_v4().to_string(), turno);
    assert!(!es_pregunta(&ev));
    assert!(ev.error.unwrap().contains("SCOPE_VIOLATION"));
}
