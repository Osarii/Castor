# Corrección de cierre de la UI visual

- Se versionaron las dependencias, configuración, componentes, adaptadores y scripts que necesita la UI. El diálogo de búsqueda se carga al abrirlo y el minimapa se monta solo al activarlo con su botón.
- Memoria RSS (`ps -axo rss,command` y `ps -axo pid,ppid,rss,comm`): antes, proceso principal 44.848 KB + WebContent 62.736 KB = 107.584 KB; después de reconstruir y reiniciar, 38.236 KB + 34.388 KB = 72.624 KB. Es una medición puntual en reposo.
- `bun test`: 20/20. `bun run build`: correcto. `cargo test --workspace`: 169/169. `cargo clippy --workspace --all-targets -- -D warnings`: correcto. `cargo fmt --check`: correcto.
- `cargo tauri build --bundles app`: correcto; Weir.app reconstruida y reiniciada con `pkill -f 'Weir.app/Contents/MacOS'` y `open -n target/release/bundle/macos/Weir.app`.
- No se pudo medir ni confirmar la respuesta de los controles en la ventana nativa: el servicio de automatización de la UI falló al iniciar en dos intentos (`Sky Computer Use service startup request failed`). La apertura del proceso sí quedó comprobada.
- El commit `1f6baaf` se extrajo en un worktree limpio: `bun install --frozen-lockfile` y `bun run build` terminaron correctamente.

CORRECCIÓN: INCOMPLETA
