# Comprobaciones tras mp-a1

30 de noviembre de 2026. Árbol limpio al comenzar; se leyeron el plan de equipo y la arquitectura. Sin instalaciones, descargas, servicios reales ni operaciones Git de escritura.

## Listener de GitHub

`esperar` recibe el `TcpListener` por valor: al retornar por cancelación o plazo, Rust cierra su descriptor. La prueba original intenta inmediatamente volver a enlazar el mismo puerto, mientras otras pruebas del proceso crean terminales con `portable-pty`. Su implementación Unix usa `pre_exec`: entre el fork y el cierre de descriptores, el hijo conserva también el socket heredado, aunque el hilo de autenticación ya lo haya cerrado. Es una fuente de interferencia compatible con el fallo al reenlazar de la traza recibida; no implica que `esperar` conserve el listener.

La prueba se ejecuta ahora sola en un subproceso del mismo binario, siguiendo el patrón existente de pruebas de identidad de Claude. Conserva cancelación, plazo, reenlace inmediato, rechazo de peticiones inválidas, retorno válido y cierre final. No hay reintentos, esperas adicionales, pruebas omitidas ni cambios de autenticación en producción. El fallo de reenlace muestra ahora el error del sistema.

También se quitaron dos imports sin uso de `experiment_replay.rs`. `entorno_base_windows` se compila para Windows y para pruebas: sigue teniendo su prueba de no heredar secretos en macOS, sin código de producción sin uso en esa plataforma. No se cambiaron contratos, dependencias, registros ni configuración.

## Verificación y dudas

- `bun test src`: 607 correctas, 0 fallos.
- `bun run check`: 0 errores, 0 avisos; ningún archivo supera 950 líneas.
- `bun run build`: correcto.
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`: 102 correctas, 2 fallos. GitHub y transporte fallan al abrir su **primer** listener con `Operation not permitted`; el subproceso conserva y propaga ese fallo. Ya estaban documentados en la línea base.
- `cargo test --offline --manifest-path fiber-rs/Cargo.toml`: 301 correctas, los mismos 13 fallos de la línea base por listeners o `sandbox-exec` denegados, 2 ignoradas preexistentes. Pasan las pruebas de Cerebro, replay y entorno Windows. Los tres avisos de compilación del registro recibido ya no aparecen.
- Repetición aislada del flujo API conocido: falla otra vez con `API_BIND_FAILED: Operation not permitted`, antes de la misión.
- `cargo clippy --offline --all-targets` en ambos crates: sin errores; Fiber informa 4 avisos y Tauri 11, todos en código ajeno al cambio (condiciones anidables, referencias redundantes, complejidad de tipos, cantidad de argumentos y `map_err`). No se silencian ni se amplía esta corrección para reformatear esas áreas.
- `git diff --check`: correcto.

No se pudo reproducir el fallo original de reenlace: el sandbox actual impide llegar a ese punto incluso antes del cambio. Queda pendiente confirmar la hipótesis de interferencia y repetir la suite en una sesión que permita listeners y `sandbox-exec`, además de verificar Windows/Android. No se alteran las pruebas para convertir esas restricciones en éxitos. El cambio de proceso existe únicamente bajo `cfg(test)`; no se midió rendimiento en hardware.
