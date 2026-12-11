//! Instrucciones compartidas por el planificador, implementador y auditor web.
pub const ENTREGA_LOCAL: &str = "Entrega ejecutable local. Si el pedido permite elegir persistencia, usa SQLite o archivos. Reserva PostgreSQL, MySQL y servicios externos para pedidos que los exijan. Evita cuentas, contraseñas y servicios globales por defecto. Para toda web asigna README.md a una fase y documenta los requisitos reales, preparación y un único comando de arranque cuando sea posible. Con frontend y backend, asigna al alcance de la fase de integración el lanzador raíz `bun --bun run quimera:dev` y los archivos de arranque y preparación que necesite. Debe iniciar y vigilar todos los procesos requeridos y aplicar migraciones, con datos temporales en QUIMERA_VERIFICACION=1. Escucha en HOST=127.0.0.1 y PORT para la web. Usa QUIMERA_PORT_2 a QUIMERA_PORT_4 para la API y servicios adicionales y dirige las peticiones web a la API real. Enlaza todo a localhost, usa las dependencias que Quimera instala al planificar; no encargues manifiestos ni lockfiles a las fases. Los servicios locales exigidos deben iniciarse desde el lanzador en la copia. El comando de arranque va en package.json como script quimera:dev o dev. quimera.arranque.json solo admite requisitos_sistema (lista de {programa, servicio, comando}) y endpoints (lista de rutas locales de salud); nunca pongas comando en la raíz. Ejemplo JSON completo y válido: {\"requisitos_sistema\":[{\"programa\":\"psql\",\"servicio\":\"PostgreSQL\",\"comando\":\"brew install postgresql@17\"}],\"endpoints\":[\"/api/salud\"]}. Si no se requieren programas del sistema usa requisitos_sistema: []. Incluye solo los requisitos reales y rutas de salud existentes; si no hay endpoints en el plan, decláralos aquí. \
Demuestra el flujo principal sobre los servicios reales, incluidas las acciones que modifican datos temporales y el resultado que debe verse. Deja selectores estables para el recorrido.";

pub const DISENO: &str = "Guía mínima de diseño web para toda fase frontend. Define una identidad adecuada al producto, con una paleta de contraste WCAG AA, jerarquía tipográfica clara y escala de espaciado consistente. Da presencia al encabezado y ordena las secciones según la tarea principal. Usa tarjetas o paneles con profundidad sutil cuando ayuden a agrupar contenido. Diseña para escritorio y móvil, con composición intencional y sin depender del formulario gris del navegador. Añade movimiento con propósito: entrada de secciones, respuesta hover, focus y active, carga con esqueletos o animación y transición de la vista previa cuando aparece un resultado. Respeta prefers-reduced-motion y conserva el significado de cada cambio de estado. Completa carga, vacío (mensaje útil o ilustración pertinente), error específico con su causa y acción cuando proceda, y éxito. Usa etiquetas asociadas, foco visible y navegación por teclado. Aplica la claridad funcional de DropZone y la jerarquía editorial de NØVA a la identidad propia del producto. Comprueba en navegador las vistas de escritorio y móvil.";

pub fn fase_visual(fase: &crate::planificacion_fases::FasePrevista) -> bool {
    fase.area == "frontend" || fase.ruta_captura.is_some()
}

#[cfg(test)]
mod tests {
    #[test]
    fn entrega_local_prioriza_sqlite_y_exige_arranque_real() {
        for requisito in [
            "SQLite o archivos",
            "pedidos que los exijan",
            "README.md",
            "quimera:dev",
        ] {
            assert!(super::ENTREGA_LOCAL.contains(requisito));
        }
    }
}
