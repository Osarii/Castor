# Informe: concurrencia real de fases con agentes reales

Fecha: 2026-11-25 · Rama: `claude/conc-agentes-reales-7ab5de` · Sin push ni fusión.

Sigue a `informe_concurrencia_real.md`, que solo había probado ejecutores falsos.

## Montaje

- Motor por MCP stdio (`castor-mcp`, modo real), sin la UI.
- Repositorio Git temporal con dos fases independientes: `src/saludo.py` + `tests/test_saludo.py`
  y `src/suma.py` + `tests/test_suma.py`.
- Modo `semiautonomo`, `concurrencia_maxima_fases` 2, límite global 2, `max_repairs` 0.
- Supervisor e implementador: Codex `gpt-6-luna` en `low`. Auditor: Claude `sonnet` en `low`.

## Resultados

| Caso | Resultado |
|---|---|
| Dos fases a la vez | Pasa: 2 en curso, 2 worktrees y ramas propias; ambas VERIFIED en 39,6 s (cada corrida ~36 s, solapadas). El checkout principal siguió en la base y limpio. |
| Integración | Pasa: `integracion_confirmar` sin `base_commit` dejó dos fusiones `--no-ff`, una tras otra (~0,5 s cada una), y borró las ramas. El MCP atiende estas llamadas en serie; las simultáneas se prueban con ejecutores falsos. |
| Conflicto | Pasa: con la base movida sobre `src/saludo.py`, se rechazó con `CONFLICTO_INTEGRACION`, sin `MERGE_HEAD` ni cambios; la otra fase se integró y la rama en conflicto se conservó. |
| Cancelación | Pasa: `fase_cancelar` a los ~5 s quitó solo ese worktree en menos de 1 s; la vecina terminó VERIFIED y se integró. |
| Limpieza | Sin procesos de fase, worktrees ni ramas sobrantes (salvo la rama en conflicto, a propósito). |

## Fallos encontrados y corregidos

1. El MCP fijaba el límite global en 1: por MCP nunca había dos fases a la vez.
2. `integracion_confirmar` exigía `base_commit`, así que no podía integrar ramas de fase; el estado
   tampoco mostraba `rama_fase`, `commit_fase` ni `integrada_en`.
3. No había cómo cancelar una sola fase por MCP (nueva herramienta `fase_cancelar`).
4. El MCP ignoraba el ajuste guardado del llavero de Claude: el auditor fallaba con
   «OAuth session expired».
5. El auditor devolvía `AUDITOR_EXIT_NONZERO: 1:` vacío (Claude informa en stdout); ahora da
   `CLAUDE_AUTH_FAILED` o el detalle.
6. La integración retenía el candado del almacén durante el merge y las demás operaciones solo
   esperaban 400 ms: una fase que terminara entonces podía perder su resultado. Ahora el candado se
   toma por operación y se espera hasta 5 s. (Hallado leyendo el código; no se reprodujo.)
7. El conflicto de integración no decía qué archivos chocaban.
8. Tras integrar, una fase cancelada o fallida conservaba la base vieja y su reintento en serie habría
   fallado. (Hallado leyendo el código.)

Pruebas de regresión con ejecutores falsos: 1, 2 y 3 (`mcp_corre_fases_a_la_vez_cancela_una_e_integra_la_otra`),
4, 5, 6 (candado), 7 y 8, una cada una.

## Cambio de configuración local

Con autorización del operador se activó de forma permanente «Permitir que Claude use el llavero de
macOS» en la carpeta de datos de la app de esta Mac (`permitir_llavero_claude.json`). El valor por
defecto del código sigue apagado.

## Pendiente (sin cambiar)

- En una corrida el implementador terminó sin cambios (`IMPLEMENTER_NO_CHANGES`): usó `rtk python` (por
  `~/.codex/RTK.md`), esta Mac solo tiene `python3` y el error de `rtk` no dice qué programa falta. `rtk` sí
  funciona dentro del sandbox. Se añadió al `RTK.md` del operador qué hacer ante ese error; no se repitió
  una corrida real para confirmarlo.
- El motivo de una fase bloqueada en el estado es `BLOCKED:<hash>`, no la causa; hay que leer
  `fase_resultado`.
- La salida de un conflicto (`reejecutar_fase` en el motor, `fase_reejecutar` en el MCP, añadida después)
  se probó solo con ejecutores falsos. Descarta el trabajo de la rama, exige confirmación y gasta un
  intento; la UI aún no tiene botón.
- Una fase que estaba en curso durante una integración y luego falla o se cancela conserva la base vieja.
- El MCP no ejecuta la recuperación y reconciliación al arrancar (la app sí).
- `cuatro_fases_corren_a_la_vez` falló una vez de unas cinco, con carga alta: su punto de encuentro
  tiene un tope de 8 s.
- Solo se probó en macOS; `agy` y los botones de la UI no se probaron.

## Verificación

`fiber-rs`: `cargo clippy --all-targets -- -D warnings` sin avisos y
`cargo test --no-fail-fast -- --skip captura` en verde. `src-tauri`: `cargo test --lib`, 48 aprobadas.
