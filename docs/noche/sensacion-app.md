# Sensación de app nativa y fondos por tema

## Cambios

- Las ventanas se abren con una entrada breve, se minimizan hacia su botón en la barra, se restauran desde él y se cierran con una salida corta. El contenido permanece montado durante la minimización. El movimiento se omite con la preferencia de movimiento reducido.
- El arrastre de ventanas actualiza una transformación durante el gesto y guarda la posición al soltar. A menos de 18 px de un borde, la ventana se ajusta a él. Se conserva el manejo por teclado y el límite del área de trabajo.
- El dock responde al puntero y a la presión. El menú de paneles y los cambios de vista tienen entradas breves. Las animaciones nuevas usan solo `transform` y `opacity` y no agregan bibliotecas ni bucles.
- Los cinco colores sólidos anteriores se migran a pares con un identificador estable. El tema elige automáticamente la versión clara u oscura; el selector muestra ambas a la vez. Se eliminan halos y textura cuando el fondo es sólido. El cristal de las ventanas deja ver mejor el fondo en ambos temas.
- Se integraron controles nativos al lenguaje visual: selectores, números, casillas, radios, rango, archivos, fieldset y barras de desplazamiento. Se conserva selección de texto en contenido editable y lectura; se evita el menú contextual del navegador sobre controles del escritorio.

## Decisiones y dudas

- El par «Noche» conserva `#211B1B` en oscuro y usa `#D8EFF5` en claro. El par «Granate» conserva `#8C0E03` en claro y usa un granate más oscuro en tema oscuro. Algunas versiones coinciden entre pares; se mantienen los cinco identificadores para migrar preferencias sin pérdida.
- El desenfoque estático del cristal sigue siendo el efecto más costoso. Se redujo de 12 a 10 px y no se anima. Queda pendiente comprobar su fluidez y contraste en los WebView reales de macOS, Windows y Android.

## Verificación

- `bun test src`: 293 pruebas aprobadas en la última corrida.
- `bun run check`: 0 errores y 0 advertencias en la última corrida. Ningún archivo supera 950 líneas.
- No se hizo una inspección visual interactiva ni se usó Playwright, por la restricción de la tarea.
