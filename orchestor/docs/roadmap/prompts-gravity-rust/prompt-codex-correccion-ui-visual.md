My request for Codex: Sí: implementa la corrección de cierre de la UI visual de Weir descrita abajo. Si el usuario no está, decidí vos la opción más simple y segura; no preguntes.

## My request for Codex

Sí: implementa estas correcciones en `orchestor/desktop/ui` y en el empaquetado (lee `informes/auditoria-ui-visual.md` primero, y `visual/estilo.md`):

1. **Commit completo:** versioná todo lo que la UI necesita y quedó sin commit (`package.json`, `bun.lock`, `vite.config.js`, `PRODUCT.md`, `components.json`, `jsconfig.json`, `playwright.config.js`, `scripts/`, `src/lib/components/**`, `src/lib/universo/**`, `src/lib/utils.js`, `e2e/` si existe). Rutas explícitas; no incluyas `.serena/`. Comprobá con un `git clone`/`git worktree` limpio del commit que `bun install` y `bun run build` funcionan.
2. **Memoria:** bajá la memoria en reposo de Weir.app (proceso principal + WebContent) por debajo de ~80 MB sin perder funciones: cargá diferido lo posible, evitá nodos/DOM innecesarios cuando el lienzo está en reposo, revisá fuentes y estilos duplicados. Medí antes y después con `ps -axo rss,command`.
3. **Reconstruí** el bundle (`cargo tauri build --bundles app`) con la UI final, reiniciá con `pkill -f "Weir.app/Contents/MacOS"` y `open -n target/release/bundle/macos/Weir.app`, y medí en la ventana nativa si el control visual funciona; si no, dejalo dicho.
4. Corré `bun test`, `bun run build`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`. No toques `fiber/`, `server/`, `src/`. Sin push ni merge.

Informe en `informes/ui-correccion.md`, terminado con `CORRECCIÓN: TERMINADA` o `INCOMPLETA`.
