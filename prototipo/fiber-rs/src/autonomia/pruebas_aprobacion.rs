use super::*;
use crate::objetivos::{Modo, NuevoObjetivo, Politica, TareaInput, Variante};
use crate::objetivos_store::{JsonObjetivosStore, ObjetivosStore};

#[test]
fn aprobar_tarea_registra_origen_y_es_idempotente() {
    let dir = std::env::temp_dir().join(format!("aprobar-{}", Uuid::new_v4()));
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let politica = Politica { modo: Modo::Supervisado, max_fases_por_corrida: Some(1), ..Politica::default() };
    let mut objetivo = NuevoObjetivo {
        cuenta_codex: None,
        cuenta_claude: None,
        cuenta_agy: None,
        solicitud_id: "objetivo-prueba".into(), titulo: "Prueba".into(), politica,
        tareas: vec![TareaInput { id: "t1".into(), criterio: "ok".into(), depende_de: vec![],
            variantes: vec![Variante { agente: "codex".into(), manifiesto: Value::Null }],
            revision_manual: true, archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None }],
    }.construir();
    objetivo.fases_verificadas_corrida = 1;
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
    comando(&dir, ejecutor.clone(), "aprobar_tarea", datos.clone()).unwrap();
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    let aprobado = store.obtener("objetivo-prueba").unwrap();
    assert!(!aprobado.pausado);
    assert_eq!(aprobado.fases_verificadas_corrida, 0);
    let eventos = store.eventos("objetivo-prueba").unwrap();
    let aprobaciones: Vec<_> = eventos.as_array().unwrap().iter().filter(|e| e["tipo"] == "aprobar_tarea").collect();
    assert_eq!(aprobaciones.len(), 1);
    assert_eq!(aprobaciones[0]["documento"]["detalle"]["origen"], "boton:TarjetaAprobacion");
    assert!(aprobaciones[0]["documento"]["detalle"]["hora"].as_str().is_some());
    store.cambiar("objetivo-prueba", "pausa_entre_fases", &mut |o| {
        o.pausado = true;
        o.fases_verificadas_corrida = 1;
        Ok(())
    }).unwrap();
    drop(store);
    comando(&dir, ejecutor, "aprobar_tarea", datos).unwrap();
    let store = JsonObjetivosStore::abrir(&dir).unwrap();
    let reanudado = store.obtener("objetivo-prueba").unwrap();
    assert!(!reanudado.pausado);
    assert_eq!(reanudado.fases_verificadas_corrida, 0);
    assert!(reanudado.lista(0));
    drop(store);
    let _ = std::fs::remove_dir_all(dir);
}
