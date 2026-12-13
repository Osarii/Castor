---
name: feedback-modelo-auditor
description: "En Castor, el auditor Claude va con Sonnet; Haiku le ha dado muchos errores al usuario"
metadata:
  node_type: memory
  type: feedback
  originSessionId: f3359721-eaee-45d8-837b-10049016f402
  modified: 2026-10-28T16:23:37.219Z
---

Para auditar en Castor (ORCHESTOR) el usuario prefiere Sonnet. No proponer Haiku para el auditor ni para el planificador.

**Why:** el usuario dijo (2026-10-28) que Haiku le ha dado muchos errores.

**How to apply:** al proponer ahorro de uso de Claude, usar Sonnet como piso. Hoy `ORCHESTOR_CLAUDE_MODEL` es uno solo para todos los roles de Claude (`server/app.mjs`), y `start-fs9.sh` ya lo fija en `sonnet` con esfuerzo `low`. Separar el modelo por rol sería una tarea F# nueva. Ver [[project_estado_castor]].
