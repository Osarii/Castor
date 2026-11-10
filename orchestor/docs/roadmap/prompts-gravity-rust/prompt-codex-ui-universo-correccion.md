My request for Codex: Sí: implementa las correcciones de la auditoría de la UI Universo de Weir: capturas reales, verificación visual, mediciones y commit local.

## My request for Codex

Sí: implementa y termina la tarea. Si el usuario no está, decidí vos solo, sin preguntar.

Contexto: la UI Universo en `orchestor/desktop/ui/` quedó con código, pruebas (bun 18/18, cargo 145/145 verificados por el auditor) y bundle (~71 KB gzip) correctos, pero sin capturas, sin verificación visual, sin medición de arranque/memoria y sin commit, porque el sandbox bloqueó Chrome y el índice de Git. Esta ejecución corre con acceso completo (`-s danger-full-access`).

Hacé, en orden:
1. `cd orchestor/desktop/ui`, `bun install`, `bun run build`, y levantá `bun run dev` (o preview) en 127.0.0.1. Corré `bun run test:ui` (Playwright) y arreglá lo que falle en la UI (no en `fiber/`, `server/`, `src/`).
2. Guardá capturas reales (PNG) en `orchestor/docs/roadmap/prompts-gravity-rust/informes/ui/`: universo, galaxia, sistema (sol+planetas+lunas), agente con terminal abierta, Mission Control, tema claro y oscuro, y el escenario de 200 proyectos. Revisalas mirándolas: corregí solapamientos, texto cortado, contraste y foco.
3. Medí con la app real (`cargo tauri build --bundles app`, abrir `target/release/bundle/macos/Weir.app`): memoria en reposo sumando proceso principal y WebKit (meta < ~80 MB), tiempo hasta primera pantalla útil (< 300 ms) y fluidez del universo con 200 proyectos. Anotá números reales en `informes/ui/medidas.json`.
4. Actualizá `informes/ui-universo.md` con lo hecho, sin afirmar nada que no ejecutaste, y terminá con `UI UNIVERSO: TERMINADA` o `UI UNIVERSO: INCOMPLETA`.
5. Commit local solo de tus archivos (rutas explícitas, nunca `git add -A`), en rama `claude/rust-weir-cccfcd`. Nunca push, merge, rebase ni cambio de rama.

Reglas: sin React, no tocar `fiber/`, `server/` ni `src/`, sin dependencias de red en ejecución, no lances agentes reales, la terminal sigue de solo lectura y se abre solo con clic.
