# Candidato aislado para pruebas

`correr_pruebas` crea un worktree temporal desde el commit base, copia los archivos declarados (incluidos borrados), ejecuta las pruebas sin red en ese candidato y lo retira al salir, incluso ante error o cancelación. Rechaza rutas que escapen del árbol o crucen enlaces simbólicos.

La huella compara rutas y contenidos de los archivos rastreados por la base y los copiados. `target/` y un `Cargo.lock` nuevo generado por Cargo son artefactos y no cuentan; si `Cargo.lock` ya estaba rastreado o se copió, sí cuenta. Un cambio durante las pruebas devuelve `CANDIDATE_CHANGED_DURING_TESTS`.

Sin `base_commit`, la misión conserva el fallo cerrado de auditoría (`BLOCKED`, `AUDITOR_DIFF_UNAVAILABLE`) antes de crear el candidato aislado.

Verificación: la prueba dirigida con un crate Rust real pasó (éxito, fallo y cancelación; implementador sin `target/` ni `Cargo.lock`; lista de worktrees intacta). `cargo clippy --all-targets -- -D warnings` pasó en `fiber-rs` y `src-tauri`. `cargo test` pasó en `src-tauri`. La suite completa de `fiber-rs` tuvo 55 pruebas correctas y 9 fallidas por restricciones del entorno: `sandbox-exec` (Operation not permitted), enlace a 127.0.0.1 y `getconf DARWIN_USER_CACHE_DIR`.
