My request for Codex: Sí: implementa la fase 4 del rediseño visual de la UI Universo de Weir: cierre: capturas, e2e, medidas y commit.

## My request for Codex

Sí: implementa y termina la fase 4. Contexto: la UI Universo de Weir está en `orchestor/desktop/ui/` (Svelte 5, Svelte Flow, shadcn-svelte, sin React). Funciona y pasa `bun test` 18/18 y `cargo test --workspace`, pero el usuario la vio y pidió un rediseño visual más llamativo, sin tarjetas rectangulares. Leé `desktop/ui/DESIGN.md`, `PRODUCT.md` y `informes/auditoria-ui.md`. Usá las skills Better UI e Impeccable. Reglas fijas: sin React; no toques `fiber/`, `server/` ni `src/`; la terminal sigue de solo lectura y se abre solo con clic; conservá accesibilidad (alternativa de lista, teclado, `prefers-reduced-motion` sin animaciones, claro/oscuro); sin CDN ni dependencias de red en ejecución; rendimiento (animación con CSS/transform o canvas ligero; entrada < 150 KB gzip sin chunks diferidos). Al terminar la fase: `bun test` y `bun run build` deben pasar, actualizá `DESIGN.md`, hacé UN commit local solo de tus archivos (rutas explícitas, nunca `git add -A`; nunca push, merge, rebase ni cambio de rama) y escribí `docs/roadmap/prompts-gravity-rust/informes/visual-faseN.md` (corto, español, solo lo que ejecutaste de verdad) terminando con `FASE N: TERMINADA` o `FASE N: INCOMPLETA`. Si el usuario no está, decidí vos solo, sin preguntar.

(Reemplazá N por 4 en los nombres de informe y en la línea final.)

### Alcance de la fase 4
- Corré `bun run test:ui` (Playwright) con acceso completo a Chrome y arreglá lo que falle en la UI.
- Capturas PNG reales en `informes/ui/`: universo, galaxia, sistema, agente con terminal abierta, Avanzado, claro/oscuro, escenario de 200 proyectos. Mirálas y corregí solapamientos, texto cortado, contraste, foco.
- Medí con la app real (`cargo tauri build --bundles app`, abrí `target/release/bundle/macos/Weir.app`): memoria en reposo sumando proceso principal y WebKit (meta < ~80 MB), primera pantalla útil (< 300 ms) y fluidez con 200 proyectos. Números en `informes/ui/medidas.json`.
- Corré `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` y `cargo fmt --check`; reportá resultados reales.
