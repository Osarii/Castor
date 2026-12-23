use super::instrucciones_planificacion;

#[test]
fn mini_tickets_encarga_crear_datos_con_cantidad_y_solucion_unica() {
    for cantidad in [10, 180] {
        let pedido = format!("Crear Mini Tickets con {cantidad} tickets fijos, tres soluciones y una sola correcta. Que Quimera lo decida.");
        let instrucciones = instrucciones_planificacion(&pedido);
        for criterio in ["encarga a una fase crearlos", "cantidad exacta pedida", "campos completos", "sin repetirse", "exactamente una correcta por ticket", "escribe esa decisión en el plan"] {
            assert!(instrucciones.contains(criterio));
        }
        assert!(instrucciones.ends_with(&format!("Solicitud: {pedido}")));
    }
}

#[test]
fn el_plan_pide_pruebas_dentro_de_cada_fase_de_codigo() {
    let t = instrucciones_planificacion("añadir repetir");
    assert!(t.contains("incluye en sus archivos las pruebas"));
    assert!(t.contains("no dejes las pruebas de una fase para otra posterior"));
    assert!(t.contains("Si el inventario está vacío"));
    assert!(t.contains("funcione desde la raíz del repositorio en el candidato aislado"));
    assert!(t.contains("rutas locales que empiezan con /, sin método, sin dominio y con valores de ejemplo en lugar de parámetros (por ejemplo /api/campanas/1)"));
    assert!(t.ends_with("Solicitud: añadir repetir"));
}
