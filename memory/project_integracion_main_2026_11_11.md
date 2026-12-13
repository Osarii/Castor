---
name: integracion-main-2026-11-11
description: "Estado tras unir ramas a origin/main (a692335) y el trabajo del 2026-11-11 tarde; ramas locales listas, sin push"
metadata:
  node_type: memory
  type: project
  originSessionId: cc9032ef-70a1-46b6-8c59-b4130e1f1fe1
  modified: 2026-11-12T00:20:27.477Z
---

El 2026-11-11 el usuario autorizó unir y subir. `origin/main` = `a692335` (weir-token, weir-windows, castor-estilos, ahorro-tokens, gravity/docs-entrega, `buscador/` en Go). El `main` local de ANCHOR ya está igual (ff).

**Hecho la tarde del 2026-11-11 (sin push):**
- `claude/castor-umbral` d2bd7b1: umbral −2.5 del reranker (`sin_coincidencia`, `puntaje_reranker`, flag `-umbral-reranker`). Calibrado con 30 consultas con respuesta (30/30) y 24 inventadas sin respuesta (21/24). Datos en la carpeta de notas de la sesión.
- `claude/castor-estilos` 452d231 + 1e43e5e: plantillas zip `{{campo}}` en `estilos/plantillas/` y `.sp` retirado (doc: `orchestor/docs/estilos-sp-descartado.md`).
- `claude/fiber-clippy` 987ade4: avisos de clippy solo-Unix; Windows NO se pudo compilar desde el Mac.
- `claude/integracion-entrega` (worktree en scratchpad `wt-int`): las tres unidas con `--no-ff` sobre origin/main, sin conflictos; pruebas lanzadas con `int.sh`, resultados en `int-*.txt` del scratchpad. Falta revisarlas, aprobar y hacer push de main.
- Benchmark RRF real: reranker gana (MRR@10 0.753 vs 0.62 base, +~220 ms). Casos a mano YA están en Supabase (base local == Supabase, 5180). Token Supabase renovado en `~/.gemini/config/mcp_config.json`.

**Pendiente:** aprobar y subir; probar Windows; mostrar `sin_coincidencia` en la UI; borrar CSS sin usar de `EstilosView.svelte`; conectar plantillas zip a la UI y al prompt; ramas viejas de origin sin borrar (8 unidas; castor-main, castor-engine-search y codex/castor-vision-gpu NO unidas).

**Why:** entrega del curso 16 de diciembre de 2026.
**How to apply:** no rehacer merges; ver [[project_sp_prueba_y_fable_motor]] y [[project_estado_castor]].

**Actualización 2026-11-12 (sesión castor-estilos):** `origin/main` = d0aa23b (push aprobado). Incluye la UI de `sin_coincidencia` en buscador/web, CSS muerto quitado de EstilosView, pestaña «Plantillas zip» (PlantillasPanel.svelte + prompt-plantilla.js) y comandos Tauri `async` (arreglo de la pelotita en Mac: los `fn` sync corrían en el hilo principal). Weir dev corre desde ANCHOR; el servidor viejo del 4327 se detuvo.
**Siguiente:** Castor (Go) aún NO corre en la PC (100.69.82.115 solo tiene Ollama 11434); prompt para Codex PC pasado al usuario. Luego 3 runs en Weir: sin plantilla, con plantilla MIT (Start Bootstrap, quitar JS/CDN por el validador) y con error sembrado vía MCP. Modelos pedidos: auditor Claude Sonnet bajo, Codex gpt-5.6 bajo, Gemini 3.8 flash medio (verificar nombres). Todo corre en la PC; el Mac solo tiene Weir. Ramas sin unir (castor-cuentas, engine-search, vision-gpu): no unir completas, cherry-pick si hace falta.
