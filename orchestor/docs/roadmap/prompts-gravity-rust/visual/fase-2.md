My request for Codex: Sí: implementa la fase 2 del rediseño visual de la UI de Weir (lienzo infinito) de Weir: conexiones, estado visible, minimapa y panel de detalle.

## My request for Codex

Sí: implementa y termina la fase 2. Contexto: la UI Universo de Weir está en `orchestor/desktop/ui/` (Svelte 5, Svelte Flow, shadcn-svelte, sin React). Funciona y pasa `bun test` 18/18 y `cargo test --workspace`, pero el usuario la vio y pidió un rediseño visual pulido, sin temática y sin cards genéricas. Leé `desktop/ui/DESIGN.md`, `PRODUCT.md` y `informes/auditoria-ui.md`. Usá las skills Better UI e Impeccable. Reglas fijas: sin React; no toques `fiber/`, `server/` ni `src/`; la terminal sigue de solo lectura y se abre solo con clic; conservá accesibilidad (alternativa de lista, teclado, `prefers-reduced-motion` sin animaciones, claro/oscuro); sin CDN ni dependencias de red en ejecución; rendimiento (animación con CSS/transform o canvas ligero; entrada < 150 KB gzip sin chunks diferidos). Al terminar la fase: `bun test` y `bun run build` deben pasar, actualizá `DESIGN.md`, hacé UN commit local solo de tus archivos (rutas explícitas, nunca `git add -A`; nunca push, merge, rebase ni cambio de rama) y escribí `docs/roadmap/prompts-gravity-rust/informes/visual-faseN.md` (corto, español, solo lo que ejecutaste de verdad) terminando con `FASE N: TERMINADA` o `FASE N: INCOMPLETA`. Si el usuario no está, decidí vos solo, sin preguntar.

(Reemplazá N por 2 en los nombres de informe y en la línea final.)

### Dirección de estilo (obligatoria, decidida por el usuario)
**Lienzo infinito sin temática.** NO hay metáfora de espacio, planetas, galaxias, órbitas, agua ni cauces: en la interfaz solo se dice Lienzo, Proyecto, Orquestador, Auditor, Agente, Subagente, Skill/Plugin/Script/Mod. (Los nombres internos del código pueden quedar; el texto visible no.) Descartadas por el usuario: esferas de colores («parece para niños»), cards genéricas rectangulares sin carácter, brillos, coronas, neón.
El usuario quiere que Weir parezca **un producto que usarán millones de personas**: «nada exagerado pero tampoco sencillo». Nivel de referencia (no copiar): Figma, tldraw, Linear, Arc. Esto significa:
- **Lienzo tipo Figma:** pan y zoom infinitos y fluidos, fondo casi negro (#0a0a0e) con rejilla de puntos muy tenue, todos los proyectos visibles a la vez; al acercar el zoom un proyecto revela más detalle (zoom semántico), al alejarlo se simplifica a su nombre y estado.
- **Proyectos como marcos (frames):** un contenedor con borde fino de 1 px translúcido, esquinas suaves, nombre corto arriba a la izquierda y un resumen de estado; dentro, sus agentes como nodos refinados. Los nodos NO son tarjetas planas iguales: tienen jerarquía (el Orquestador es mayor y lleva marca de rol; el Auditor otra), icono por IA, indicador de estado con punto de color, y las skills/plugins como chips pequeños en el nodo.
- **Conexiones:** líneas curvas finas (1 px, blanco al 16 %) con un punto pequeño que avanza suavemente en el sentido del flujo; pasos numerados solo al seleccionar.
- **Un acento:** un solo color de acento (violeta/azul suave) para selección y estado en curso; estados con tonos apagados: verificado verde, reparando ámbar, falló rojo, cancelado gris.
- **Paneles de vidrio** (fondo translúcido, borde fino, desenfoque leve) para detalle y menús; tipografía con escala consistente (Inter), texto de 12-14 px, contraste AA; espaciado en rejilla de 4/8 px; iconos Lucide.
- **Movimiento con intención:** 150-300 ms, curvas suaves, microinteracciones al pasar el cursor; nada parpadea.
- Estados vacío, carga y error bien diseñados. Si suena a «demo llamativa», simplificalo; si suena a «genérico», dale más cuidado.

### Alcance de la fase 2
- Conexiones: líneas curvas finas con punto que avanza; pasos numerados solo al seleccionar o pasar el cursor.
- Estado legible sin leer (punto de color, tono del borde, animación sutil). La salud de Fiber, Castor y la PC se resume en un indicador pequeño y discreto en la barra, sin lista técnica en la pantalla principal.
- Detalle al hacer clic en un panel de vidrio que desliza; sin repetir la lista de agentes que ya está en el lienzo. Terminal de solo lectura dentro del detalle, abierta solo con clic.
- Minimapa que no se corte; controles de zoom ordenados; búsqueda ⌘K conservada.
