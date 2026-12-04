# Rediseño de escritorio

- **Proyectos y Trabajo.** Comparten la ventana principal. El Launchpad y la barra de Trabajo abren el mismo explorador de repositorios, que antes quedaba sin montar. A la derecha se mantiene la bandeja por estado o se abre el repositorio o la tarea elegida. En ventanas estrechas el explorador ocupa una sola columna y devuelve la vista al detalle al seleccionar.
- **Proyectos.** Explorador, tablero y detalle usan filas compactas y una barra corta. El tablero reúne el estado de Git, las tareas y las notas del repositorio. Las acciones de continuación y recuperación siguen disponibles en la fila de la tarea que corresponde.
- **Trabajo.** La bandeja mantiene la búsqueda, los filtros, las vistas rápidas y los atajos. El detalle conserva las pestañas de la tarea. Trabajo persistente usa una lista de objetivos junto al detalle, con fases, actividad y evidencia en filas desplegables. La Biblioteca usa el mismo formato compacto para buscar y leer resultados.
- **Terminales.** Una fila muestra el estado y las acciones. La carpeta, la CLI y la ayuda se abren en un desplegable que no reduce la pantalla. El ajuste de xterm usa el espacio restante y deja libre la esquina inferior izquierda cuando la ventana coincide con el Launchpad.
- **Cerebro.** Ocho secciones en una barra lateral que pasa a navegación horizontal en ventanas estrechas. Cada sección carga al elegirla. Cupos y Gasto editan partes de la misma configuración y Veredicto abre la revisión existente al elegir una fase pendiente de integración.
- **Estilo y acceso.** Se usaron los tokens claro y oscuro de Quimera, azul pastel para el tinte y rojo de marca para la acción primaria y la selección. Los controles tienen foco visible, altura táctil y movimiento reducido.

## Verificación

`bun test src`, `bun run check` y `bun scripts/lineas.ts` en verde. El sandbox bloqueó la ejecución de Playwright y el servidor local. Quedaron sin ver las cuatro vistas en tema claro y oscuro, sus tamaños ancho y estrecho, y el prompt con una sesión Tauri real.
