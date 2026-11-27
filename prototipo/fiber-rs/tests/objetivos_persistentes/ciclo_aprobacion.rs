use super::ayuda::*;
use std::fs;
use std::sync::Arc;
use serde_json::json;
use fiber_rs::autonomia::{comando, paso};
use fiber_rs::misiones_activas::MisionesActivas;
use fiber_rs::objetivos::*;
use fiber_rs::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
use uuid::Uuid;

#[test]
fn nota_se_entrega_en_el_siguiente_intento_serial() {
    let dir = std::env::temp_dir().join(format!("quimera-nota-{}", Uuid::new_v4()));
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let sid = Uuid::new_v4().to_string();
    let mut obj = crear_entrada_prueba(&sid).construir();
    obj.pausado = false;
    store.crear(&obj).unwrap();
    fiber_rs::mensajes_cola::encolar(&mut obj, "detalle", None, 0).unwrap();
    store.cambiar(&sid, "nota", &mut |o| { o.mensajes = obj.mensajes.clone(); Ok(()) }).unwrap();
    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));
    paso(&mut store, ejecutor.as_ref(), &dir, &MisionesActivas::nueva(1)).unwrap();
    assert_eq!(ejecutor.turnos.lock().unwrap().as_slice(), &[vec!["detalle".to_string()]]);
    assert_eq!(store.obtener(&sid).unwrap().mensajes[0].estado, fiber_rs::mensajes_cola::EstadoMensaje::Entregado);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn registro_de_intento_antes_de_despachar_y_politica_de_reintentos() {
    let dir = std::env::temp_dir().join(format!("quimera-test-intento-{}", Uuid::new_v4()));
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let sid = Uuid::new_v4().to_string();

    let m1 = crear_manifiesto_prueba("p1", "src/main.rs");
    let mut m2 = m1.clone();
    m2.assignments[0].agent = "antigravity".into();

    let mut entrada = crear_entrada_prueba(&sid);
    entrada.politica.modo = Modo::AutonomoControlado;
    entrada.politica.intentos_por_agente = 3;
    entrada.politica.intentos_totales = 6;
    entrada.politica.estancamiento = 2;
    entrada.tareas[0].variantes = vec![
        Variante {
            agente: "codex".into(),
            manifiesto: serde_json::to_value(m1).unwrap(),
        },
        Variante {
            agente: "antigravity".into(),
            manifiesto: serde_json::to_value(m2).unwrap(),
        },
    ];

    let mut obj = entrada.construir();
    obj.pausado = false;
    store.crear(&obj).unwrap();

    let ejecutor = Arc::new(EjecutorPrueba::nuevo(false));
    let misiones = MisionesActivas::nueva(1);

    // Intento 1: falla
    *ejecutor.error_personalizado.lock().unwrap() = Some("Error 1".into());
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    let o = store.obtener(&sid).unwrap();
    assert_eq!(o.tareas[0].intentos, 1);
    assert_eq!(o.tareas[0].intentos_agente, 1);
    assert_eq!(o.tareas[0].variante, 0);

    // Intento 2: falla con la MISMA firma -> Debe pausar por estancamiento (2 firmas consecutivas iguales)
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    let o = store.obtener(&sid).unwrap();
    assert_eq!(o.tareas[0].intentos, 2);
    assert_eq!(o.tareas[0].repetidos, 2);
    assert_eq!(o.tareas[0].estado, EstadoTarea::EsperandoAprobacion);
    assert!(o.tareas[0].motivo.contains("estancamiento"));

    // Operador aprueba nuevo intento con error distinto
    drop(store);
    comando(
        &dir,
        ejecutor.clone(),
        "aprobar_tarea",
        json!({ "id": sid, "tarea": "tarea-1", "confirmado": true, "origen": "prueba" }),
    )
    .unwrap();
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    *ejecutor.error_personalizado.lock().unwrap() = Some("Error 2 diferente".into());

    // Intento 3: tercer intento del primer agente
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    let o = store.obtener(&sid).unwrap();
    assert_eq!(o.tareas[0].intentos, 3);
    // Como el modo es autónomo controlado y se agotaron los 3 intentos de codex,
    // sustituye a antigravity (variante 1) y reinicia intentos_agente a 0,
    // pero NUNCA reinicia intentos totales (sigue en 3)
    assert_eq!(o.tareas[0].variante, 1);
    assert_eq!(o.tareas[0].intentos_agente, 0);
    assert_eq!(o.tareas[0].intentos, 3);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn verificacion_estricta_solo_con_pass_pruebas_y_alcance_limpio() {
    let dir = std::env::temp_dir().join(format!("quimera-test-verif-{}", Uuid::new_v4()));
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let sid = Uuid::new_v4().to_string();

    let mut obj = crear_entrada_prueba(&sid).construir();
    obj.pausado = false;
    store.crear(&obj).unwrap();

    let ejecutor = Arc::new(EjecutorPrueba::nuevo(true));
    let misiones = MisionesActivas::nueva(1);

    // 1. Si el auditor no emite PASS (ej. REPAIR) -> no se verifica
    *ejecutor.veredicto_auditoria.lock().unwrap() = Some("REPAIR".into());
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    assert_ne!(
        store.obtener(&sid).unwrap().tareas[0].estado,
        EstadoTarea::Verificada
    );

    // Reautorizar tarea y continuar objetivo en modo supervisado
    drop(store);
    comando(
        &dir,
        ejecutor.clone(),
        "aprobar_tarea",
        json!({ "id": sid, "tarea": "tarea-1", "confirmado": true, "origen": "prueba" }),
    )
    .unwrap();
    comando(&dir, ejecutor.clone(), "continuar", json!({ "id": sid })).unwrap();
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();

    // 2. Si se modificó un archivo fuera del alcance autorizado -> no se verifica
    store.cambiar(&sid, "nota", &mut |o| fiber_rs::mensajes_cola::encolar(o, "edita src/fuera_de_alcance.rs", None, 0)).unwrap();
    *ejecutor.veredicto_auditoria.lock().unwrap() = Some("PASS".into());
    *ejecutor.archivo_modificado.lock().unwrap() = "src/fuera_de_alcance.rs".into();
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    assert_eq!(ejecutor.turnos.lock().unwrap().last().unwrap(), &vec!["edita src/fuera_de_alcance.rs".to_string()]);
    assert_ne!(
        store.obtener(&sid).unwrap().tareas[0].estado,
        EstadoTarea::Verificada
    );

    // Reautorizar tarea y continuar objetivo
    drop(store);
    comando(
        &dir,
        ejecutor.clone(),
        "aprobar_tarea",
        json!({ "id": sid, "tarea": "tarea-1", "confirmado": true, "origen": "prueba" }),
    )
    .unwrap();
    comando(&dir, ejecutor.clone(), "continuar", json!({ "id": sid })).unwrap();
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();

    // 3. Con PASS, pruebas y alcance limpio -> VERIFICADA
    *ejecutor.archivo_modificado.lock().unwrap() = "src/main.rs".into();
    paso(&mut store, ejecutor.as_ref(), &dir, &misiones).unwrap();
    let o = store.obtener(&sid).unwrap();
    assert_eq!(o.tareas[0].estado, EstadoTarea::Verificada);
    // En modo supervisado, pausa el objetivo tras verificar una tarea
    assert!(o.pausado);

    let _ = fs::remove_dir_all(&dir);
}

