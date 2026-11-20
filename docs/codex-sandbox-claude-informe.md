# Permiso temporal para Claude en Fiber

Claude, tanto supervisor como auditor, usa `construir_solicitud_claude`. En macOS la solicitud ahora permite escribir solo en `std::env::temp_dir()` canonicalizado. El perfil Seatbelt transforma esa ruta en una regla `file-write*`; no se concede escritura al home ni a `~/.claude`. En otros sistemas la solicitud conserva la lista vacía.

Codex ya dispone de escritura en el worktree y en su `CODEX_HOME` (incluido `auth.json` para la ACL de Windows). `agy` dispone de escritura en el worktree y usa token restringido en Windows. El código no demuestra que requieran el permiso temporal de Claude, por lo que no se ampliaron sus solicitudes.

Verificación: la prueba específica de la solicitud de Claude pasó; `cargo clippy --all-targets -- -D warnings` pasó en `fiber-rs` y `src-tauri`; `cargo test` pasó en `src-tauri`. En `fiber-rs`, `cargo test` tuvo 53 pruebas aprobadas y tres fallos por restricciones del entorno: un enlace local rechazado y dos ejecuciones de `sandbox-exec` con `Operation not permitted`. No se ejecutó una misión real.
