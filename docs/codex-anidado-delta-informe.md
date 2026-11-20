# Codex anidado y atribución por invocación

En macOS, Codex usa `danger-full-access` dentro de `ContenedorEstricto`: el perfil de `sandbox-exec` sigue limitando la escritura al worktree, `codex_home` y la caché autorizada. El perfil permite además escribir en `/dev/null`, `/dev/tty` y `/dev/fd/*`.

El proveedor registra una huella de los archivos modificados o sin seguimiento antes y después de cada implementador. La auditoría recibe solo las rutas cuyo contenido o estado cambió en esa invocación; ignora la lista `changed_files` declarada por el agente. Se añadieron pruebas para dos implementadores secuenciales, una reparación del mismo archivo y una escritura fuera de alcance.

Verificación: `cargo clippy --all-targets -- -D warnings` pasó en `fiber-rs` y `src-tauri`; `cargo test` pasó en `src-tauri`. En `fiber-rs`, 56 pruebas pasaron y 10 fallaron por restricciones de este entorno: `sandbox-exec` no puede aplicar perfiles, `getconf DARWIN_USER_CACHE_DIR` falla y una prueba no puede enlazar un puerto local. La prueba nueva tampoco pudo ejecutarse por el fallo de `getconf`.
