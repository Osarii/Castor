use super::*;
use fiber_rs::objetivos::{EstadoTarea, NuevoObjetivo, Politica, TareaInput, Variante};
use fiber_rs::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
use serde_json::json;

#[test]
fn cupos_se_delega_sin_despertar_agentes_y_no_escribe_al_consultar() {
    let raiz = std::env::temp_dir().join(format!("cupos-tauri-{}", uuid::Uuid::new_v4()));
    let estado = ejecutar(&raiz, "cupos_estado", json!({}), |_, _| panic!("Consultar no inicia agentes")).unwrap();
    assert_eq!(estado["config"]["recordar"], false);
    assert!(!raiz.exists());
    let config = json!({"recordar":true,"diario":12,"escalera":{}});
    let estado = ejecutar(&raiz, "cupos_guardar", json!({"config":config}), |_, _| panic!("Configurar no inicia agentes")).unwrap();
    assert_eq!(estado["config"], config);
    assert!(ejecutar(&raiz, "cupos_confirmar", json!({}), |_, _| panic!("Confirmar no inicia agentes")).is_err());
    std::fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn veredicto_se_delega_sin_despertar_agentes_y_exige_identificadores() {
    let raiz = std::env::temp_dir().join(format!("veredicto-tauri-{}", uuid::Uuid::new_v4()));
    for accion in ["veredicto_analizar", "veredicto_integrar"] {
        let error = ejecutar(&raiz.join("cerebro"), accion, json!({}), |_, _| panic!("Revisar no inicia agentes")).unwrap_err();
        assert!(error.contains("Falta el objetivo"));
    }
    assert!(!raiz.exists());
}

#[test]
fn responder_despierta_el_objetivo_y_conserva_la_respuesta_si_no_arranca() {
    let raiz = std::env::temp_dir().join(format!("cerebro-tauri-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&raiz).unwrap();
    let repo = std::fs::canonicalize(&raiz).unwrap();
    let data = raiz.join("cerebro");
    let nuevo = || {
        let mut o = NuevoObjetivo { solicitud_id: uuid::Uuid::new_v4().to_string(), titulo:"Nombre".into(),
            cuenta_codex:None, cuenta_claude:None, cuenta_agy:None, politica:Politica::default(),
            tareas:vec![TareaInput { id:"a".into(), criterio:"Nombre".into(), depende_de:vec![],
                variantes:vec![Variante { agente:"codex".into(), manifiesto:json!({"project":{"repo":repo}}) }],
                revision_manual:false, archivos_aceptacion:vec![], prueba_aceptacion:None, cuenta:None }],
        }.construir();
        o.tareas[0].estado = EstadoTarea::EsperandoAprobacion;
        o.tareas[0].motivo = "CEREBRO_PREGUNTA: ¿Qué nombre?".into();
        o.tareas[0].mision = Some(uuid::Uuid::new_v4().to_string());
        o
    };
    for falla in [false, true] {
        let o = nuevo();
        let respuesta = format!("Nombre elegido {}", uuid::Uuid::new_v4());
        let mut store = JsonObjetivosStore::abrir(&raiz).unwrap(); store.crear(&o).unwrap(); drop(store);
        let datos = json!({"repo":repo,"objetivo":o.id,"tarea":"a","mision":o.tareas[0].mision,"respuesta":respuesta});
        let r = ejecutar(&data, "responder", datos.clone(), |ruta, id| {
            assert_eq!(ruta, raiz); assert_eq!(id, o.id);
            // El comando liberó el almacén antes de despertar al trabajador.
            let store = JsonObjetivosStore::abrir(&ruta).unwrap();
            let guardado = store.obtener(&id).unwrap();
            assert!(guardado.lista(0));
            assert!(guardado.mensajes.iter().any(|m| m.texto.ends_with(&respuesta)));
            if falla { Err("No se pudo iniciar hilo".into()) } else { Ok(()) }
        });
        assert_eq!(r.is_err(), falla);
        let store = JsonObjetivosStore::abrir(&raiz).unwrap();
        let guardado = store.obtener(&o.id).unwrap();
        assert_eq!(guardado.pausado, falla);
        assert_eq!(guardado.tareas[0].estado, EstadoTarea::Pendiente); drop(store);
        assert!(ejecutar(&data, "responder", datos, |_, _| panic!("No debe repetir el despacho")).is_err());
    }
    ejecutar(&data, "preguntas", json!({"repo":repo}), |_, _| panic!("Listar no despierta agentes")).unwrap();
    std::fs::remove_dir_all(raiz).unwrap();
}
