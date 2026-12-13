---
name: project-pulido-fases-mcp-2026-11-25
description: Estado 2026-11-25 del pulido de fases y del MCP de Castor (ramas, qué está unido, qué corre, pendientes); sin push por orden del usuario
metadata:
  type: project
---

Worktree principal ~/Documents/Castor_UI_logica, rama `logica/pulido-fases` (desde logica/roles-modelo). SIN PUSH hasta que esté terminado (orden del usuario). Diseño en `docs/diseno_plan_maestro_fases.md` y `docs/traspaso_captura_automatica_fases.md`.

Unido en logica/pulido-fases (commit 12e2192, pruebas verificadas fuera del sandbox de Codex): estado `parcial` con checkpoint, `prueba_aceptacion`, HEAD/rama inmutables, `depende_de` no lineal en el planificador (chat unificado), captura automática antes/después en la UI, `recuperar_ultima`, `max_fases_por_corrida`. Falta: botones UI de reanudar/límite, prueba en vivo con Diseño real.

Rama `logica/pulido-fases-mcp` (worktree ~/Documents/Castor_PF_mcp, incluye lo anterior): MCP `castor-mcp` por stdio (lectura por defecto, escritura con CASTOR_MCP_PERMITIR_ESCRITURA=1, `confirmado:true` para continuar/aprobar), commit c9144da + merge. Codex (gpt-6-luna bajo) construye encima: (1) capturas de pantalla `captura_pantalla` (ventana/URL local, CASTOR_MCP_PERMITIR_CAPTURA=1) + `tarea_recuperar_ultima`, en curso; (2) después, prompt listo en la carpeta scratchpad de la sesión (`prompt_mcp_real.md`): ejecución con agentes reales (`CASTOR_MCP_EJECUTOR=real`, `CASTOR_MCP_REPOS_PERMITIDOS`, `objetivo_esperar`). Las pruebas del proyecto las hará Codex vía MCP con agentes reales.

Trello (listas jared) actualizado con 3 tarjetas el 2026-11-25; falta moverlas al terminar.

**Why:** el usuario quiere que Codex pruebe Castor de verdad por MCP, incluyendo lo visual.
**How to apply:** al retomar, revisar informes en las carpetas `informe_*.md` del scratchpad si siguen; revisar cada diff y repetir cargo test/clippy fuera del sandbox antes de unir; el literal de `Politica` en src-tauri/src/objetivos/despacho.rs ya incluye max_fases_por_corrida. Relacionado: [[project-estado-2026-11-24-cierre-sesion]], [[project-mejoras-castor-brainstorm-2026-11-24]].

ROL DE CODEX (pedido por el usuario 2026-11-25): Codex será el tester de Castor vía MCP: prueba todas las opciones de la app, se encarga de que funcione y busca errores. Falta para eso: (a) agentes reales por MCP (prompt_mcp_real.md), (b) capturas (en curso), (c) manejo de la UI de la app Tauri (clics/navegación; hoy el MCP solo cubre el motor y capturas; hay que decidir cómo: puente de pruebas en la app o Playwright sobre el front), (d) guía `docs/tester-codex.md` con lista de todas las opciones a probar y registro de errores encontrados. Los errores van al Trello solo en listas «jared» (lo hace Claude, no Codex).

ACTUALIZACIÓN (misma sesión): capturas del MCP unidas en logica/pulido-fases. Modo real del MCP: DOS pasadas de Codex, quedó WIP incompleto (commit solo en logica/pulido-fases-mcp, NO unido a pulido-fases). Hecho: objetivo_esperar, repos permitidos, degradación a fail_closed, preflight. FALTA: ejecutor inyectable (EjecutorReal se instancia directo; se puede resolver dentro de src/mcp sin tocar el motor) con pruebas simuladas de flujo/doble continuar/cancelación/cierre limpio, manejo de SIGTERM/SIGINT, objetivo_esperar sin worker. Prueba de captura PNG en mcp_stdio falla por tiempo (30 s) solo cuando corre la suite completa en paralelo; sola pasa. Prompt: scratchpad prompt_mcp_real2.md. Después: puente de pruebas de UI y docs/tester-codex.md.
