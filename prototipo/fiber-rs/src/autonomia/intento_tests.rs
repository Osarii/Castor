use super::*;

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
    registrar_intento(&mut store, "reserva", 0, "mision", 3, "claude", 0, &manifiesto).unwrap();
    let reserva = &store.obtener("reserva").unwrap().tareas[0].uso_intentos[0];
    assert_eq!(reserva.reservadas_por_proveedor.get("claude"), Some(&2));
    assert_eq!(reserva.reservadas_por_proveedor.get("codex"), Some(&1));
    assert_eq!(reserva.reservadas_por_proveedor.values().sum::<u64>(), 3);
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
                    &Ok(("a".repeat(40), "main".into())), concurrente.then_some(&fase), !cancelado).unwrap();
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
