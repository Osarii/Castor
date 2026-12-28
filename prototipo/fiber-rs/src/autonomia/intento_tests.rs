use super::*;

#[test]
fn exito_admite_solo_archivos_de_instalacion_registrados() {
    if crate::dependencias_stack::probar_compatibilidad() { return; }
    let m: ManifiestoMision = serde_json::from_value(json!({
        "schema":"orchestor.mission/v1", "objective":"Construir app",
        "project":{"id":"p", "repo":"/tmp/p", "base_commit":"a".repeat(40)},
        "authorized_files":["package.json"],
        "assignments":[{"id":"a","agent":"codex","write_scope":["package.json"]}]
    })).unwrap();
    let mut ev = evidencia_fallida("mision", &m, String::new());
    ev.status = "VERIFIED".into();
    ev.audit_verdict = Some("PASS".into());
    ev.changed_files = vec!["package.json".into()];
    assert!(es_exito(&ev, &m));
    ev.changed_files.push("bun.lock".into());
    assert!(!es_exito(&ev, &m));
    ev.extra = json!({"archivos_instalacion":["bun.lock"]});
    assert!(es_exito(&ev, &m));
    ev.changed_files.push("Cargo.lock".into());
    assert!(!es_exito(&ev, &m));
}

#[test]
fn reserva_suma_proveedores_repetidos_y_respeta_roles_del_manifiesto() {
    let dir = std::env::temp_dir().join(format!("reserva-{}", Uuid::new_v4()));
    let entrada: NuevoObjetivo = serde_json::from_value(json!({
        "solicitud_id":"reserva", "titulo":"Reserva",
        "politica":{"modo":"autonomo_controlado","intentos_por_agente":3,
            "intentos_totales":6,"sustituciones":0,"estancamiento":2},
        "tareas":[{"id":"fase","criterio":"ok","variantes":[{"agente":"claude","manifiesto":null}]}]
    })).unwrap();
    let mut obj = entrada.construir();
    obj.pausado = false;
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    store.crear(&obj).unwrap();
    let manifiesto: ManifiestoMision = serde_json::from_value(json!({
        "schema":"orchestor.mission/v1", "objective":"Reserva",
        "project":{"id":"p", "repo":"/tmp/p", "base_commit":"a".repeat(40)},
        "authorized_files":["a.rs"], "supervisor":"claude", "auditor":"codex",
        "assignments":[{"id":"a","agent":"claude","write_scope":["a.rs"]}]
    })).unwrap();
    registrar_intento(&mut store, "reserva", 0, "mision", "claude", 0, &manifiesto, None).unwrap();
    let reserva = &store.obtener("reserva").unwrap().tareas[0].uso_intentos[0];
    assert_eq!(reserva.reservadas_por_proveedor.get("claude"), Some(&2));
    assert_eq!(reserva.reservadas_por_proveedor.get("codex"), Some(&1));
    assert_eq!(reserva.reservadas_por_proveedor.values().sum::<u64>(), 3);
    drop(store);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn devuelve_reserva_en_cada_resultado_y_limita_el_siguiente_intento_al_restante() {
    let dir = std::env::temp_dir().join(format!("presupuesto-{}", Uuid::new_v4()));
    let entrada: NuevoObjetivo = serde_json::from_value(json!({
        "solicitud_id":"presupuesto", "titulo":"Presupuesto",
        "politica":{"modo":"autonomo_controlado","intentos_por_agente":5,
            "intentos_totales":5,"sustituciones":0,"estancamiento":5,"max_invocaciones":600},
        "tareas":[{"id":"fase","criterio":"ok","variantes":[{"agente":"codex","manifiesto":{
            "schema":"orchestor.mission/v1", "objective":"Presupuesto",
            "project":{"id":"p","repo":"/tmp/p","base_commit":"a".repeat(40)},
            "authorized_files":["a.rs"], "assignments":[{"id":"a","agent":"codex","write_scope":["a.rs"]}],
            "budget":{"max_provider_invocations":96}
        }}]}]
    })).unwrap();
    let mut o = entrada.construir();
    o.pausado = false;
    let m = serde_json::from_value(o.tareas[0].entrada.variantes[0].manifiesto.clone()).unwrap();
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    store.crear(&o).unwrap();
    let mut total = 0;
    for llamadas in [2, 0, 9] {
        let run = Uuid::new_v4().to_string();
        registrar_intento(&mut store, &o.id, 0, &run, "codex", 0, &m, None).unwrap();
        assert_eq!(store.obtener(&o.id).unwrap().invocaciones_reservadas, total + 96);
        let mut ev = evidencia_fallida(&run, &m, format!("Fallo tras {llamadas} invocaciones"));
        ev.provider_invocations = llamadas;
        store.cambiar(&o.id, "resultado_intento", &mut |o| {
            aplicar_resultado(o, 0, &ev, &m, &run, &Err("Sin repo".into()), None, false, &dir)
        }).unwrap();
        total += u64::from(llamadas);
        assert_eq!(store.obtener(&o.id).unwrap().invocaciones_reservadas, total);
    }
    assert_eq!(total, 11);
    store.cambiar(&o.id, "acotar_presupuesto", &mut |o| {
        o.politica.max_invocaciones = Some(35);
        Ok(())
    }).unwrap();
    let turno = registrar_intento(&mut store, &o.id, 0, "siguiente", "codex", 0, &m, None).unwrap();
    let o = store.obtener(&o.id).unwrap();
    assert_eq!(turno.tope_invocaciones, Some(24));
    assert_eq!(o.tareas[0].uso_intentos.last().unwrap().reservadas, 24);
    assert_eq!(o.invocaciones_reservadas, 35);
    assert!(!o.presupuesto_agotado());
    drop(store);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn sin_hilo_revierte_solo_su_reserva_y_pausa() {
    let entrada: NuevoObjetivo = serde_json::from_value(json!({
        "solicitud_id":"sin-hilo", "titulo":"Prueba",
        "politica":{"modo":"autonomo_controlado","intentos_por_agente":3,
            "intentos_totales":6,"sustituciones":0,"estancamiento":2},
        "tareas":[{"id":"fase","criterio":"ok","variantes":[{"agente":"codex","manifiesto":null}]}]
    })).unwrap();
    let mut previo = entrada.construir();
    previo.pausado = false;
    let mut obj = previo.clone();
    obj.tareas[0].estado = EstadoTarea::EnCurso;
    obj.tareas[0].mision = Some("otra-mision".into());
    let ajeno = obj.clone();
    revertir_sin_hilo(&mut obj, &previo, 0, "sin-hilo");
    assert_eq!(obj, ajeno);
    obj.tareas[0].mision = Some("sin-hilo".into());
    obj.tareas[0].intentos += 1;
    obj.tareas[0].intentos_agente += 1;
    obj.invocaciones_reservadas = 7 + previo.costo_intento(0);
    obj.tareas[0].uso_intentos.push(UsoIntento {
        mision: "sin-hilo".into(), agente: "codex".into(), reservadas: previo.costo_intento(0),
        reservadas_por_proveedor: Default::default(), uso_observado: None,
    });
    revertir_sin_hilo(&mut obj, &previo, 0, "sin-hilo");
    assert_eq!(obj.tareas[0], previo.tareas[0]);
    assert_eq!(obj.invocaciones_reservadas, 7);
    assert!(obj.pausado);
}

#[test]
fn cancelacion_prevalece_sobre_exito_y_fallo_sin_contarlos() {
    let entrada: NuevoObjetivo = serde_json::from_value(json!({
        "solicitud_id": uuid::Uuid::new_v4().to_string(), "titulo": "Cancelación",
        "politica": {"modo": "autonomo_controlado", "intentos_por_agente": 3,
            "intentos_totales": 6, "sustituciones": 0, "estancamiento": 2},
        "tareas": [{"id": "fase", "criterio": "Cambiar archivo", "variantes": [{
            "agente": "codex", "manifiesto": {
                "schema": "orchestor.mission/v1", "objective": "Cambiar archivo",
                "project": {"id": "prueba", "repo": "/tmp/prueba", "base_commit": "a".repeat(40)},
                "authorized_files": ["src/main.rs"],
                "assignments": [{"id": "fase", "agent": "codex", "write_scope": ["src/main.rs"]}]
            }
        }]}]
    })).unwrap();
    let manifiesto = serde_json::from_value(entrada.tareas[0].variantes[0].manifiesto.clone()).unwrap();
    let fase = ResultadoFase { rama: "fase".into(), commit: Some("b".repeat(40)) };
    for concurrente in [false, true] {
        for cancelado in [false, true] {
            for exito in [false, true] {
                let mut obj = entrada.clone().construir();
                obj.cancelado = cancelado;
                let t = &mut obj.tareas[0];
                t.estado = EstadoTarea::EnCurso;
                t.mision = Some("mision".into());
                t.repetidos = 1;
                t.firma_error = Some("fallo anterior".into());
                let mut evidencia = evidencia_fallida("mision", &manifiesto, "CANCELLED".into());
                if exito {
                    evidencia.status = "VERIFIED".into();
                    evidencia.audit_verdict = Some("PASS".into());
                }
                aplicar_resultado(&mut obj, 0, &evidencia, &manifiesto, "mision",
                    &Ok(("a".repeat(40), "main".into())), concurrente.then_some(&fase), !cancelado, Path::new("/tmp")).unwrap();
                let t = &obj.tareas[0];
                assert_eq!(t.estado, if cancelado { EstadoTarea::Descartada } else { EstadoTarea::EsperandoAprobacion });
                assert_eq!(t.repetidos, 1);
                assert_eq!(t.firma_error.as_deref(), Some("fallo anterior"));
                assert_eq!(obj.fases_verificadas_corrida, 0);
                assert!(t.commit_fase.is_none());
            }
        }
    }
}

#[test]
fn el_reintento_lleva_la_pista_solo_si_hubo_un_comando_negado() {
    let entrada: NuevoObjetivo = serde_json::from_value(json!({
        "solicitud_id": uuid::Uuid::new_v4().to_string(), "titulo": "Pista",
        "politica": {"modo": "autonomo_controlado", "intentos_por_agente": 3,
            "intentos_totales": 6, "sustituciones": 0, "estancamiento": 2},
        "tareas": [{"id": "fase", "criterio": "Cambiar archivo", "variantes": [{
            "agente": "antigravity", "manifiesto": {
                "schema": "orchestor.mission/v1", "objective": "Cambiar archivo",
                "project": {"id": "prueba", "repo": "/tmp/prueba", "base_commit": "a".repeat(40)},
                "authorized_files": ["src/main.rs"],
                "assignments": [{"id": "fase", "agent": "antigravity", "write_scope": ["src/main.rs"]}]
            }
        }]}]
    })).unwrap();
    let manifiesto = serde_json::from_value(entrada.tareas[0].variantes[0].manifiesto.clone()).unwrap();
    let mut obj = entrada.construir();
    let data = std::env::temp_dir().join(format!("pista-{}", uuid::Uuid::new_v4()));
    let tarea = &mut obj.tareas[0];
    tarea.mision = Some(uuid::Uuid::new_v4().to_string());
    tarea.motivo = "BLOCKED: IMPLEMENTER_NO_CHANGES: terminó sin modificar archivos".into();
    assert!(pista_comando_negado(&data, tarea, &manifiesto).is_none());
    tarea.motivo = format!("BLOCKED: Antigravity {}: find .", crate::proveedor_real::MARCA_COMANDO_NEGADO);
    assert!(pista_comando_negado(&data, tarea, &manifiesto).unwrap().contains("list_dir"));
}

fn objetivo_cupos_rotacion(pausado: bool, cuenta_fijada: Option<&str>) -> Objetivo {
    let entrada: NuevoObjetivo = serde_json::from_value(json!({
        "solicitud_id": uuid::Uuid::new_v4().to_string(), "titulo": "Cupos rotación",
        "politica": {"modo": "autonomo_controlado", "intentos_por_agente": 3,
            "intentos_totales": 6, "sustituciones": 0, "estancamiento": 2},
        "tareas": [{"id": "fase", "criterio": "ok", "cuenta": cuenta_fijada, "variantes": [{
            "agente": "codex", "manifiesto": {
                "schema": "orchestor.mission/v1", "objective": "ok",
                "project": {"id": "p", "repo": "/tmp/p", "base_commit": "a".repeat(40)},
                "authorized_files": ["src/main.rs"],
                "assignments": [{"id": "fase", "agent": "codex", "write_scope": ["src/main.rs"]}]
            }
        }]}]
    })).unwrap();
    let mut o = entrada.construir();
    o.pausado = pausado;
    o.tareas[0].estado = EstadoTarea::EnCurso;
    o.tareas[0].mision = Some("m1".into());
    o.tareas[0].intentos = 1;
    o.tareas[0].intentos_agente = 1;
    crate::rotacion_cuentas::registrar(&mut o, 0);
    o
}

fn evidencia_cupos(error: &str) -> EvidenciaCorrida {
    let m: ManifiestoMision = serde_json::from_value(json!({
        "schema": "orchestor.mission/v1", "objective": "ok",
        "project": {"id": "p", "repo": "/tmp/p", "base_commit": "a".repeat(40)},
        "authorized_files": ["src/main.rs"],
        "assignments": [{"id": "fase", "agent": "codex", "write_scope": ["src/main.rs"]}]
    })).unwrap();
    evidencia_fallida("m1", &m, error.into())
}

#[test]
fn cupos_espera_rota_y_conserva_pausado() {
    let ahora = 1_750_000_000u64;
    let error = "CEREBRO_CUPOS_ESPERA: codex sin cuota; reinicio en Unix 1750003600";

    // pausado = false -> rota y sigue false
    let data = std::env::temp_dir().join(format!("cupos-rotar-{}", uuid::Uuid::new_v4()));
    let almacen = crate::cuentas_agente::AlmacenCuentas::nuevo(&data, &data);
    almacen.crear("cuenta-2").unwrap();
    std::fs::create_dir_all(almacen.ruta(crate::cuentas_agente::PREDETERMINADA).unwrap()).unwrap();
    std::fs::write(almacen.ruta("cuenta-2").unwrap().join("auth.json"), "{}").unwrap();
    let mut o = objetivo_cupos_rotacion(false, None);
    let ev = evidencia_cupos(error);
    assert!(conciliar_cupos_con(&mut o, 0, &ev, &data, ahora, |o, i, d| {
        crate::rotacion_cuentas::rotar_en(o, i, d, &data, ahora);
    }));
    assert!(!o.pausado);
    assert_eq!(o.cuenta_codex.as_deref(), Some("cuenta-2"));
    assert_eq!(o.tareas[0].estado, EstadoTarea::Pendiente);
    assert!(o.tareas[0].espera_cuota.is_none());
    assert_eq!(o.avisos.len(), 1);
    let _ = std::fs::remove_dir_all(&data);

    // pausado = true -> rota y sigue true
    let data = std::env::temp_dir().join(format!("cupos-rotar-{}", uuid::Uuid::new_v4()));
    let almacen = crate::cuentas_agente::AlmacenCuentas::nuevo(&data, &data);
    almacen.crear("cuenta-2").unwrap();
    std::fs::create_dir_all(almacen.ruta(crate::cuentas_agente::PREDETERMINADA).unwrap()).unwrap();
    std::fs::write(almacen.ruta("cuenta-2").unwrap().join("auth.json"), "{}").unwrap();
    let mut o = objetivo_cupos_rotacion(true, None);
    assert!(conciliar_cupos_con(&mut o, 0, &ev, &data, ahora, |o, i, d| {
        crate::rotacion_cuentas::rotar_en(o, i, d, &data, ahora);
    }));
    assert!(o.pausado);
    assert_eq!(o.cuenta_codex.as_deref(), Some("cuenta-2"));
    assert_eq!(o.tareas[0].estado, EstadoTarea::Pendiente);
    assert!(o.tareas[0].espera_cuota.is_none());
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn cupos_espera_sin_otra_cuenta_o_tope_diario_o_fijada_no_rota() {
    let ahora = 1_750_000_000u64;
    let error = "CEREBRO_CUPOS_ESPERA: codex sin cuota; reinicio en Unix 1750003600";

    // Todas agotadas -> queda exactamente como hoy
    let data = std::env::temp_dir().join(format!("cupos-rotar-{}", uuid::Uuid::new_v4()));
    let almacen = crate::cuentas_agente::AlmacenCuentas::nuevo(&data, &data);
    std::fs::create_dir_all(almacen.ruta(crate::cuentas_agente::PREDETERMINADA).unwrap()).unwrap();
    let mut o = objetivo_cupos_rotacion(false, None);
    let ev = evidencia_cupos(error);
    assert!(conciliar_cupos_con(&mut o, 0, &ev, &data, ahora, |o, i, d| {
        crate::rotacion_cuentas::rotar_en(o, i, d, &data, ahora);
    }));
    assert!(o.pausado);
    assert_eq!(o.tareas[0].estado, EstadoTarea::EsperandoAprobacion);
    assert_eq!(o.tareas[0].motivo, error);
    assert!(o.tareas[0].espera_cuota.is_none());
    let _ = std::fs::remove_dir_all(&data);

    // Dos perfiles con la misma huella no se alternan
    let data = std::env::temp_dir().join(format!("cupos-rotar-{}", uuid::Uuid::new_v4()));
    let almacen = crate::cuentas_agente::AlmacenCuentas::nuevo(&data, &data);
    almacen.crear("clon").unwrap();
    let misma = r#"{"tokens":{"account_id":"misma-huella"}}"#;
    std::fs::create_dir_all(almacen.ruta(crate::cuentas_agente::PREDETERMINADA).unwrap()).unwrap();
    std::fs::write(almacen.ruta(crate::cuentas_agente::PREDETERMINADA).unwrap().join("auth.json"), misma).unwrap();
    std::fs::write(almacen.ruta("clon").unwrap().join("auth.json"), misma).unwrap();
    let mut o = objetivo_cupos_rotacion(false, None);
    assert!(conciliar_cupos_con(&mut o, 0, &ev, &data, ahora, |o, i, d| {
        crate::rotacion_cuentas::rotar_en(o, i, d, &data, ahora);
    }));
    assert!(o.pausado);
    assert_eq!(o.cuenta_codex, None);
    assert_eq!(o.tareas[0].estado, EstadoTarea::EsperandoAprobacion);
    assert_eq!(o.tareas[0].motivo, error);
    assert!(o.tareas[0].espera_cuota.is_none());
    let _ = std::fs::remove_dir_all(&data);

    // Tope diario no rota
    let data = std::env::temp_dir().join(format!("cupos-rotar-{}", uuid::Uuid::new_v4()));
    let almacen = crate::cuentas_agente::AlmacenCuentas::nuevo(&data, &data);
    almacen.crear("cuenta-2").unwrap();
    std::fs::create_dir_all(almacen.ruta(crate::cuentas_agente::PREDETERMINADA).unwrap()).unwrap();
    std::fs::write(almacen.ruta("cuenta-2").unwrap().join("auth.json"), "{}").unwrap();
    let mut o = objetivo_cupos_rotacion(false, None);
    let tope = "CEREBRO_CUPOS_ESPERA: tope diario de invocaciones alcanzado; vuelve después de las 00:00 UTC";
    let ev_tope = evidencia_cupos(tope);
    assert!(conciliar_cupos_con(&mut o, 0, &ev_tope, &data, ahora, |_, _, _| {
        panic!("tope diario no debe rotar");
    }));
    assert!(o.pausado);
    assert_eq!(o.tareas[0].estado, EstadoTarea::EsperandoAprobacion);
    assert_eq!(o.tareas[0].motivo, tope);
    assert_eq!(o.cuenta_codex, None);
    let _ = std::fs::remove_dir_all(&data);

    // Cuenta fijada no rota
    let mut o = objetivo_cupos_rotacion(false, Some(crate::cuentas_agente::PREDETERMINADA));
    assert!(conciliar_cupos_con(&mut o, 0, &ev, &data, ahora, |o, i, d| {
        crate::rotacion_cuentas::rotar_en(o, i, d, &data, ahora);
    }));
    assert!(o.pausado);
    assert_eq!(o.cuenta_codex, None);
    assert_eq!(o.tareas[0].estado, EstadoTarea::EsperandoAprobacion);
    assert_eq!(o.tareas[0].motivo, error);
    assert!(o.tareas[0].espera_cuota.is_none());
    let _ = std::fs::remove_dir_all(&data);
}
