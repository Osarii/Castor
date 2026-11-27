# UI1 · Revisión de bugs del escritorio

## Corregidos

| Área | Hallazgo | Corrección |
| --- | --- | --- |
| Ventanas | Al minimizar o cerrar la ventana activa, el estado seguía señalando una ventana oculta y el foco podía quedar en un botón desmontado. | Se activa la última ventana visible; si todas están minimizadas, no se marca ninguna como activa. El foco vuelve a la ventana activa o a la barra. |
| Ventanas y barras | Varios controles medían entre 24 y 30 px, difíciles de pulsar. | Controles principales de ventana, barra y pestañas ampliados a 36 px sin añadir dependencias ni animaciones. |
| Pestañas | El cierre de pestañas solo era visible al pasar el puntero. | El cierre permanece visible en dispositivos sin hover y al recibir foco. |
| Navegador | «Nueva pestaña» sustituía la dirección escrita y navegaba a Google. | La acción ahora duplica la pestaña actual y se anuncia como tal; se desactiva si aún no hay página. El servicio actual exige una URL para crear pestañas. |
| Paleta | Las opciones eran `div` con un manejador de teclado vacío; el diálogo no confinaba Tab ni devolvía el foco al cerrar. | Opciones como botones, Tab dentro del diálogo y retorno del foco al control de origen. |
| Barra lateral | El árbol desplazado fuera de pantalla en ancho pequeño seguía en el orden de Tab. | Se aplica `inert` mientras el menú móvil está cerrado. |
| Reportes | Los tres diálogos carecían de nombre accesible, control de foco y cierre con Escape; algunos cierres no tenían etiqueta. | Título asociado, entrada y retorno de foco, ciclo de Tab, Escape y etiquetas para cerrar y quitar adjuntos. |
| Reportes | El contenido largo de los diálogos podía desbordar la ventana. | Desplazamiento en el fondo y el contenido, y ancho mínimo flexible. |
| Tablero y cambios | Botones de menú y anotación pequeños; el de anotación no era visible sin hover. | Área de 36 px y anotación visible en pantallas táctiles. |
| Foco y contraste | El anillo global usaba el rojo de acción, menos visible en modo oscuro; el buscador de la paleta eliminaba su contorno. | Anillo con `--focus-line` y señal de foco en el campo de la paleta. |

## Comprobaciones y límites

- Contraste calculado con los colores de `app.css` para texto secundario, terciario y primario sobre las superficies principales: entre 5,58:1 y 10,41:1. No equivale a medir todas las combinaciones que crean los módulos.
- `bun test src`: 270 pruebas correctas. `bun run check`: incluye límite de 950 líneas y revisión de Svelte.
- La reducción de movimiento conserva las reglas globales existentes en `app.css` y `lib/ui/accesibilidad.css`; estos cambios no añaden animaciones ni bucles.
- No se hizo prueba visual interactiva ni se ejecutó Playwright, Chromium o la aplicación Tauri, según las restricciones de UI1. Faltan comprobaciones manuales con datos reales, ambos temas, zoom de texto al 150 % y tamaños de ventana extremos.
- Duda de producto: el motor actual pide una URL al crear pestañas. Se eligió «Duplicar pestaña actual» para evitar navegación externa inesperada; una pestaña realmente vacía requeriría cambiar el contrato del motor fuera del área UI1.
