---
name: sp-prueba-y-fable-motor
description: Resultado de la prueba de costo de .sp (no ahorra) y plan de analizar el motor en 4 partes con Fable 5.2
metadata:
  type: project
---

Prueba real 2026-11-11 (rama claude/castor-estilos, 17/18 corridas): `.sp` cuesta ~US$0,126/corrida frente a 0,063 (prosa) y 0,057 (JSON), cumple 4/6, usa raw 5/6. El costo lo dominan el contexto del agente y los reintentos, no la salida. Decisión de Fable: quedarse con el pack como contrato de estilo + validador; el compilador de páginas queda como experimento.

El usuario quiere que Fable 5.2 analice el motor (orchestor/src + server) en 4 partes para ahorrar contexto: 1 planificación, 2 proveedores/llamadas, 3 ejecución/reintentos, 4 aislamiento/auditoría. Paquete de la parte 2 listo en `orchestor/docs/roadmap/prompts-gravity-rust/informes/paquete-fable-parte2-proveedores.md` (worktree castor-estilos, sin commit).

**Why:** el ahorro real está en el motor, no en el formato.
**How to apply:** preparar un paquete corto por parte; analizar de una en una; pendiente el validador de HTML libre (reutilizar lista blanca de pack.js).

## Actualización 2026-11-11 (tarde): plan de ahorro de tokens en cola (no ejecutado)
- Fable 5.2: el gasto real está en `orchestor/server/live-runner.mjs` y `mission-orchestration.mjs` (no en `orchestor/src/`, que está cerrado). Plan de 8 cambios.
- Cambio 0 (medición por rol) hecho y aprobado: worktree `.claude/worktrees/ahorro-tokens-medicion`, rama `claude/ahorro-tokens-medicion`, commit 15d74a0. Reservas: no mezclar caché Claude/Codex; uso parcial no cuenta como 0.
- Cola de fases 0b,1,2,3,4,5,6,7 lista en el scratchpad de la sesión castor-estilos (`.../scratchpad/ahorro/correr-fases.sh` y `fase-*.md`); detenida por falta de cuota de agentes. Línea base de pruebas (bun): 146 pasan, 35 fallan (los mismos). Lanzar solo cuando haya cuota.
- Cambio 1 (saltar auditor con pruebas rojas) y 2 (modelo/esfuerzo por rol; por omisión sin cambios) son los de más ahorro; la 7 (omitir Supervisor) es dudosa.

## Actualización 13:35 (2026-11-11): fases de ahorro hechas
Rama `claude/ahorro-tokens-medicion` (worktree `ahorro-tokens-medicion`, sin merge/push): 0b e1bc5aa, 1 2fbc59d (modelo/esfuerzo por rol, off por omisión), 2 b90e18c (omitir auditor con pruebas rojas), 3 9b51717, 4 8eb1aa6, 5 c179139 (`mission.max_tokens` fuera del manifiesto S0), 6 987bfdd; la 7 quedó INCOMPLETA a propósito (S0 no tiene instrucciones del operador; omitir Supervisor cambiaría el contrato). Pruebas: 156 pasan/35 fallan (los mismos). Cuidado: las pruebas e2e de `server/*.test.mjs` (16 fallan, SQLite no abre bajo bun) son las que cubrirían estos cambios, así que están poco probados. Gravity diagnostica los 35 fallos (informe `diagnostico-35-fallos.md` en castor-estilos). Falta: auditar los commits, medir con una misión real, decidir merge.

## Hallazgo 14:00: regresión de la fase 2 (b90e18c) en la rama de ahorro
`node --test server/*.test.mjs`: base 68 pasan/3 fallan; ahorro 66/7. 4 pruebas nuevas fallan (Fiber->Castor x2, REPAIR routed to owner, experiment replay). Causa: sin el auditor, los hallazgos sintéticos del motor culpan a TODOS los archivos, así que con 2+ implementadores la reparación llama a todos (más invocaciones, no menos) y se pierde la reparación dirigida. Opciones: omitir auditor solo con un implementador, atribuir fallos a archivos desde la salida de pruebas, o revertir b90e18c. Usar siempre `node --test` (no `bun test`): 34 de los 35 fallos de bun son de bun. El resto de fases sin regresiones conocidas en tests/ (190/1).

## 14:40: rama de ahorro auditada y arreglo 2b
Fase 2b bb1919e: el auditor se omite con pruebas rojas solo si hay UNA asignación; server/ vuelve a los fallos de la base (usar siempre `node --test`). Auditoría por diff de fases 1,3,4,6: OK; `codexRoles` está en la configuración de ejecución (`this.mission`), no entra al hash de S0 (que es sha256 de los bytes del manifiesto). Nota fase 3: el límite de diff del auditor bajó de 40.000 a 20.000 caracteres (más turnos de herramientas con diffs medianos): medir. NO se hizo la misión real (el usuario prohibió runs de Weir y hay poca cuota). Gravity en paralelo: menores A (ahorro: aserción vieja + nota node --test) y B (validarHtmlLibre en castor-estilos). Sin merge decidido.

## 14:25: corridas reales medidas (4, `dependencia-faltante`, sin Castor, base vs ahorro)
Todas VERIFIED, 1 reparación, 2 ciclos. Claude US$ base 0,355/0,338 vs ahorro 0,316/0,332 (≈ -6%, dentro del ruido). Codex entrada nueva 22k/43k (base) vs 24k/13k (ahorro). Conclusión: sin ahorro claro en este escenario (1 asignación; la fase 2 omitir auditor no se activó porque la reparación ya ocurre tras auditoría). Para medirlo: más corridas o `require-en-esm`. Digest de agy actualizado a 1.5.6 (sha 8ae58fb7…) SIN commit en worktrees castor-estilos y ahorro; se corre con `corrida-medida-p.sh` (scratchpad) con ORCHESTOR_DATA_DIR real y puerto 4328 (4327 es la API de Weir.app).

## 2026-11-16: el usuario confirma que .sp está DESCARTADO
No listarlo como pendiente (ni «cerrar A», ni parte B, ni su plazo del 25 de noviembre). Me equivoqué al ponerlo en la lista de pendientes leyendo ESTADO.md, que está desactualizado (llega hasta 2026-11-11). **Why:** la prueba mostró que no ahorra. **How to apply:** al resumir pendientes, contrastar ESTADO.md con esta memoria antes de listar; no resucitar .sp sin que el usuario lo pida.
