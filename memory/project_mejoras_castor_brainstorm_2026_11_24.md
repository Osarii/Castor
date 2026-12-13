---
name: project-mejoras-castor-brainstorm-2026-11-24
description: Lluvia de ideas Goldfish (vía Codex) sobre funciones nuevas de Castor; brief, top 5 y estado del Paso 0 al 2026-11-24
metadata:
  type: project
---

Brief en docs/concepts_brief_mejoras_castor.md (rama logica/roles-modelo, commit subido; NO está en integrado: el PR #18 ya se mergeó antes). Público doble: consultores FDE y programadores con proyecto propio; núcleo compartido, pasos de cliente (entrevista, NDA, informe) opcionales. Top 5: plan maestro por fases, estado/checkpoints/reanudar, contexto compacto por fase, dependencias entre fases, entrevista guiada opcional. Fuera del primer alcance: biblioteca entre clientes, embeddings, ramas por fase. Preguntas abiertas: tamaño de fase, formato de dependencias, fase parcial, presupuesto medido vs estimado.

Paso 0 de actividad: PR #18 mergeado en integrado; traspaso para el agente de la UI en docs/traspaso_actividad_ui.md (commit 644791b, en logica/roles-modelo, aún sin PR a integrado). Pasos 4 y 8 sin probar, 5 bloqueado por UI.

**Why:** no repetir la lluvia de ideas ni perder dónde quedó cada documento.
**How to apply:** Goldfish se corre con `codex exec -m gpt-6-luna -c model_reasoning_effort=low -s workspace-write - < prompt` (el usuario pidió que lo lance Codex, no yo). Relacionado: [[project-paso0-actividad-2026-11-24]].
