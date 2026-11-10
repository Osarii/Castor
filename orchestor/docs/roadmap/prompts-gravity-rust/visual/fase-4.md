My request for Codex: Sí: implementa la fase 4 del rediseño visual de la UI Universo de Weir: cierre: capturas, e2e, medidas y commit.

## My request for Codex

Sí: implementa y termina la fase 4. Contexto: la UI Universo de Weir está en `orchestor/desktop/ui/` (Svelte 5, Svelte Flow, shadcn-svelte, sin React). Funciona y pasa `bun test` 18/18 y `cargo test --workspace`, pero el usuario la vio y pidió un rediseño visual más llamativo, sin tarjetas rectangulares. Leé `desktop/ui/DESIGN.md`, `PRODUCT.md` y `informes/auditoria-ui.md`. Usá las skills Better UI e Impeccable. Reglas fijas: sin React; no toques `fiber/`, `server/` ni `src/`; la terminal sigue de solo lectura y se abre solo con clic; conservá accesibilidad (alternativa de lista, teclado, `prefers-reduced-motion` sin animaciones, claro/oscuro); sin CDN ni dependencias de red en ejecución; rendimiento (animación con CSS/transform o canvas ligero; entrada < 150 KB gzip sin chunks diferidos). Al terminar la fase: `bun test` y `bun run build` deben pasar, actualizá `DESIGN.md`, hacé UN commit local solo de tus archivos (rutas explícitas, nunca `git add -A`; nunca push, merge, rebase ni cambio de rama) y escribí `docs/roadmap/prompts-gravity-rust/informes/visual-faseN.md` (corto, español, solo lo que ejecutaste de verdad) terminando con `FASE N: TERMINADA` o `FASE N: INCOMPLETA`. Si el usuario no está, decidí vos solo, sin preguntar.

(Reemplazá N por 4 en los nombres de informe y en la línea final.)

### Dirección de estilo (obligatoria, pedido del usuario)
El usuario quiere que Weir parezca **un producto que usarán millones de personas**: pulido, confiable y de calidad profesional; «nada exagerado pero tampoco nada sencillo». Referencias de nivel (no copiar): Linear, Arc, Raycast, Apple. Esto significa:
- **Sobrio con detalle:** paleta oscura profunda con UN color de acento y colores de estado contenidos; nada de neón chillón, arcoíris ni efectos gratuitos. Un solo lenguaje visual coherente en toda la app.
- **Opción elegida por el usuario: minimalista elegante (ver la maqueta B: fondo casi negro, órbitas finas, esferas con luz suave, panel de vidrio, chips mínimos).** **Profundidad sutil:** capas, luz suave, desenfoque ligero en paneles (con moderación), bordes finos de 1 px translúcidos, sombras difusas. Los orbes se ven como objetos con volumen y luz, no como dibujos planos ni como adornos.
- **Jerarquía clara:** un foco por pantalla; tipografía con escala consistente y buen espacio en blanco; texto siempre legible (contraste AA).
- **Movimiento con intención:** transiciones de 150 a 300 ms con curvas suaves, microinteracciones al pasar el cursor y seleccionar, animación ambiental muy lenta y discreta. Nada parpadea ni distrae.
- **Cuidado de producto:** estados vacíos, carga y error bien diseñados; iconografía consistente (Lucide); alineación y espaciado en rejilla de 4/8 px.
- Si algo suena a «demo llamativa», simplificalo; si suena a «formulario genérico», dale más cuidado.

### Alcance de la fase 4
- Corré `bun run test:ui` (Playwright) con acceso completo a Chrome y arreglá lo que falle en la UI.
- Capturas PNG reales en `informes/ui/`: universo, galaxia, sistema, agente con terminal abierta, Avanzado, claro/oscuro, escenario de 200 proyectos. Mirálas y corregí solapamientos, texto cortado, contraste, foco.
- Medí con la app real (`cargo tauri build --bundles app`, abrí `target/release/bundle/macos/Weir.app`): memoria en reposo sumando proceso principal y WebKit (meta < ~80 MB), primera pantalla útil (< 300 ms) y fluidez con 200 proyectos. Números en `informes/ui/medidas.json`.
- Corré `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` y `cargo fmt --check`; reportá resultados reales.
