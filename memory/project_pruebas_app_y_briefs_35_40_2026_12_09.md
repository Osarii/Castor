---
name: pruebas-app-y-briefs-35-40-2026-12-09
description: "2026-12-09 — 35 y 36 hechos y verificados sin commit; briefs 37/38/39 sin lanzar, 40 cancelado; dirección de diseño: vida sutil, sin glass"
metadata:
  node_type: memory
  type: project
  originSessionId: c719e898-364d-4932-a86f-dfab667e69b3
  modified: 2026-12-09T17:42:04.744Z
---

2026-12-09 ~11:00–12:00 (sesión de pruebas). Encargos 35 (pantallas Agentes/Automatizaciones/Terminal/Navegador/Notas/Todos los proyectos con más interacción) y 36 (modo de prueba de UI: `CASTOR_PRUEBA_UI=1` + `CASTOR_DATA_DIR` copia + `CASTOR_PRUEBA_PUERTO`, solo debug) hechos por Codex cuenta `tercera`, verificados: bun 998, check 0/0, fiber 602. Sin commit, release NO recompilada con 35/36 (la release abierta es la de 29–34). Desvío del 36: `dirs` y `rusqlite` como dependencias directas.
- `cargo test` de src-tauri falla en `coordinador_alcance::tests::no_propone_node_ni_comandos_vacios` (preexistente: `trusted_runner.rs` acepta `npm test`). Brief 38 espera decisión de Jared sobre permitir `npm test`.
- Modo de prueba muestra proyectos pero 0 tareas (las tareas viven en localStorage del WebView y el modo usa incognito) → brief 37. Sin eso no se puede probar por el puente: Hoy con fases, recorrido, «Abrir la web», «Por qué», informe de mycar (el informe guardado es anterior al 34 y no trae severidad; mycar no aparece en la lista de proyectos).
- Brief 39: dictado de voz a texto en Notas (sin lanzar). Brief 40 (tarjetas clicables + glow) CANCELADO por Jared; renombrado `40-CANCELADO-...`.
- Generador (~/Desktop/generation) sigue exigiendo PostgreSQL; falta verificar el 33 creando un proyecto nuevo con la release. Lag Conversar→agente sin medir.
- Mac Intel: nada de `backdrop-filter`/glass/aurora/grano SVG (decisión). Jared rechazó brutalismo («muy pesado») y minimalismo plano («le falta vida»); quiere vida sutil, no exagerada. Mockups en side-session-notes/…/estilos-*.html.
- Puente de UI: debug + CASTOR_UI_BRIDGE=1, POST /ui con Bearer (ui-bridge.json); single-instance impide abrir el debug con la release abierta salvo en modo de prueba.

**Why:** Jared quería probar lo nunca visto de 29–34 y pulir el diseño sin exagerar.
**How to apply:** pendientes: lanzar 37 y 39 (cuenta `tercera`, `correr-solo-brief.sh`), decidir 38, definir diseño sutil, recompilar con 35/36 y probar por el puente. Ver [[estado-2026-12-09-cola-29-34-subida]] y [[feedback-no-romper]].

**Actualización 2026-12-09 ~12:20 (sesión de verificación 39/40b):**
- 39 hecho (dictado en Notas, Codex `otra`): bun 1004, check 0/0.
- 40b hecho por Gravity (tarjetas clicables en Todos los proyectos/Te necesita/Registro de agentes, hover elevado, sin glass/blur/glow/grano; solo `--tarjeta-elevada` y sombra de una capa en flotantes). Verificado fuera del sandbox: bun 1008/0 fallos, check 0/0, líneas OK (proveedor_real.rs 948/950), fiber 602, src-tauri falla solo `no_propone_node_ni_comandos_vacios` (preexistente). Sin commit.
- Debug compilado con 35/36/39/40b (`target-dev-embebido`) y lanzado en modo de prueba, PERO queda en la pantalla de login («Entra o crea tu cuenta», sesión Supabase/GitHub; la ventana es incógnito): no se pudo probar nada por el puente sin que Jared inicie sesión. Debug cerrado. Falta brief para que el modo de prueba salte el login (junto con las tareas, 37).
