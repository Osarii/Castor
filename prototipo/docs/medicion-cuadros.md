# Medición de cuadros en Quimera

En una compilación de desarrollo, ejecuta `localStorage.setItem('quimera:medir-cuadros', '1')` en el inspector del WebView y recarga. Repite cada interacción por separado, con el mismo tamaño de ventana, los mismos datos y la misma configuración de movimiento. Para desactivar el medidor, elimina la clave y recarga.

La consola registra la duración observada en ms, la cantidad de cuadros, los percentiles p50 y p95 de los intervalos entre cuadros y cuántos superaron 20 ms. El último resultado se puede leer con `window.__quimeraCuadros` desde el puente de UI. El desplazamiento y el arrastre se agrupan hasta 120 ms después del último evento. La duración incluye esa espera y se redondea al cuadro siguiente. La medición usa el reloj de `requestAnimationFrame` del hilo principal. A 60 Hz, un intervalo normal ronda 16,7 ms. La pista de cuadros de WebKit permite corroborar el resultado en el compositor.

En 01c, `window.__quimeraCambioVista` guarda la última navegación completada del armazón, las pestañas internas, Ajustes, Conversar o el inspector. La consola emite `[Quimera · cambio de vista]` con la duración real desde antes de actualizar el DOM hasta el fin del movimiento, sin una espera fija añadida. El puente puede leer la etiqueta `#medidor-cambio-vista`. Las navegaciones canceladas se descartan. El registro mide el cambio de superficie. Las importaciones frías y las lecturas de datos tienen su propia espera localizada.

El medidor marca **Abrir proyecto** y observa los cambios de sección y pestaña durante al menos 500 ms. Incluye el tiempo entre la entrada y el primer cuadro para detectar bloqueos durante el montaje. Para repetir la comparación, registra al menos diez interacciones por fila y conserva la distinción entre la primera apertura y las reaperturas.

La columna «Antes» recoge la sesión en debug del 6 de diciembre de 2026 en una MacBook Pro 2019, con mediana de 16–17 ms. El entorno de trabajo devolvió `EPERM` al abrir el puerto local de Vite y al enlazar el puente de UI. La medición «Después» queda pendiente en el WebView de Quimera.

| Interacción | Antes | Después |
| --- | --- | --- |
| Abrir acordeón lateral con el puntero | Sin medición | Pendiente |
| Cerrar acordeón lateral con el puntero | Sin medición | Pendiente |
| Plegar barra con ⌘⇧S | Sin medición | Pendiente |
| Cambiar de sección desde la barra lateral | p95 de 60 ms al abrir Skills y plugins | Pendiente · meta p95 ≤ 20 ms |
| Abrir un proyecto | Cuadro de 153 ms en «Transición de interfaz» | Pendiente · meta p95 ≤ 20 ms |
| Cambiar de pestaña dentro de una tarea | Cuadros de 75 a 94 ms | Pendiente · meta p95 ≤ 20 ms |
| Cambiar de pestaña en Proyectos | Sin medición | Pendiente |
| Desplazar Hoy | Sin medición | Pendiente |
| Mover el Lienzo | Sin medición | Pendiente |
| Movimiento del motor | Un cuadro de 175 ms | Pendiente de identificar la interacción |

La cabecera y la selección responden antes del montaje diferido. Skills pospone los resúmenes hasta que se visita Catálogo, Rankings o Por empresa. El tablero de proyecto monta hasta 40 filas por página y la vista de tarea difiere el montaje de su panel. Estos cambios conservan los fundidos del motor de movimiento.
