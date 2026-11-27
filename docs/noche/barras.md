# Barras del escritorio

- La barra de ventanas y «Añadir panel» está arriba, con el número de agentes trabajando. La navegación, las pestañas, la búsqueda, el uso de IA y el único control de tema están abajo. La versión queda discreta junto al tema y se oculta en ancho móvil.
- Se quitó la barra de estado. «Servidor local» era texto fijo: no comprobaba la conexión ni mostraba fallos. Los errores existentes de carga siguen en sus vistas y el aviso de actualización permanece, ahora sobre la barra inferior.
- El menú «Añadir panel» se despliega hacia abajo; el detalle de uso de IA, sobre la barra inferior. El recorrido explica las posiciones nuevas. La barra nativa de Tauri en macOS conserva su propia zona para el semáforo.
- Minimizar y restaurar conservan 600/320 ms. El cristal ya no participa en el fundido, el estado oculto usa visibilidad de la ventana y el vuelo no cambia una clase reactiva. Se reducen los elementos animados sin reservar capas permanentes para ventanas inactivas.

## Verificación y dudas

`bun test src` y `bun run check` pasaron. No se midió el tiempo por cuadro ni se probó visualmente en un Mac Intel Retina: el servicio de control de la app estaba indisponible. La mejora de fluidez es una hipótesis de implementación. La búsqueda abre la paleta central existente y «te necesitan» es un indicador, sin popover propio.
