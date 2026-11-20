# Agy en sandbox de macOS

`construir_solicitud_agy` ahora devuelve `Result` y, en macOS, autoriza escritura solo en el worktree, `$HOME/.gemini` y la caché Darwin canonicalizada. Si no puede resolver la caché, devuelve `AGY_CACHE_UNAVAILABLE` antes de ejecutar el agente. En otros sistemas conserva solo el worktree. El acceso al llavero sigue siendo opt-in mediante `ORCHESTOR_AGY_KEYCHAIN_CLI=1`.

## Verificación

- `prototipo/fiber-rs`: `cargo test agy_` — 3 pruebas pasaron; `cargo clippy --all-targets -- -D warnings` — pasó.
- `prototipo/fiber-rs`: `cargo test` — 54 pasaron, 5 fallaron por restricciones de este sandbox: `getconf DARWIN_USER_CACHE_DIR` devuelve error de E/S, `sandbox-exec` devuelve `sandbox_apply: Operation not permitted` y el enlace a `127.0.0.1:0` devuelve `Operation not permitted`. No se alteraron esas pruebas.
- `prototipo/src-tauri`: `cargo test` — 2 pruebas pasaron; `cargo clippy --all-targets -- -D warnings` — pasó.
