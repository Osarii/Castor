# Rediseño de navegación de Castor · ronda 4

Fecha: 2026-11-22. Esta ronda reemplaza la navegación de las rondas 1 a 3. Se conservaron los tokens, fuentes y marca de `DISENO.md`.

## Modelo de uso

**Proyecto → tarea → pestaña.** Una tarea visible corresponde a un objetivo persistente de Fiber. La barra recupera el objetivo desde `objetivos.listar` y lo vincula al proyecto por los IDs guardados en su conversación real. Cada tarea muestra estado, agente, pin y aviso de cambios sin leer. El centro abre Chat del agente, Fases, Diff o Diseño/Navegador. El proyecto abre su Tablero.

## Mapa antiguo → nuevo

| Antes | Ahora |
| --- | --- |
| Hoy con aprobaciones | Filtro «Te necesitan» de tareas; conteo global en el encabezado |
| Entradas → Reuniones / Reportes | «Más» → Reuniones / Reportes |
| Biblioteca → Casos parecidos | «Más» → Biblioteca |
| Barra por dispositivos con proyectos | Barra de proyectos expandibles con tareas Fiber; + por proyecto |
| Proyectos → Resumen | Proyecto → Tablero |
| Proyecto → Chat / Fases | Tarea → Chat del agente / Fases |
| Diff dentro de la fase | Tarea → Diff; las fases conservan capturas antes/después |
| Proyecto → Lienzo con nodos fijos | Tablero de tareas reales con zoom, arrastre, notas, checklist y kanban |
| Proyecto → Diseño | Tarea → Diseño/Navegador |

## Qué se tomó de las referencias

- **Orca:** proyecto expandible, tarea como fila principal, búsqueda y salto ⌘J, prioridad de tareas que necesitan intervención, pin, estado dormida, pestañas por tarea y comentarios anclados a líneas del diff. «Enviar al agente» compone un borrador único en el chat; el operador pulsa «Continuar» para enviarlo y consumir cuota. La anotación de elementos y capturas reutiliza Design Mode.
- **SymVibe:** tablero con tarjetas de tareas/agentes, indicadores globales de trabajo y atención, zoom y arrastre, notas, checklist, kanban y píldora Git junto al trabajo. Las tarjetas muestran la última salida disponible del objetivo y su botón «Continuar» cuando está pausado.
- Las referencias se contrastaron con la [documentación de Orca](https://github.com/stablyai/orca), su [primer recorrido](https://github.com/stablyai/orca/blob/main/docs/site/content/docs/first-session.mdx), la [documentación de SymVibe](https://www.symvibe.com/docs) y su [guía del tablero](https://www.symvibe.com/docs/board). La implementación adapta el comportamiento a la marca de Castor; no usa sus marcas, iconos ni textos.

## Persistencia y cuota

- Objetivos, estados, fases y parches vienen de Fiber. El diálogo «Nueva tarea» crea un objetivo **pausado** con el repositorio, base, alcance y pruebas reales que escribe el operador o ya existen en el contexto del chat; acepta solo Codex y Antigravity, los implementadores que valida Fiber. No inicia agentes al crear.
- Pin, pestaña recordada, firma vista, comentarios de diff, notas, checklist y kanban se guardan en `localStorage` del equipo. No se presentan como datos sincronizados.
- «Continuar» en Fases y en la tarjeta del Tablero advierte que inicia agentes y consume cuota. El compositor del chat solo envía al pulsar «Continuar»; Enter escribe en el campo. Design Mode también exige un botón «Continuar» para enviar anotaciones o ejecutar Fiber.

## Pendiente por contrato o dato ausente

1. **Vinculación completa:** `objetivos.listar` no devuelve `proyecto_id`/`trabajo_id`. Los objetivos creados fuera del chat de un proyecto no pueden aparecer con seguridad en su barra. Añadir ese campo al contrato Rust y migrar la asociación, sin inferirla por título.
2. **Handoff:** Fiber no expone una operación para transferir un objetivo con resumen a otro agente. Falta contrato y recibo de transferencia antes de habilitar el botón.
3. **Preview junto al tablero:** Diseño tiene navegador real por proyecto, pero no comparte su sesión ni URL activa con el Tablero. Falta un contrato de sesión compartida para incrustar un preview vivo fiable.
4. **Uso por proveedor:** no existe un dato de cuota o consumo actual por Claude, Codex y Antigravity; la píldora se omitió.
5. **Origen:** los objetivos no incluyen vínculo tipado a reunión o reporte. La tarjeta omite ese dato hasta que el contrato lo provea.

La píldora Git sí usa datos reales: el nuevo comando Tauri `estado_git` consulta `git --no-optional-locks status --porcelain=v1 --branch` sobre el repositorio configurado. Si no hay ruta válida o Git falla, se omite la píldora. No se ejecutó Git en el sandbox de desarrollo.

## Verificación

En `prototipo/`, con RTK: `bun test` 189 correctas, 0 fallidas; `bunx --bun svelte-check --tsconfig ./tsconfig.json` 569 archivos, 0 errores y 0 avisos; `bun run lineas` 198 archivos, máximo 949 líneas; `bun --bun vite build` correcto. En `src-tauri`, `cargo test --offline` 22 correctas y `cargo clippy --offline -- -D warnings` sin avisos. En `fiber-rs`, Clippy sin avisos; `cargo test --offline` terminó con 113 correctas, 12 fallidas y 1 ignorada por restricciones del sandbox: `sandbox-exec` devuelve “Operation not permitted”, el bind a `127.0.0.1:0` está denegado y `getconf` falla al consultar cachés de proveedores. No se ejecutó «Continuar» ni se consumió cuota.

La app exige inicio de sesión Supabase. No se vio ningún estado autenticado, ni se verificó visualmente el tablero, el diálogo o la navegación a 720 px con datos reales. Las pruebas cubren el modelo de estados, el orden de ⌘J, el conteo de no leídos y el anclaje de líneas del diff; falta una prueba manual con sesión y evidencia Fiber real.
