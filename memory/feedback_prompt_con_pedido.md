---
name: feedback-prompt-con-pedido
description: Todo prompt para Codex/Gravity/OpenCode debe empezar con una línea de pedido explícita
metadata:
  node_type: memory
  type: feedback
  originSessionId: 5b0bf449-d22f-414f-95ab-ac0894e205a5
  modified: 2026-11-05T20:27:05.882Z
---

Todo prompt que escriba para Codex, Gravity u OpenCode empieza con una línea de pedido explícito, por ejemplo «Sí: implementa la tarea X descrita abajo, completa, sin commit ni push.», antes del título.

**Formato obligatorio (2026-11-06, tras una tercera queja):** la línea 1 es `My request for <Agente>: Sí: implementa…`, y después va una sección `## My request for <Agente>` con el mismo pedido, antes del título. Empezar solo con «Sí: implementa…» NO alcanzó: Codex siguió viendo vacío el pedido.

**Why:** Codex rechaza la tarea si el campo «My request» queda vacío. El usuario se quejó dos veces («deja de dejar eso empty»).

**How to apply:** pon esa línea en el archivo del prompt mismo, no le pidas al usuario que la agregue. Ver [[project_estado_castor]].
