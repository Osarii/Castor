use super::*;
use crate::objetivos::{Modo, NuevoObjetivo, Politica, TareaInput, Variante};
use crate::objetivos_store::{JsonObjetivosStore, ObjetivosStore};

#[test]
fn aprobar_tarea_registra_origen_y_es_idempotente() {
    let dir = std::env::temp_dir().join(format!("aprobar-{}", Uuid::new_v4()));
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let politica = Politica { modo: Modo::Supervisado, ..Politica::default() };
    let objetivo = NuevoObjetivo {
        cuenta_codex: None,
        cuenta_claude: None,
        cuenta_agy: None,
        solicitud_id: "objetivo-prueba".into(), titulo: "Prueba".into(), politica,
        tareas: vec![TareaInput { id: "t1".into(), criterio: "ok".into(), depende_de: vec![],
            variantes: vec![Variante { agente: "codex".into(), manifiesto: Value::Null }],
            revision_manual: true, archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None }],
    }.construir();
    store.crear(&objetivo).unwrap();
    drop(store);
    let ejecutor: Arc<dyn EjecutorMision> = Arc::new(crate::runner::EjecutorFailClosed);
    let datos = json!({"id":"objetivo-prueba", "tarea":"t1", "confirmado":true, "origen":"boton:TarjetaAprobacion"});
    let sin_confirmar = json!({"id":"objetivo-prueba", "tarea":"t1"});
    assert!(comando(&dir, ejecutor.clone(), "aprobar_tarea", sin_confirmar).unwrap_err().contains("confirmación"));
    let lista = comando(&dir, ejecutor.clone(), "listar", Value::Null).unwrap();
    for campo in ["base_integrada", "division_aplicada", "candidato_reversion", "historial_misiones", "uso_intentos", "diagnostico"] {
        assert!(lista[0]["tareas"][0].get(campo).is_some(), "falta campo {campo}");
    }
    comando(&dir, ejecutor.clone(), "aprobar_tarea", datos.clone()).unwrap();
    comando(&dir, ejecutor, "aprobar_tarea", datos).unwrap();
    let store = JsonObjetivosStore::abrir(&dir).unwrap();
    let eventos = store.eventos("objetivo-prueba").unwrap();
    let aprobaciones: Vec<_> = eventos.as_array().unwrap().iter().filter(|e| e["tipo"] == "aprobar_tarea").collect();
    assert_eq!(aprobaciones.len(), 1);
    assert_eq!(aprobaciones[0]["documento"]["origen"], "boton:TarjetaAprobacion");
    assert!(aprobaciones[0]["documento"]["hora"].as_str().is_some());
    drop(store);
    let _ = std::fs::remove_dir_all(dir);
}
