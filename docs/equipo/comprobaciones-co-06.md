# Comprobaciones tras co-06

Fecha: 1 de diciembre de 2026.

## Causa y corrección

La guardia de `BloqueoArchivo::adquirir` se soltaba únicamente al cerrar su
`File`. En Unix, un lanzamiento paralelo puede heredar el descriptor entre
`fork` y `exec`: cerrar el descriptor del padre deja el bloqueo retenido hasta
que el hijo cierre el suyo. La siguiente adquisición puede devolver
`STORE_LOCKED` aunque el comando anterior ya haya terminado.

Cambio compartido mínimo en `objetivos_store.rs`: una guardia RAII llama a
`File::unlock` al terminar la adquisición, incluidas sus salidas anticipadas.
Se conserva el archivo estable `.guard`, la recuperación serializada de PID
muertos y el rechazo de candados activos. No se agregan esperas, reintentos,
dependencias ni recorridos al arrancar.

La regresión Unix duplica el descriptor para reproducir la misma retención sin
depender del tiempo de un lanzamiento. Falló con el mismo `STORE_LOCKED` antes
de incorporar `unlock`; con la corrección pasa. Comprueba también que la guardia
ocupada y el candado de PID activo siguen impidiendo otra adquisición.
Las pruebas existentes no se modificaron ni se desactivaron.

## Verificación local

- `bun test src`: 652 correctas, cero fallos.
- `bun run check`: cero errores y avisos; ningún archivo supera 950 líneas.
- `bun run build`: correcto.
- `cargo test --offline --manifest-path fiber-rs/Cargo.toml`: 413 correctas,
  14 fallos, 2 ignoradas existentes. Pasan la regresión y
  `permisos::tests::comando_crea_previsualiza_y_reanuda_todos_los_modos`.
  Los fallos son API/MCP/listeners locales y aislamiento macOS: el anfitrión
  rechaza listeners con `Operation not permitted` y `sandbox-exec` con
  `sandbox_apply: Operation not permitted`. La API repetida sola vuelve a fallar
  al abrir `127.0.0.1:0`.
- Pruebas específicas de bloqueo: 3 correctas, incluida la exclusión entre
  procesos reales y la nueva regresión del descriptor duplicado.
- Integraciones de Fiber (`cargo test --offline --manifest-path
  fiber-rs/Cargo.toml --test '*'`): 76 correctas en nueve suites, ejecutadas
  aparte porque los fallos de biblioteca detienen el comando general.
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`: 116 correctas,
  7 fallos de listeners locales denegados (Biblioteca, transporte y autenticación).
- `git diff --check`: correcto.

## Límites

Pendiente verificar en un anfitrión que permita listeners y `sandbox-exec`.
No se ejecutaron agentes ni servicios reales, ni hardware Windows/Android.
No se midieron arranque, memoria ni tamaño nativo: el cambio solo añade la
liberación explícita por adquisición, sin trabajo nuevo en segundo plano.
