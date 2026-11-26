use super::*;
use crate::objetivos::{EstadoTarea, NuevoObjetivo, Politica, TareaInput, Variante};
use crate::objetivos_store::{JsonObjetivosStore, ObjetivosStore};

fn objetivo() -> Objetivo {
    NuevoObjetivo {
        cuenta_codex: None, cuenta_claude: None, cuenta_agy: None,
        solicitud_id: uuid::Uuid::new_v4().to_string(), titulo: "Prueba".into(),
        politica: Politica::default(),
        tareas: vec![TareaInput { id: "a".into(), criterio: "probar".into(), depende_de: vec![], variantes: vec![Variante { agente: "codex".into(), manifiesto: serde_json::json!({}) }], revision_manual: false, archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None }],
    }.construir()
}

#[test]
fn editar_cancelar_y_limites() {
    let mut o = objetivo();
    assert!(encolar(&mut o, " ", None, 0).is_err());
    assert!(encolar(&mut o, "a\0b", None, 0).is_err());
    assert!(encolar(&mut o, &"a".repeat(1001), None, 0).is_err());
    assert!(encolar(&mut o, "hola", Some("inexistente"), 0).is_err());
    encolar(&mut o, " hola ", None, 0).unwrap();
    let id = o.mensajes[0].id.clone();
    assert_eq!(o.mensajes[0].texto, "hola");
    editar(&mut o, &id, "adiós", 0).unwrap();
    cancelar(&mut o, &id).unwrap();
    assert!(editar(&mut o, &id, "otra", 0).is_err());
    for _ in 0..20 { encolar(&mut o, "pendiente", None, 0).unwrap(); }
    assert!(encolar(&mut o, "llena", None, 0).is_err());
}

#[test]
fn entrega_fifo_y_retorno_sin_recibos() {
    let mut o = objetivo();
    encolar(&mut o, "uno", Some("a"), 0).unwrap();
    encolar(&mut o, "dos", None, 0).unwrap();
    assert!(tomar(&mut o, "otra", "m1").notas == ["dos"]);
    assert_eq!(tomar(&mut o, "a", "m2").notas, ["uno"]);
    assert!(tomar(&mut o, "a", "m3").notas.is_empty());
    devolver_sin_recibos(&mut o, "m2");
    assert_eq!(tomar(&mut o, "a", "m4").notas, ["uno"]);
}

#[test]
fn limite_de_turno_y_objetivo_cancelado() {
    let mut o = objetivo();
    for _ in 0..5 { encolar(&mut o, &"a".repeat(1000), None, 0).unwrap(); }
    assert_eq!(tomar(&mut o, "a", "m1").notas.len(), 4);
    assert_eq!(tomar(&mut o, "a", "m2").notas.len(), 1);
    o.cancelado = true;
    assert!(encolar(&mut o, "otra", None, 0).is_err());
}

#[test]
fn historial_descarta_entregados_mas_antiguos() {
    let mut o = objetivo();
    for i in 0..101 {
        encolar(&mut o, &format!("nota {i}"), None, 0).unwrap();
        let mision = format!("m{i}");
        tomar(&mut o, "a", &mision);
    }
    assert_eq!(o.mensajes.len(), 100);
    assert_eq!(o.mensajes[0].texto, "nota 1");
}

#[test]
fn persiste_y_no_modifica_aprobacion_ni_presupuesto() {
    let data = std::env::temp_dir().join(format!("notas-{}", uuid::Uuid::new_v4()));
    let o = objetivo();
    let id = o.id.clone();
    let mut store = JsonObjetivosStore::abrir(&data).unwrap();
    store.crear(&o).unwrap();
    let previo = store.obtener(&id).unwrap();
    comando(&mut store, "encolar_mensaje", &id, &serde_json::json!({"texto":"nota"}), 0).unwrap();
    drop(store);
    let store = JsonObjetivosStore::abrir(&data).unwrap();
    let despues = store.obtener(&id).unwrap();
    assert_eq!(despues.mensajes.len(), 1);
    assert_eq!(despues.pausado, previo.pausado);
    assert_eq!(despues.invocaciones_reservadas, previo.invocaciones_reservadas);
    assert_eq!(despues.tareas[0].intento_aprobado, previo.tareas[0].intento_aprobado);
    drop(store);
    let _ = std::fs::remove_dir_all(data);
}

#[test]
fn fase_terminada_no_admite_notas_pero_siempre_se_puede_retirar() {
    let mut o = objetivo();
    encolar(&mut o, "antes", Some("a"), 0).unwrap();
    o.tareas[0].estado = EstadoTarea::Verificada;
    assert!(encolar(&mut o, "tarde", Some("a"), 0).is_err());
    o.cancelado = true;
    let id = o.mensajes[0].id.clone();
    cancelar(&mut o, &id).unwrap();
    assert_eq!(o.mensajes[0].estado, EstadoMensaje::Cancelado);
}

#[test]
fn no_acepta_clave_en_cola_ni_edicion() {
    let valor = "nota-falsa-123456";
    crate::secretos::guardar("CLAVE_NOTA_FALSA", valor).unwrap();
    let mut o = objetivo();
    assert!(encolar(&mut o, valor, None, 0).is_err());
    encolar(&mut o, "nota inocua", None, 0).unwrap();
    let id = o.mensajes[0].id.clone();
    assert!(editar(&mut o, &id, valor, 0).is_err());
    crate::secretos::borrar("CLAVE_NOTA_FALSA");
}
