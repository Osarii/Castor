# Codex con sandbox nativo en macOS

Codex vuelve a solicitar `--sandbox workspace-write` en todos los sistemas. En macOS, Fiber lo lanza directamente para permitir que Codex aplique su propio sandbox; conserva el grupo de procesos, stdin nulo, entorno limpio, cancelación, timeout y límite de salida del lanzador. Windows sigue usando AppContainer.

La caché Darwin sigue siendo necesaria para los perfiles de Claude y Antigravity. Codex ya no la solicita al construir su ejecución: su sandbox y `CODEX_HOME` gestionan ese acceso.

La prueba de flujo con agentes falsos ahora escribe `src/a.js` y `src/b.js` en el worktree Git temporal para comprobar el delta real de cada invocación.

Verificación en este entorno: `cargo clippy --all-targets -- -D warnings` pasó en ambos crates; `cargo test` pasó en `src-tauri`. La suite completa de `fiber-rs` no pasó porque este entorno impide `sandbox-exec` (`sandbox_apply: Operation not permitted`), `getconf DARWIN_USER_CACHE_DIR` (`Input/output error`) y el enlace de un puerto local (`Operation not permitted`). La prueba de flujo con agentes falsos sigue fallando al depender de la consulta de caché de Claude y Antigravity. Esos fallos requieren una ejecución fuera de estas restricciones para verificar la suite completa.
