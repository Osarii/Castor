My request for Codex: Sí: implementa la fase 2 del rediseño visual de la UI Universo de Weir: cables de energía, estado visible, minimapa y panel de detalle.

## My request for Codex

Sí: implementa y termina la fase 2. Contexto: la UI Universo de Weir está en `orchestor/desktop/ui/` (Svelte 5, Svelte Flow, shadcn-svelte, sin React). Funciona y pasa `bun test` 18/18 y `cargo test --workspace`, pero el usuario la vio y pidió un rediseño visual más llamativo, sin tarjetas rectangulares. Leé `desktop/ui/DESIGN.md`, `PRODUCT.md` y `informes/auditoria-ui.md`. Usá las skills Better UI e Impeccable. Reglas fijas: sin React; no toques `fiber/`, `server/` ni `src/`; la terminal sigue de solo lectura y se abre solo con clic; conservá accesibilidad (alternativa de lista, teclado, `prefers-reduced-motion` sin animaciones, claro/oscuro); sin CDN ni dependencias de red en ejecución; rendimiento (animación con CSS/transform o canvas ligero; entrada < 150 KB gzip sin chunks diferidos). Al terminar la fase: `bun test` y `bun run build` deben pasar, actualizá `DESIGN.md`, hacé UN commit local solo de tus archivos (rutas explícitas, nunca `git add -A`; nunca push, merge, rebase ni cambio de rama) y escribí `docs/roadmap/prompts-gravity-rust/informes/visual-faseN.md` (corto, español, solo lo que ejecutaste de verdad) terminando con `FASE N: TERMINADA` o `FASE N: INCOMPLETA`. Si el usuario no está, decidí vos solo, sin preguntar.

(Reemplazá N por 2 en los nombres de informe y en la línea final.)

### Dirección de estilo (obligatoria, pedido del usuario)
El usuario quiere que Weir parezca **un producto que usarán millones de personas**: pulido, confiable y de calidad profesional; «nada exagerado pero tampoco nada sencillo». Referencias de nivel (no copiar): Linear, Arc, Raycast, Apple. Esto significa:
- **Sobrio con detalle:** paleta oscura profunda con UN color de acento y colores de estado contenidos; nada de neón chillón, arcoíris ni efectos gratuitos. Un solo lenguaje visual coherente en toda la app.
- **Opción elegida por el usuario: minimalista elegante (ver la maqueta B: fondo casi negro, órbitas finas, esferas con luz suave, panel de vidrio, chips mínimos).** **Profundidad sutil:** capas, luz suave, desenfoque ligero en paneles (con moderación), bordes finos de 1 px translúcidos, sombras difusas. Los orbes se ven como objetos con volumen y luz, no como dibujos planos ni como adornos.
- **Jerarquía clara:** un foco por pantalla; tipografía con escala consistente y buen espacio en blanco; texto siempre legible (contraste AA).
- **Movimiento con intención:** transiciones de 150 a 300 ms con curvas suaves, microinteracciones al pasar el cursor y seleccionar, animación ambiental muy lenta y discreta. Nada parpadea ni distrae.
- **Cuidado de producto:** estados vacíos, carga y error bien diseñados; iconografía consistente (Lucide); alineación y espaciado en rejilla de 4/8 px.
- Si algo suena a «demo llamativa», simplificalo; si suena a «formulario genérico», dale más cuidado.

### Alcance de la fase 2
- Conexiones como **líneas finas** (1 px, blanco al 16 %) con un punto o pulso pequeño y suave que viaja en el sentido del flujo; sin brillos intensos. Los pasos 1-2-3-4 se muestran como puntos escalonados sobre la línea; el número aparece al pasar el cursor o seleccionar.
- Estado legible sin leer: verificado = verde estable, en curso = pulso, reparando = ámbar, falló = rojo parpadeante lento, cancelado = apagado. La salud de Fiber, Castor y la PC se resume como un indicador en el sol o barra mínima; sin lista técnica en la pantalla principal.
- Detalle al hacer clic en un panel de vidrio (fondo translúcido, borde fino de 1 px, desenfoque leve) que desliza o flota; sin repetir la lista de agentes que ya está en el lienzo. Terminal al clic dentro del detalle.
- Minimapa que no se corte; controles de zoom ordenados.
- No toques Mission Control (fase 3).
