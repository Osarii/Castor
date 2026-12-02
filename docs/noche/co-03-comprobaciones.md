# Comprobaciones tras co-03 · 2026-12-01

Los dos fallos de `tests/mcp_stdio.rs` eran expectativas desactualizadas
respecto de las barreras de seguridad incorporadas en co-03:

- `tarea_recuperar_ultima` exige `confirmado: true` antes de acceder al
  almacén. El caso de solo lectura ahora proporciona esa confirmación para
  comprobar efectivamente la denegación de escritura. Se agregan casos por
  stdio con escritura habilitada que rechazan confirmación ausente, falsa
  o de tipo texto.
- La captura por URL está deshabilitada por falta de aislamiento de red por
  origen. La prueba anterior intentaba obtener un PNG mediante una función
  retirada. Ahora comprueba el rechazo de IPv4, localhost, IPv6 y URL externa,
  incluso con permiso de captura. Conserva la comprobación del permiso y
  agrega rechazo de ventanas ajenas, ausencia de imágenes y de carpeta de
  capturas, y coherencia del esquema publicado por `tools/list`.

No se modificó código de producción ni se relajaron permisos. La prueba ya
no depende de Chrome/Brave, no abre listeners ni deja hilos de servidor y
no omite comprobaciones por restricciones del entorno. Se actualizaron
las instrucciones MCP que todavía ofrecían URLs y recuperación sin confirmar.
El cambio no añade dependencias ni trabajo al arranque de la aplicación.

Verificación:

- `cargo test --offline --manifest-path prototipo/fiber-rs/Cargo.toml --test mcp_stdio`:
  2 correctas, ninguna omitida.
- En `prototipo/`, `bun test src`: 652 correctas, ninguna falla.
- `bun run check`: sin errores ni advertencias; límite de 950 líneas correcto.
- `bun run build`: correcto.
- `cargo test --offline --no-fail-fast --manifest-path prototipo/fiber-rs/Cargo.toml`:
  biblioteca con 411 correctas, 14 fallidas y 2 ignoradas preexistentes;
  las 72 pruebas de los otros binarios e integraciones pasan, incluidas las
  dos de MCP. Once fallos corresponden a Seatbelt: `sandbox-exec` devuelve
  código 71 con `sandbox_apply: Operation not permitted`. Los otros tres
  son API, puente UI de MCP y canario del proveedor, por listeners locales
  denegados. Se repitió API por separado y persiste `API_BIND_FAILED` al
  enlazar `127.0.0.1:0`. Coinciden con las restricciones ya documentadas en
  `co-02-comprobaciones.md`; no se modificaron esas pruebas.
- `git diff --check`: correcto.

Pendiente de verificación manual: captura real de la ventana de Quimera con
Accesibilidad y Grabación de pantalla autorizadas. No se invocan capturas de
la sesión del usuario desde las pruebas automáticas. No se verificaron Tauri,
Windows ni Android. No hay dudas de contrato pendientes: se conserva el
comportamiento de producción de co-03.
