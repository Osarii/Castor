# Informe: rutas de Git porcelain

`git_seguro_crudo` conserva stdout y comparte la sanitización de entorno con `git_seguro`, que mantiene su comportamiento de `trim`. `archivos_modificados` usa `status --porcelain -z -uall`, conserva las rutas completas y descarta la ruta origen de renombrados y copias. Las pruebas cubren un único archivo modificado en la primera línea, untracked, espacios y renombrado.

`git_worktrees.rs:120` solo comprueba si el estado está vacío; el `trim` no altera esa comprobación y no requiere cambio.

Verificación: `cargo test safe_git::tests` en `fiber-rs` pasó (3 pruebas); `cargo clippy --all-targets -- -D warnings` pasó en ambos crates; `cargo test` en `src-tauri` pasó (2 pruebas). `cargo test` completo en `fiber-rs` tuvo 55 pruebas aprobadas y 6 fallos ajenos al cambio: enlace de puerto local denegado, `sandbox-exec` denegado y caché de Claude inaccesible en este entorno.
