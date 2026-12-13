---
name: project-plantillas-motor-2026-11-12
description: "Estado 2026-11-12 de plantillas de Fiber (Run A/B verificadas, rama de unión, motor multiarchivo en curso, 3 plantillas elegidas)"
metadata:
  node_type: memory
  type: project
  originSessionId: 4862a46d-f190-4539-becd-f2fa3e33a71b
  modified: 2026-11-12T16:24:53.890Z
---

Run A y Run B (plantilla TailAdmin) quedaron VERIFIED el 2026-11-12. Rama local de unión gravity/union-plantillas-contexto (43f1f3c, worktree ORCHESTOR_GRAVITY_UNION), sin push; fmt/clippy/199 tests OK. Run C (error sembrado + Castor) pendiente: necesita la PC encendida.

En curso: Codex en gravity/motor-plantillas (ORCHESTOR_GRAVITY_MOTOR: zip multiarchivo, campos lista, escape por contexto) y Gravity en gravity/validador-plantillas (ORCHESTOR_GRAVITY_VALIDADOR: especificación y validador). Notas: side-session-notes/local_40282dd9-.../.

Decisión del usuario: 3 plantillas TAL CUAL (código idéntico, solo campos que rellena el agente; Fiber renderiza): AayushBharti/ai-saas-landing-starter (textos en constants/index.ts), MarcosCamara01/ecommerce-template (datos en DB; decidir semilla de productos), TailAdmin/free-react-tailwind-admin-dashboard (textos en src/messages/es.json). Clonadas en ORCHESTOR_PLANTILLAS_FUENTE. Prueba de aceptación: render con textos originales == repo original. Motor debe subir límites (~800 archivos, ~16 MB).

**Why:** la plantilla baja el gasto de tokens (Run B ~2 min, Codex no interviene).
**How to apply:** al retomar, revisar ambas ramas, unirlas, subir límites, escribir listas de campos.
