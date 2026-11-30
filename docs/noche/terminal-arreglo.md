# Arreglo de terminales integradas

30 de noviembre de 2026. Cambios en `termfix`, sin operaciones Git de escritura,
dependencias nuevas, descargas ni acceso a cuentas o servicios reales.

## Causa comprobada y alcance de la reproducción

Había una carrera en la autorización de entrada de `terminal/sesion.ts`:
el listener de captura marcaba el evento humano y una `queueMicrotask` borraba
esa autorización. Un despacho nativo puede ejecutar microtareas entre listeners;
cuando xterm entrega `onData` en el destino, la autorización ya puede ser falsa.
La tecla se descarta antes de invocar `terminal_escribir`.

La regresión ejecuta el controlador real con xterm sustituido por un adaptador
de prueba: captura un evento confiable, deja pasar una microtarea y entrega la
tecla a `onData`. Al restaurar temporalmente el borrado en microtarea, falla
con entrada recibida `[]` en vez de `['a']`; con el arreglo pasa. Ahora se
comprueban `isTrusted` y `eventPhase`: el permiso dura el despacho, sin autorizar
salida automática posterior ni eventos sintéticos. Se conserva la comprobación
del texto exacto de IME.

También se comprobó una falta de recuperación: la importación del panel no
tenía plazo ni botón para reintentar, y los errores de montaje quedaban fuera
del manejo de la promesa. La apertura nativa tampoco tenía plazo. Esto permitía
esperas indefinidas y errores sin una acción de recuperación.

No se reprodujo visualmente el síntoma completo en Tauri/WebKit del equipo de
la persona. La prueba de despacho anterior reproduce la carrera de entrada,
no demuestra por sí sola la causa de cada pantalla que quede cargando.

## Recorrido revisado

| Tramo / sospecha | Evidencia y decisión |
| --- | --- |
| Panel → registro → carga diferida | `terminal` sigue registrado y diferido. `PanelDiferido.svelte` conserva una promesa por instancia, limita la carga a 15 s, muestra el detalle del error y permite Reintentar. La frontera Svelte captura también errores al mostrar el componente. Se reutiliza para los paneles del registro. |
| Sesión → comandos Tauri | Los cinco comandos `terminal_abrir/leer/escribir/redimensionar/cerrar` están registrados en `lib.rs`, con estado `Terminales` y restricción a la webview `main`. La capability existente corresponde a `main`; no se ampliaron permisos. No se probó IPC dentro de una ventana real. |
| Eventos y canales | Esta terminal usa `invoke` y lecturas periódicas del búfer nativo; no usa eventos ni canales. El lector guarda el prompt incluso antes de la primera lectura. No hay suscripción tardía que pierda esa salida. |
| portable-pty → shell → lector | Pasa la prueba real nueva con `/bin/sh -i` y el mismo entorno permitido de producción: espera el prompt, escribe un `printf`, recibe `RESPUESTA:42`, comprueba EOF y salida correcta, y libera la sesión. La respuesta esperada no aparece completa en el comando que el PTY puede devolver como eco. |
| Bloqueo del lector | La lectura bloqueante corre en un hilo dedicado y fuera del mutex del búfer. Las pruebas reales de contrapresión y cierre pasan. No se cambió ese mecanismo. |
| Entorno limpiado | Se conserva la lista positiva y el aislamiento de cuentas. La prueba interactiva usa `entorno::preparar`; no necesitó heredar secretos ni variables de inicialización del shell. Pasa también la prueba de exclusión de claves y cuentas. |
| Salida → xterm | La prueba web comprueba los bytes entregados a `write`, espera su callback y mantiene lecturas sin solapar; ocultar/minimizar pausa consultas y restaurar las reanuda. |
| CSS y tamaño | El CSS de xterm ya se importaba en `TerminalSesion.svelte`. La regresión comprueba que no se mide oculto ni con ancho cero, y que al ser visible se envían las dimensiones a Tauri. No se sustituyeron estilos ni tokens. |
| optimizeDeps | Los paquetes instalados de xterm y fit tienen entrada ESM `.mjs`; el build resuelve ambos. No hay evidencia para añadir configuración de preoptimización. El servidor dev no pudo iniciarse porque el puerto 5199 estaba ocupado; el sandbox también rechazó las consultas HTTP locales. No se detuvo el servidor ajeno. |
| Modularización | Se mantienen interfaz Svelte, controlador y servicio de terminal separados. El plazo está en un pequeño helper puro compartido. Rust solo incorpora la prueba interactiva; no se duplicó el backend. |

## Recuperación y recursos

- La sesión muestra «Abriendo terminal…» mientras espera. Apertura, lectura,
  escritura y cambio de tamaño tienen un plazo de 15 s y errores en español.
- Un error terminal detiene las lecturas, cierra el PTY y ofrece Reintentar.
  El reintento libera el emulador y crea otra sesión. Un pegado demasiado
  grande solo informa el límite, sin ofrecer reiniciar un shell activo.
- Si la apertura responde después del plazo o del desmontaje, su PTY se cierra
  sin publicar la sesión. Las pruebas cubren ambos casos y el reintento tras
  un rechazo de apertura; un error de lectura también libera la sesión.
- El primer redimensionamiento ya no retrasa la primera lectura del prompt.
  Se conservan los límites del búfer, scrollback, número de sesiones y sondeo.

## Verificación

Desde `prototipo/`:

- `bun test src`: **522 pasan, 0 fallan**, 100 archivos.
- `bun run check`: **0 errores, 0 avisos**; máximo existente 941 líneas.
- `bun run build`: **correcto**. xterm permanece en el bloque diferido de terminal.
- `git diff --check`: correcto.

Desde `prototipo/src-tauri/`, con `CARGO_TARGET_DIR` intacto:

Entorno comprobado con `uname` y `sw_vers`: **macOS 14.3.1, x86_64 (Intel)**.

- `cargo test --offline terminal:: -- --nocapture`: **7 pasan**, incluida la
  prueba interactiva real; 84 filtradas por ese selector.
- `cargo test --offline`: **89 pasan y 2 fallan**. La suite completa no está
  verde: `auth_github::tests::cancelacion_y_plazo_liberan_listener` y
  `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla` reciben
  `PermissionDenied / Operation not permitted` al abrir listeners locales.
  No se alteraron ni se marcaron ignoradas esas pruebas ajenas a terminal.
- El primer intento de Cargo falló al crear un temporal hermano del directorio
  de destino inexistente. Se creó exactamente el directorio ya configurado y
  se repitió; no se cambió la variable ni se descargó nada.

## Rendimiento, dudas y pendientes

Sin nuevas dependencias, cargas anticipadas de xterm, hilos o sondeos de fondo.
Los plazos solo existen mientras hay operaciones pendientes. La recuperación
añade código pequeño: en el build medido, el bloque de terminal pasa de
339,34 a 340,08 kB (gzip 86,47 a 86,75 kB), y el principal de 106,55 a
107,35 kB (gzip 33,99 a 34,28 kB). No se afirma una reducción de tamaño ni
ausencia de coste: es el coste observado del manejo de errores solicitado.
No se midieron memoria, arranque ni fluidez en hardware.

Pendiente: validación visual y teclado real en macOS 14 Intel con `tauri dev`,
IME, pegado, cambio de pestaña, minimización y CLIs interactivos reales.
También queda repetir la suite Rust completa donde se permita loopback.
No se ejecutaron Node, Playwright, Chromium ni Electron, ni se accedió al
llavero, proveedores, Supabase o GitHub. Android conserva su aplicación
separada, sin terminal local.
