# Paquete para Fable 5.2 — Motor ORCHESTOR, partes 1, 3 y 4 (la parte 2 ya fue analizada)

**Objetivo global:** ahorrar contexto y tokens por llamada. **Pedido del usuario:** analizar las 4 partes ANTES de implementar nada. Tras estas tres, entrega un plan único y ordenado (qué cambiar, orden, riesgos, qué exige subir versión de esquema). Código en `orchestor/` (rutas relativas). Lo que sigue son hallazgos míos de lectura parcial (grep y cabeceras), no verdades: valídalos.

Datos medidos (prueba `.sp`, 17 corridas `codex exec`): entrada 67 k–406 k tokens/corrida, ~89 % en caché; salida 0,6–3,7 k; el costo lo dominan el contexto del agente y los reintentos (cada reintento repite todo el contexto en una conversación nueva).
Hallazgos confirmados de la parte 2 (para cruzar): el agente debe emitir campos derivables (hashes, ids); el tope de 64 KB de stdout mata corridas pagadas; el recibo se pierde si la propuesta se rechaza; el adaptador `claude` falla sin `--verbose`; los presupuestos son solo bytes/tiempo.

## Parte 1 — Planificación (`src/director.mjs` 70 l., `generative-director.mjs` 59, `contracts.mjs` 84, `dag.mjs` 21)
- `director.mjs` es **offline**: convierte una plantilla Markdown en un plan, sin LLM (límite 96 KB de especificación).
- La planificación con modelo está **desactivada**: `requestProviderPlanning()` siempre lanza `INFERENCE_DISABLED`; `generateOfflineFixture` usa un fixture. Solo existe `buildProviderPlanningInvocation`, que ya está bien pensado: prompt corto fijo + datos JSON como «no confiables», `--ephemeral`, `--output-schema`, `--sandbox read-only`, y para `claude` `--max-budget-usd 1`, `--no-session-persistence`, `--json-schema`.
- **El plan es la palanca**: `contracts.mjs` fija los campos de tarea (`id, owner, write_scope, depends_on, acceptance_criteria, provider, verification_commands`) y rechaza cualquier otro. Hoy una tarea no puede declarar qué archivos leer, un nivel de dificultad ni un tope de turnos/tokens. Añadirlos exige subir la versión del esquema (`orchestor.plan/v2`) y cambia `planHash`.
- Presupuesto `{timeout_ms, context_bytes, output_bytes}`: tope de 1 MB de contexto por tarea; en bytes, no en tokens.
- Preguntas: ¿qué campos añadir al plan (archivos a leer, dificultad, `max_turns`, `max_tokens`) y cómo migrar sin romper planes firmados? ¿Merece la pena planificar con modelo (costo) o seguir con plantillas offline?

## Parte 3 — Ejecución y reintentos (`src/executor.mjs` 45, `execution-coordinator.mjs` 55, `m0-dag-scheduler.mjs` 131, `m1-c4-one-shot-launcher.mjs` 69, `trusted-runner.mjs` 106, `state-store.mjs` 29)
- **Dos flujos paralelos**: (a) M0: `ExecutionCoordinator` + `m0-dag-scheduler` (`dispatcher.dispatch`, `runner`); (b) M05: `executor` + `provider-bridge` + `state-store` (SQLite).
- **Scheduler M0**: secuencial (`nextReady`), `retries` entero 0–10 **por tarea, sin tope de costo**, reintento ciego: tras fallar vuelve a `PENDING` y se re-despacha con `{task, execution_id, attempt, approval, journal}`; **no se pasa el error previo ni resumen del intento anterior**. No distingue fallos baratos de caros. Nota del código: un error de journal no se reintenta porque repetiría un efecto lateral.
- **Flujo M05**: `state-store.authorizeProvider` consulta `SELECT 1 FROM attempts WHERE task_id=? OR attempt_id=?` (parece rechazar un segundo intento de la misma tarea; verifícalo): ahí «reintentar» probablemente exige otra tarea o está sin implementar.
- Tras cada intento corren `verification_commands` con `timeout_ms` del presupuesto; solo se guardan bytes y resultado, no la salida.
- El prompt no se construye aquí (llega de fuera: `invokeAuthorized({prompt})`): ¿quién lo arma y con qué?
- Preguntas: ¿tope acumulado por tarea (intentos y costo) antes de autorizar otro intento? ¿cómo pasar al reintento solo un resumen truncado del fallo (en vez de repetir todo)? ¿reutilizar sesión (`resume`) frente a conversación nueva? ¿unificar los dos flujos? ¿paralelismo seguro?

## Parte 4 — Aislamiento y auditoría (`src/git-worktrees.mjs` 81, `safe-git.mjs` 201, `isolation.mjs` 7, `scope-audit.mjs` 160)
- **No llaman al modelo**; no cuestan tokens por sí mismos. Pero son la fuente de la información que podría volver al agente.
- `scope-audit.auditWorktreeScope` ya produce el inventario de cambios con `sha256` y códigos de violación estructurados (`GIT_METADATA`, `UNEXPECTED_SYMLINK`, …): es la base para **derivar la propuesta desde el diff real** (hallazgo principal de la parte 2) y para un **resumen de fallo corto y estructurado** en el reintento.
- `safe-git` (lista blanca de subcomandos, binario fijo, entorno limpio) y `isolation.verifyRuntimeIsolation` (7 líneas; `wrap` del comando) son seguridad pura; el sandbox no añade tokens.
- Preguntas: ¿qué parte del resultado de auditoría conviene reenviar al agente y con qué tope? ¿qué se pierde en seguridad si la propuesta se deriva del diff (se aceptarían archivos modificados «sin querer» dentro del alcance)? ¿cómo guardar la salida de verificación truncada sin romper hashes?

## Límites
No leí a fondo `scope-audit.mjs`, `safe-git.mjs`, `trusted-runner.mjs`, `m1-c4-one-shot-launcher.mjs` ni `state-store.mjs` completos (líneas muy largas). El motor Rust (`fiber/`) no está en este worktree. No ejecuté nada.

## Entregable pedido a Fable
Plan consolidado de las 4 partes: lista priorizada de cambios (impacto en tokens frente a esfuerzo y riesgo de seguridad), dependencias entre ellos, qué requiere versión nueva de esquema, y qué medir antes y después (usando el uso de tokens en el recibo).
