My request for Codex: Sí: implementa las correcciones de la auditoría de la UI Universo de Weir: capturas reales, verificación visual, mediciones y commit local.

## My request for Codex

Sí: implementa y termina la tarea. Si el usuario no está, decidí vos solo, sin preguntar.

Contexto: la UI Universo en `orchestor/desktop/ui/` quedó con código, pruebas (bun 18/18, cargo 145/145 verificados por el auditor) y bundle (~71 KB gzip) correctos, pero sin capturas, sin verificación visual, sin medición de arranque/memoria y sin commit, porque el sandbox bloqueó Chrome y el índice de Git. Esta ejecución corre con acceso completo (`-s danger-full-access`).

Hacé, en orden (el rediseño visual de abajo va PRIMERO, antes de capturas y mediciones):

0. **Rediseño visual (pedido del usuario, que vio la app y dijo «se ve muy meh, no quiero cards, quiero algo más llamativo»).** Quitá las tarjetas rectangulares como forma de los nodos. Hacelo así:
   - **Cuerpos celestes reales:** el sol es un orbe con corona, brillo y pulso suave; los planetas son esferas con degradado, anillo de órbita y glow del color de su estado; las lunas (skills/plugins/mods) orbitan despacio alrededor de su planeta; las galaxias del universo son remolinos/nebulosas de puntos, no cajas. El nombre va como etiqueta pequeña debajo o al lado, no dentro de una tarjeta. Fondo de estrellas con paralaje suave.
   - **Cables como rayos de energía:** líneas con brillo y partículas que viajan en el sentido del flujo; los pasos numerados 1-2-3-4 se muestran como pulsos/etapas escalonadas a lo largo del cable (sin amontonar círculos), con el número solo al pasar el cursor o al seleccionar.
   - **Estado visible sin leer:** salud y estado se leen por color, brillo y animación (verificado = verde estable, en curso = pulso, reparando = ámbar, falló = rojo parpadeante lento, cancelado = apagado). Los servicios (Fiber, Castor, la PC) se resumen como un indicador de salud en el sol o en una barra mínima; el detalle técnico NO se muestra en la pantalla principal.
   - **Detalle al hacer clic**, en un panel flotante o lateral que desliza; no repetir la lista de agentes que ya está en el lienzo.
   - **Textos:** nunca mostrar UUID largos ni el texto crudo del prompt de la misión como título; usar un nombre corto legible (derivá uno o permití renombrar) y dejar el prompt completo dentro del detalle, colapsado.
   - **Minimapa** sin cortarse; controles de zoom ordenados.
   - **Mission Control** pasa a llamarse «Avanzado» (o «Diagnóstico»): se conserva COMPLETO, pero fuera de la navegación principal (por ejemplo en un panel o entrada secundaria). El Universo es la pantalla de inicio.
   - Mantené: terminal de solo lectura al clic, accesibilidad (alternativa de lista, teclado, `prefers-reduced-motion` sin animaciones), tema claro/oscuro, sin React, rendimiento (animaciones con CSS/transform o canvas ligero, sin librerías pesadas; meta de entrada < 150 KB gzip). Usá las skills Better UI e Impeccable y dejá el sistema actualizado en `DESIGN.md`.
1. `cd orchestor/desktop/ui`, `bun install`, `bun run build`, y levantá `bun run dev` (o preview) en 127.0.0.1. Corré `bun run test:ui` (Playwright) y arreglá lo que falle en la UI (no en `fiber/`, `server/`, `src/`).
2. Guardá capturas reales (PNG) en `orchestor/docs/roadmap/prompts-gravity-rust/informes/ui/`: universo, galaxia, sistema (sol+planetas+lunas), agente con terminal abierta, Mission Control, tema claro y oscuro, y el escenario de 200 proyectos. Revisalas mirándolas: corregí solapamientos, texto cortado, contraste y foco.
3. Medí con la app real (`cargo tauri build --bundles app`, abrir `target/release/bundle/macos/Weir.app`): memoria en reposo sumando proceso principal y WebKit (meta < ~80 MB), tiempo hasta primera pantalla útil (< 300 ms) y fluidez del universo con 200 proyectos. Anotá números reales en `informes/ui/medidas.json`.
4. Actualizá `informes/ui-universo.md` con lo hecho, sin afirmar nada que no ejecutaste, y terminá con `UI UNIVERSO: TERMINADA` o `UI UNIVERSO: INCOMPLETA`.
5. Commit local solo de tus archivos (rutas explícitas, nunca `git add -A`), en rama `claude/rust-weir-cccfcd`. Nunca push, merge, rebase ni cambio de rama.

Reglas: sin React, no tocar `fiber/`, `server/` ni `src/`, sin dependencias de red en ejecución, no lances agentes reales, la terminal sigue de solo lectura y se abre solo con clic.
