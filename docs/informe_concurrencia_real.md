# Informe: concurrencia real de fases del mismo proyecto

Fecha: 2026-11-25 · Rama: `claude/concurrencia-real-1ccaab` · Sin push ni fusión.

Reemplaza el «límite funcional que permanece» de `informe_logica_paralelo-cuentas.md`.

## Qué se hizo

1. **Rama y worktree por fase** (`fiber-rs/src/fases_git.rs`). Cada fase concurrente se
   ejecuta en `castor/fase/<run_id>` con su worktree en `<data>/fases-worktrees/<run_id>`,
   creado desde el `base_commit` vigente del manifiesto. El agente recibe el manifiesto con
   `project.repo` apuntando al worktree; el checkout del usuario no se toca. Un metadato en
   `<data>/fases-meta/<run_id>.json` permite limpiar o reconciliar. Al verificarse, el
   resultado se confirma en la rama, se quita el worktree y la rama espera la integración. Si la
   fase falla o se cancela, se borran su worktree y su rama.
2. **Scheduler** (`fiber-rs/src/autonomia/concurrente.rs`). `paso_objetivo` lanza hilos de
   fase hasta `min(concurrencia_maxima_fases, límite global)` y devuelve cuando todas
   terminan; al liberarse una plaza lanza la siguiente. Solo corre junto con otra la tarea que
   no tiene dependencia transitiva con las que están en curso y cuyo `write_scope` es disjunto
   (incluye prefijos de directorio): `fase_concurrencia::concurrentes`. Tareas de otro proyecto
   no chocan. Solo el hilo del despacho toca el almacén; los hilos devuelven su evidencia por un
   canal. `MisionesActivas::reservar_fase` admite varias fases del mismo proyecto (las reservas
   exclusivas antiguas siguen impidiendo mezclarse con ellas).
3. **Integración serializada** (`fiber-rs/src/fases_integracion.rs`). `confirmar_integracion`
   con `{id, tarea}` (sin `base_commit`) sobre una fase verificada con rama integra esa rama con
   `merge --no-ff` en la rama actual del repositorio. Un cerrojo global impide dos integraciones
   a la vez. Exige repo limpio, rama (no HEAD desacoplado) y que la rama no cambiara tras
   verificarse. Si la base se movió y hay conflicto, el merge se aborta sin dejar rastro y la
   tarea conserva su rama con motivo `CONFLICTO_INTEGRACION`. Tras integrar, los manifiestos de
   tareas que no empezaron pasan a la nueva base y se revalidan (si uno deja de ser válido queda
   en espera de aprobación), y las dependientes cuyas dependencias están todas integradas
   reciben `base_integrada` y quedan pendientes. Con `base_commit` el flujo de antes no cambia.
4. **Cancelación y reconciliación**. `MisionesActivas::cancelar(run_id)` ya señalaba el token
   de una fase; el despacho, al terminar el agente, elimina solo ese worktree y deja la tarea en
   espera de aprobación («Fase cancelada por el operador»). La acción Tauri
   `objetivos('cancelar_fase', { id, tarea })` hace esto desde la UI. Al iniciar (app y
   `trabajador::iniciar`), tras `recuperar`, `fases_reconciliar::reconciliar`: confirma en su
   rama el worktree de un resultado verificado cuyo proceso murió antes del commit, elimina
   worktrees y ramas de intentos fallidos, huérfanos o ya integrados, y borra carpetas sin
   metadato. Es idempotente.

## Cómo activarla

Política del objetivo `concurrencia_maxima_fases` entre 2 y 4 y límite global local
(`concurrencia_fases.json`) también mayor que 1. Modo `semiautonomo` o `autonomo_controlado`.
Con límite efectivo 1 (política 1, límite global 1 o modo supervisado) se usa el código de
despacho de siempre, sin ramas ni worktrees: las pruebas existentes no se modificaron.
Requiere que `project.repo` sea un repositorio Git y que `base_commit` exista en él.

Flujo: `continuar` → las fases independientes corren a la vez y quedan `verificada` con
`rama_fase` → el operador llama `confirmar_integracion { id, tarea }` fase por fase.
`listar` expone `rama_fase`, `commit_fase` e `integrada_en` por tarea.

## Límites conocidos

- El despacho concurrente corre al llamar `paso_objetivo` (acción `continuar`/aprobar). El
  bucle general `paso` sin objetivo sigue siendo serial. No hay lanzamiento de fases nuevas
  mientras el operador integra: el lote termina y se vuelve a pulsar continuar.
- Solo hay concurrencia dentro de un mismo objetivo; si otro objetivo tiene tareas en curso en el
  mismo proyecto, no se comparte (no se conocen sus alcances).
- Una fase fallida o cancelada descarta su trabajo parcial (sin checkpoint `Parcial`).
- La integración es un merge real en la rama actual del usuario; la UI aún no tiene botón
  de integrar por fase ni de cancelar por fase (existen las acciones).
- El cerrojo de integración es de proceso (un solo proceso por carpeta de datos), no de archivo.
- Los agentes reales no se probaron: solo ejecutores falsos con repositorios Git reales.

## Verificación

- `fiber-rs`: `cargo clippy --all-targets -- -D warnings` sin avisos; `cargo test
  --no-fail-fast -- --skip captura` todo en verde, con 12 pruebas nuevas en
  `tests/fases_concurrentes/` (2 y 4 fases a la vez con punto de encuentro, límites de política y
  global, solape de alcances y dependencias, fase fallida, cancelación que conserva el worktree
  vecino, integración con base movida, conflicto, dos integraciones simultáneas, repo sucio,
  recuperación y reconciliación).
- `src-tauri`: `cargo test --lib` 48 aprobadas (una nueva de `cancelar_fase`).
- `bun install --frozen-lockfile`, `bun test` (258), `bun run check` (0 errores) y `bun run lineas` OK.
