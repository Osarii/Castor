---
name: project-conversar-rediseno-2026-12-10
description: Rediseño de Conversar (encargos 51–54 con Gravity) en rama claude/vigorous-chaplygin-ee9d05, 4 commits sin push
metadata:
  type: project
---

Rediseño de la pantalla Conversar de Quimera, hecho por Gravity y verificado el 2026-12-10, en la rama `claude/vigorous-chaplygin-ee9d05` (base c7c92613), **sin push ni unión a integrado**:
- 696bdb44 (51) dictado dentro de la caja, como la referencia Glyph Mound de 21st.dev (Jared lo quería así, no en placa aparte).
- 183702df (52) hilo portado de Message Parts de chatcn (MIT; código libre en chatcn.dev/r/<nombre>.json).
- 46a38d7c (53) compositor con selector de IA dentro de la caja y portada en una línea.
- fc24a088 (54) lista de conversaciones: menú nativo, renombrar (F2/doble clic), ⌥⌘N (⌘N ya es «Agregar proyecto»).

**Why:** Jared pidió el rediseño y un commit por fase ([[feedback-commit-por-fase]]).

**How to apply:** pendiente que Jared pruebe el vuelo de palabras con voz real y el hilo con respuestas reales (el modo de prueba aislado no los permite); después push y unión con integrado. Asistente.svelte quedó en 625 líneas: candidato a partir. Briefs en ~/Documents/Quimera_noche/briefs/rediseno/51–54, referencias en referencias/.
