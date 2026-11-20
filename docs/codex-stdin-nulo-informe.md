# Stdin nulo en procesos aislados

Se configuró stdin cerrado para los dos lanzamientos de agentes en macOS. En Windows, ambas rutas de `ejecutar` y `ejecutar_cancelable` usan el mismo lanzador; sus variantes AppContainer y token restringido ahora reciben un handle heredable de `NUL` como stdin.

Se añadió una prueba macOS que invoca `/bin/cat` por ambas rutas del aislamiento mientras el proceso de prueba conserva abierto su stdin, con límite de tres segundos.

## Verificación

- `prototipo/fiber-rs`: `cargo clippy --all-targets -- -D warnings` pasó. `cargo test`: 54 pasaron y 6 fallaron por restricciones del entorno (`sandbox-exec: sandbox_apply: Operation not permitted`, enlace local denegado y error de `getconf`). La prueba nueva está entre las afectadas por `sandbox-exec`.
- `prototipo/src-tauri`: `cargo test` pasó (2 pruebas); `cargo clippy --all-targets -- -D warnings` pasó.

La ruta Windows no se ejecutó en este host macOS.
