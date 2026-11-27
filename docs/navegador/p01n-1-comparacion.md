# P01N-1 — Comparación de hosts nativos

Fecha: 20-11-2026. Rama local `navegador/fase-1`, base `d22897f`. Los dos
ejecutables son **prototipos descartables**, sin red, Fiber, perfil ni motor de
páginas. No sustituyen todavía Quimera.

## Implementaciones comparadas

| Opción | Versiones fijadas | Composición | Licencia y compatibilidad |
| --- | --- | --- | --- |
| Slint | 1.16.1 | Backend winit, renderer software, feature de accesibilidad; widgets `Button` y `LineEdit`, 100 rectángulos. | Crate `GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0`, MSRV 1.88. La opción royalty-free exige revisar atribución antes de distribuir. La versión 1.16.1 respeta el MSRV 1.90 de Quimera. |
| winit + AccessKit | winit 0.30.13, accesskit_winit 0.34.2, AccessKit 0.25.2, Softbuffer 0.4.8, font8x8 0.3.1 | Ventana/eventos, buffer CPU, dibujo manual y árbol de 4 nodos accesibles. | Apache-2.0/MIT en estas piezas; AccessKit winit requiere Rust 1.87. El bitmap `font8x8` es solo material de prototipo. |

Los dos presentan una ventana inicial 1440×900 con mínimo 1100×700, barra,
campo editable, menú de prueba y lienzo de 100 bloques. No pintan contenido
remoto. El menú de Slint se abre con botón; el de winit también con clic derecho
en el lienzo. Las diferencias de controles y tipografía impiden interpretar
las medidas como benchmark de UI idéntica al píxel.

## Comprobación de interacción en Windows

- Slint: ventana visible y 100 bloques. Windows UI Automation expuso `Button`
  y `LineEdit`; el botón mostró la opción de menú y la entrada aceptó
  ` ñ prueba`, visible en el valor accesible. Se corrigió el contraste forzando
  paleta clara tras una captura inicial ilegible.
- winit: ventana visible y 100 bloques. AccessKit expuso botón, campo y lienzo;
  el botón respondió por UI Automation y actualizó su nombre accesible. El
  intento de insertar ` ñ prueba` por el mecanismo de pegado de la herramienta
  añadió solo `v`: el prototipo no implementa portapapeles, selección ni
  composición/visualización Unicode completa. El renderer `font8x8` tampoco
  cubre texto internacional. No sirve aún como host accesible completo.
- El árbol de ambos prototipos agrupa los 100 bloques como un lienzo, sin
  semántica por nodo. P01N-4 tendrá que definir el modelo accesible de proyectos,
  aristas y acciones.
- Se inspeccionó UI Automation, **no** se ejecutó NVDA. IME con un método de
  entrada real y escalas 125/200 % quedan sin verificar. macOS/VoiceOver no
  medidos en esta PC.

## Método y resultados de rendimiento

Se usa `medir-prototipo-windows.ps1`: cinco procesos release frescos por
opción, ventana inicial sin interacción, muestra de memoria/hilos a los 60 s y
CPU durante los 10 s siguientes; mediana y rango. El script enumera descendientes
por PID, guarda SHA-256 y rechaza cualquier WebView2 hijo. Otra instalación de
Quimera siguió abierta; su carga de sistema puede añadir ruido, pero no entra
en las sumas. El primer HWND no equivale a UI lista.

| Métrica | Slint | winit + AccessKit |
| --- | --- | --- |
| Private Bytes a 60 s, mediana (MiB) | 8,277 (8,160–8,324) | 7,832 (7,820–8,004) |
| Working Set sumado a 60 s, mediana (MiB) | 25,473 (24,875–25,500) | 23,453 (23,426–24,078) |
| CPU reposo, mediana (% total) | 0,013 (0–0,026) | 0 (0–0) |
| Primera ventana, mediana (ms) | 111 (110–176) | 118 (111–145) |
| Tamaño exe release (MiB) | 7,401 | 0,773 |
| Procesos WebView2 en árbol | 0 | 0 |

No se extrapola a Quimera con Fiber, Supabase, lienzo real ni navegador. Tampoco
se mide aquí el costo de imágenes, texto internacional, DPI o decenas de
pestañas. Las versiones fijadas y la comparación de licencias deberán revisarse
antes de cualquier distribución.

## Decisión de P01N-1

Seleccionar **Slint 1.16.1 para el host experimental P01N-2** en Windows. En
estas ventanas de prueba añade 0,445 MiB privados y 2,020 MiB residentes a
winit, pero ofrece controles de texto editables y accesibles sin escribir un
editor, portapapeles, composición y árbol de accesibilidad desde cero. La
diferencia de CPU es inferior a la resolución práctica de una muestra tan
pequeña. El arranque es comparable. El prototipo winit queda como reserva para
el lienzo y para evaluar renderer propio, no como shell de producto.

La selección es **provisional para desarrollo**. Antes de distribuir hay que
verificar condiciones de licencia aplicables, lector NVDA, IME real, DPI, el
costo con lienzo real e imágenes, y macOS/VoiceOver. Estas pruebas no prueban
paridad funcional ni seguridad del navegador. Los JSON registran las cinco
corridas y SHA-256 de cada exe.
