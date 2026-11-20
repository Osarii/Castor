# Caché Darwin para Codex aislado

Se extrajo la resolución canonicalizada de `DARWIN_USER_CACHE_DIR` a `cache_darwin_rw`. Claude conserva los errores `CLAUDE_CACHE_UNAVAILABLE`; Codex devuelve `CODEX_CACHE_UNAVAILABLE` si no puede resolverla. En macOS, Codex añade esa ruta a `escritura_rw` junto al worktree, `codex_home` y `auth.json`. En otros sistemas la función devuelve una lista vacía.

`construir_solicitud_codex` devuelve `Result` y el proveedor propaga el error. Se actualizaron las pruebas de la solicitud y se añadió la comprobación macOS de rutas autorizadas.

Verificación en este entorno:

- `fiber-rs`: `cargo clippy --all-targets -- -D warnings` pasó. `cargo test` tuvo 53 pruebas correctas y 5 fallidas por restricciones del entorno: `getconf DARWIN_USER_CACHE_DIR` devuelve error de E/S, `sandbox-exec` no puede aplicar el perfil y el enlace a `127.0.0.1:0` está denegado. Las pruebas directas de construcción de solicitudes pasaron, incluido el caso de fallo cerrado de Codex.
- `src-tauri`: `cargo test` pasó (2 pruebas); `cargo clippy --all-targets -- -D warnings` pasó.

No se hizo commit ni push.
