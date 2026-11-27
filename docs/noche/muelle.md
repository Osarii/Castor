# Movimiento del escritorio inspirado en Muelle

Se reimplementaron las curvas de Muelle (MIT) para las ventanas web de Quimera. La ventana viva se minimiza hacia su botón de la barra y se restaura recorriendo los mismos cuadros al revés. El gesto dura 420 ms: los lados siguen la curva cosenoidal, mientras el contenido desciende con la aceleración de Muelle. Se usan 17 cuadros precalculados de `clip-path` y `transform`; no hay capturas, franjas de DOM ni bucle por cuadro. Durante el vuelo se quitan el desenfoque de fondo y la sombra, que el recorte ocultaría.

Los paneles nuevos crecen desde su botón con un asentamiento corto. El cierre se desvanece en 140 ms. La barra amplía solo los iconos bajo un puntero fino mediante la caída polinómica de Muelle, con escala máxima 1,35 y alcance de 90 px. Al abrir desde la barra, el botón da un salto único; un punto indica cada panel abierto. El área real de los botones permanece fija para conservar los clics y el teclado. Con movimiento reducido, estas animaciones se omiten.

El contenido de los paneles sigue montado al minimizar. Un segundo gesto invierte el vuelo activo; el arrastre, el cierre y los clics pueden cancelarlo. No se modificó la entrada breve de vistas de `App.svelte`.

Verificación: `bun test src` y `bun run check` en `prototipo/`. Pendiente: comprobar la sensación y la carga de composición en WKWebView de macOS 14 con una ventana real. Se intentó inspeccionar la app abierta, pero el servicio de control de la computadora no inició; no se ejecutó Playwright.
