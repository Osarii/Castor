# Reseñas de Orca y SymVibe: qué copiar y qué evitar en Quimera

Fecha: 2026-11-22. Estado: **parcial**. Cubre la investigación (pasos 1 a 3). La comparación con lo construido (paso 5) queda pendiente porque Codex seguía ejecutando la ronda 4 y se decidió no gastar cuota esperando.

## Calidad de la evidencia (leer primero)

- Casi no hay reseñas independientes. No aparecieron hilos de Reddit sobre ninguna de las dos.
- **Orca** tiene más material: 3 blogs de terceros, comentarios en Hacker News, issues y changelog de GitHub.
- **SymVibe** tiene muy poco: Product Hunt sin reseñas, directorios que repiten el texto del fabricante. Casi todo lo de SymVibe es **autopromoción** o de una sola fuente. Un directorio muestra «4.0/5 (419+ reseñas)» que no cuadra con Product Hunt (0 reseñas): ignorar esa cifra.
- Las cifras de memoria de Orca (≈2 GB por agente) son **estimaciones de un solo blog**, no mediciones.

## Orca (open source, MIT, Electron; macOS/Windows/Linux/móvil)

| Le gusta (fuente) | Se queja (fuente) | Qué hacer en Quimera |
|---|---|---|
| Un worktree por agente: los agentes no se pisan archivos. **Recurrente** (AgentConn, Margrop, Hacker News) | Consumo de recursos: ~2 GB por agente, ~10 GB con 5. **Solo un blog**, sin medición (Margrop, ago 2026) | Copiar el aislamiento. Mostrar siempre rama/worktree de cada fase. Evitar lanzar muchos agentes a la vez por defecto |
| Función «dormir» un worktree para liberar RAM. **Recurrente** (HN, Aniket) | «Más generación en paralelo = más trabajo de revisión»; recomienda empezar con un solo worktree (Margrop) | Copiar: pausar fases inactivas. Empezar simple: una fase a la vez, el resto colapsado |
| Navegador integrado: clic en un elemento y se envía al agente; comentarios sobre líneas del diff que vuelven al agente. **Recurrente** (HN, Margrop, AgentConn) | Costo de cuota: 5 agentes = 5 veces el consumo (Margrop) | Copiar el comentario sobre diff/elemento como forma de dar feedback **antes** de «Continuar». Mostrar costo estimado en el botón |
| Agnóstico de agente, sin cobro propio, 25+ CLIs (AgentConn) | Funciones desiguales por agente: `--model`/`--effort` solo en algunos (Aniket) | Mostrar qué soporta cada agente (Claude/Codex/Antigravity) en vez de ofrecer controles que no hacen nada |
| Ritmo de releases diario (changelog, fabricante) | Orquestación experimental, nombres de flags cambiantes; recuperación de errores mal documentada (Aniket, sep 2026) | Evitar exponer lo experimental. Documentar estados de error de Fiber en la UI con lenguaje claro |
| Móvil como bandeja de avisos (Aniket) | Bugs abiertos en GitHub (22-nov): agente atascado en «Working» (#47103), imposible volver de la vista de chat a la terminal (#47089), scrollbar vacío en la barra lateral (#47118), cadenas sin traducir (#47116, #47127). **Recurrente en issues**: estados de agente que no reflejan la realidad y vistas sin salida | Copiar el estado de agente, pero con fuente de verdad única. Toda vista debe tener botón de volver |
| Fabricante: «más silencioso en reposo», menos re-escaneos (v1.4.269, v1.4.271) | Documentación solo en inglés; duda editorial sobre su supervivencia frente a Cursor/VS Code (AgentConn) | Mantener todo en español. Anecdótico lo de supervivencia |

Pedidos que faltan en Orca (terceros/issues): recibos tipados de orquestación, programador tipo cron, plantillas de worktree, aviso de no leído en bots, volver a terminal desde chat.

## SymVibe (app nativa Mac, tablero infinito; USD 19/mes)

| Le gusta (fuente) | Se queja (fuente) | Qué hacer en Quimera |
|---|---|---|
| «Mission map»: cada consola marcada como trabajando / descansando / **necesita al usuario**, a partir de los hooks de cada CLI. **Solo fabricante**, sin verificación independiente | Solo macOS 14+ con Apple Silicon; un usuario de Windows lo pide (Product Hunt, comentario de usuario, ~2 meses) | Copiar el estado «necesita al usuario» como eje de la pantalla: es exactamente la aprobación de fases. Quimera ya apunta a Windows (amigo), mantener Tauri |
| Reanuda sesiones al reabrir con el `resume` nativo de cada CLI (fabricante) | Precio USD 19/mes + los agentes aparte. Contradicción sobre prueba gratuita (7 días según su sitio, ninguna según un tercero) | Copiar guardado en cada cambio y reanudar. Quimera sin cuota propia es una ventaja |
| Kanban, notas y previews de localhost junto a las terminales (fabricante; un tercero lo ve como alternativa visual cercana a Maestri) | Git no distingue por agente/worktree. Admitido por el maker y confirmado por un tercero (Product Hunt, Maestri) | Evitar: mostrar estado git **por fase** desde el inicio |
| Voz: planificador que mueve el tablero; pide confirmación antes de matar un agente (fabricante) | Voz y créditos: 10.000 al mes; sin conexión el tablero se bloquea a los ~15 min hasta verificar suscripción (FAQ, fabricante) | No copiar la voz. Evitar bloqueos por licencia o conexión |
| Traspaso entre agentes: la sesión saliente se resume y el resumen llega al nuevo (fabricante) | Pedido de un usuario: en cada tarjeta, **rama y resultado del último test**; el maker lo acepta como siguiente paso (Product Hunt) | Copiar: cada tarjeta de fase con rama, último resultado de verificación y resumen. Es cercano al flujo de Fiber |
| Grupos/equipos de hasta 12 consolas (fabricante) | Sin quejas de rendimiento, curva de aprendizaje o confusión de UI: **no hay datos**, no es que no existan | Evitar el lienzo infinito: para un FDE/empresario un tablero libre exige aprender a organizarlo. Preferir lista/pipeline lineal por fases |

## Lo recurrente (varias fuentes)

1. El aislamiento por worktree y los avisos de «qué agente me necesita» son lo más valorado.
2. El problema común es **sobrecarga de revisión y de cuota** al paralelizar.
3. Los estados de agente poco fiables (Orca: atascado en «Working») y vistas sin salida son la queja de calidad más repetida en issues.
4. El git por agente/fase es una carencia reconocida en SymVibe y un punto fuerte de Orca.

Lo anecdótico: cifras de RAM, dudas de supervivencia de Orca, cifra de 419 reseñas, prueba gratuita.

## Copiar / evitar para Quimera (resumen)

**Copiar**
- De SymVibe: estado «necesita tu aprobación» destacado y global; tarjeta de fase con rama, último test y resumen; reanudar al reabrir.
- De Orca: un worktree/rama por fase visible; feedback anotando el diff antes de «Continuar»; pausar/dormir fases; atajos y panel de PR/diff.

**Evitar**
- Lienzo libre o paralelismo masivo por defecto (revisión y cuota se disparan).
- Estados que no reflejan la realidad y vistas sin botón de volver.
- Exponer opciones experimentales o que no aplican a cierto agente.
- Bloqueos por conexión o suscripción; jerga en inglés.
- «Continuar» sin mostrar qué va a gastar.

## Pendiente (no hecho en esta pasada)

- Comparar con `docs/rediseno-ui.md` y el código de `prototipo/src/lib` una vez Codex termine la ronda 4.
- Lista priorizada de 5 a 10 mejoras para la ronda 5 (se sugiere repetir este paso al terminar Codex; los puntos de «Copiar/Evitar» ya sirven de lista de comprobación).

## Fuentes

- Orca: [AgentConn (24-ago-2026)](https://agentconn.com/blog/orca-ade-agent-fleet-parallel-coding-agents-2026/) · [Margrop (20-ago-2026)](https://blog.margrop.net/en/post/orca-parallel-ai-agent-ide-review/) · [Aniket Karne (12-sep-2026)](https://aniketkarneai.com/blog/2026-09-12-orca-ade-parallel-agent-worktrees-orchestration-dag) · [issues](https://github.com/stablyai/orca/issues) y [releases](https://github.com/stablyai/orca/releases) (fabricante) · Hacker News: [49234357](https://news.ycombinator.com/item?id=49234357), [49234738](https://news.ycombinator.com/item?id=49234738), [49615716](https://news.ycombinator.com/item?id=49615716), [49945016](https://news.ycombinator.com/item?id=49945016) (solo leídos en el resumen del buscador)
- SymVibe: [Product Hunt](https://www.producthunt.com/products/hypervibe-2) · [sitio oficial](https://www.symvibe.com/) (fabricante) · [Emerged](https://www.emerged.app/p/symvibe) · [Product Hunt: alternativas a Maestri](https://www.producthunt.com/products/maestri/alternatives) · [LLM Relevance](https://www.llmrelevance.com/tools/symvibe) · [thistools](https://thistools.app/projects/hypervibe) · [Microlaunch](https://microlaunch.net/p/symvibe)
- No se pudo leer: la reseña de dev.to (404).
