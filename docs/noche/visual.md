# V1 · coherencia visual de Quimera

## Alcance y criterio

Revisión del marco de escritorio, controles compartidos y navegación de Android en claro y oscuro. Se contrastaron `APARIENCIA-DESKA.md`, `ESCRITORIO-QUIMERA.md`, `ACCESIBILIDAD.md`, los tokens de `src/app.css` y la [referencia pública de Deska](https://deska.dev/). Se usaron los criterios de Impeccable (modo de operación: precisión y legibilidad) y Design Critique (primera impresión, uso, jerarquía, consistencia y accesibilidad). La referencia aporta la idea de un espacio de trabajo con paneles; Quimera conserva su composición, marca, funciones y paleta propias.

## Auditoría y ajustes

| Aspecto | Hallazgo | Ajuste V1 |
| --- | --- | --- |
| Jerarquía y tipografía | El título de cada ventana estaba a 11 px, por debajo de las etiquetas secundarias compartidas. | Usa `--f-sec` (12 px), la escala ya definida. Las vistas conservan sus títulos y contenido. |
| Ritmo y superficies | El escritorio ya separa barra, ventanas y paneles mediante espacios, bordes y elevación; móvil usa tarjetas y una barra inferior fija. | Se mantuvieron esos patrones para evitar mayor densidad, efectos o capas. |
| Iconos y estados | Los iconos usan el componente común, pero el estado activo de la barra móvil repetía una regla oscura con rojo de acción poco legible. | El activo usa `--pri-t` en ambos temas; se eliminó la regla duplicada. |
| Claro y oscuro | El hover del CTA móvil podía convertir el fondo oscuro en rosa claro sin cambiar el texto blanco. La insignia de avisos usaba blanco también sobre el amarillo de aviso oscuro. | El CTA conserva su color de acción y varía solo su brillo; la insignia usa el fondo del tema como tinta. |
| Foco | Botones y campos compartidos, además de controles móviles, usaban `--pri` para el foco; en oscuro ese token está pensado como relleno. | Los anillos usan `--focus-line`, rojo oficial en claro y azul oficial en oscuro. |

Para las parejas sólidas de los tokens, el contraste calculado es 9,16:1 (`#8C0E03` sobre `#F6FAF9`), 10,28:1 (`#FFB8AE` sobre `#211B1B`), 6,81:1 (texto claro sobre aviso claro) y 11,37:1 (texto oscuro sobre aviso oscuro). Los fondos translúcidos y estados superpuestos requieren comprobación visual en la app.

## Resultado y límites

- Cambios solo de CSS en componentes existentes; sin datos nuevos, dependencias, fuentes adicionales, animaciones ni trabajo Rust. Las acciones, navegación y servicios conservan su comportamiento.
- `bun test src`: 288 pruebas correctas. `bun run check`: cero errores y avisos; máximo de 950 líneas. `impeccable detect --json` sobre los dos componentes Svelte modificados: sin hallazgos. `git diff --check`: correcto.
- Pendiente: comprobar visualmente las superficies reales de Tauri y Android en ambos temas, con texto al 150 %, nombres largos, teclado y estados de conexión. No se ejecutó una captura interactiva por la prohibición de Chromium y Playwright. Los cocientes anteriores verifican colores sólidos, no el resultado final del glass.
- Duda para una siguiente pasada: confirmar en dispositivos si la escala compacta general de escritorio (base de 13 px) sigue siendo cómoda a distancia habitual. Aumentarla globalmente sin ver los paneles podría causar cortes y alterar la densidad aprobada.
