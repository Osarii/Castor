---
name: project-fiber-castor-medicion
description: "Estado al 2026-11-09 de Fiber→Castor (llamada en reparaciones, mutaciones, 12 corridas medidas) y pendientes; todo sin commit"
metadata:
  node_type: memory
  type: project
  originSessionId: bccc5437-6f11-4299-9bfd-ca21a1972afb
  modified: 2026-11-10T00:45:06.705Z
---

Fiber→Castor quedó implementado y medido el 2026-11-09 en `ORCHESTOR_MVP_REAL_001/orchestor`, **sin commit**. Archivos: `server/fiber-castor.mjs`, `server/experiment-replay.mjs` (+ tests), `bin/corrida-medida.sh`, `bin/mutaciones-check.mjs`, `bin/resumen-corrida.mjs`, `experiments/mutaciones-006/` (RESULTADOS.md). Cambios también en `live-runner.mjs`, `mission-orchestration.mjs` y su test, y `app.mjs`, mezclados con cambios de otra sesión (captura de tokens).

Filtro estricto: puntaje ≥3.0, ≤2 del mejor, mismo código, frase y nombre; hasta 3 casos; sin consulta en errores de lógica. Resultado de 12 corridas: Codex −20 % de entrada con Castor; Antigravity sin efecto claro; el tiempo no cambia (lo domina el auditor).

**Why:** el usuario decidió que solo Fiber llama a Castor, y solo cuando fallan las pruebas ([[project-fiber-castor-roles]]).
**How to apply:** pendientes: el commit (separar las partes de la otra sesión), instalar el release B12 de Codex en `~/castor-buscador`, quizá el modo sin auditor, y la app de escritorio Weir con Tauri/Rust (el usuario quiere que la haga Codex; el prompt está en la carpeta de notas side-session-notes/local_efd9428a-…/prompt-codex-weir-tauri.md). Notas completas en esa misma carpeta.
