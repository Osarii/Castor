---
name: codex-modelo-luna-bajo
description: Para programar usar Codex con gpt-6.2-sol y razonamiento medium (desde 2026-12-02)
metadata:
  node_type: memory
  type: feedback
  originSessionId: bb34604e-df9e-45e3-88e5-6b2ce4496806
  modified: 2026-12-03T03:47:34.441Z
---

El código se programa con `codex exec -m gpt-6.2-sol -c model_reasoning_effort=medium`. El 2026-12-02 el usuario dijo «con gpt 6.2 sol medio» (reemplaza a `gpt-6.1-sol`, que había confirmado el 2026-11-30; antes `gpt-6-sol`).

**Why:** es el modelo que eligió; ya agotó la cuota de Codex antes, así que no subir el esfuerzo sin que lo pida.

**How to apply:** pasar modelo y esfuerzo explícitos en cada lanzamiento y confirmarlo en el log. Cuando el usuario dice «que lo haga codex», yo escribo el brief (en ~/Documents/Quimera_noche/briefs/) y lanzo `codex exec` en segundo plano; yo reviso, pruebo y hago el commit.
