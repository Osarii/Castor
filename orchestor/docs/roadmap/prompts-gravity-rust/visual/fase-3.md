My request for Codex: Sí: implementa la fase 3 del rediseño visual de la UI Universo de Weir: Mission Control pasa a Avanzado.

## My request for Codex

Sí: implementa y termina la fase 3. Contexto: la UI Universo de Weir está en `orchestor/desktop/ui/` (Svelte 5, Svelte Flow, shadcn-svelte, sin React). Funciona y pasa `bun test` 18/18 y `cargo test --workspace`, pero el usuario la vio y pidió un rediseño visual más llamativo, sin tarjetas rectangulares. Leé `desktop/ui/DESIGN.md`, `PRODUCT.md` y `informes/auditoria-ui.md`. Usá las skills Better UI e Impeccable. Reglas fijas: sin React; no toques `fiber/`, `server/` ni `src/`; la terminal sigue de solo lectura y se abre solo con clic; conservá accesibilidad (alternativa de lista, teclado, `prefers-reduced-motion` sin animaciones, claro/oscuro); sin CDN ni dependencias de red en ejecución; rendimiento (animación con CSS/transform o canvas ligero; entrada < 150 KB gzip sin chunks diferidos). Al terminar la fase: `bun test` y `bun run build` deben pasar, actualizá `DESIGN.md`, hacé UN commit local solo de tus archivos (rutas explícitas, nunca `git add -A`; nunca push, merge, rebase ni cambio de rama) y escribí `docs/roadmap/prompts-gravity-rust/informes/visual-faseN.md` (corto, español, solo lo que ejecutaste de verdad) terminando con `FASE N: TERMINADA` o `FASE N: INCOMPLETA`. Si el usuario no está, decidí vos solo, sin preguntar.

(Reemplazá N por 3 en los nombres de informe y en la línea final.)

### Alcance de la fase 3
- Renombrá Mission Control a «Avanzado» (o «Diagnóstico»), conservado COMPLETO (servicios, proyectos y misiones, evidencia, manifiesto, creación de misión), pero fuera de la navegación principal (entrada secundaria o panel). El Universo es la pantalla de inicio.
- En la tarjeta de la PC, si hay «Sin respuesta» ocultá la latencia (se veía «715 ms» o «0 ms» junto a «Sin respuesta»).
- Limpiá su aspecto para que coincida con el nuevo estilo (sin tocar su lógica); los tests de `control.test.js` deben seguir pasando.
