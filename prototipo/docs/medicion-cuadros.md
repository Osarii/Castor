# Medición de cuadros en Quimera

En una compilación de desarrollo, ejecuta `localStorage.setItem('quimera:medir-cuadros', '1')` en el inspector del WebView y recarga. Repite cada interacción por separado, con el mismo tamaño de ventana, los mismos datos y la misma configuración de movimiento. Para desactivar el medidor, elimina la clave y recarga.

La consola registra la duración observada en ms, la cantidad de cuadros, los percentiles p50 y p95 de los intervalos entre cuadros y cuántos superaron 20 ms. El último resultado se puede leer con `window.__quimeraCuadros` desde el puente de UI. El desplazamiento y el arrastre se agrupan hasta 120 ms después del último evento. La duración incluye esa espera y se redondea al cuadro siguiente. La medición usa el reloj de `requestAnimationFrame` del hilo principal. A 60 Hz, un intervalo normal ronda 16,7 ms. La pista de cuadros de WebKit permite corroborar el resultado en el compositor.

| Interacción | Antes | Después |
| --- | --- | --- |
| Abrir acordeón lateral con el puntero | | |
| Cerrar acordeón lateral con el puntero | | |
| Plegar barra con ⌘⇧S | | |
| Cambiar de sección desde la barra lateral | | |
| Cambiar de pestaña en Proyectos o en una tarea | | |
| Desplazar Hoy | | |
| Mover el Lienzo | | |
