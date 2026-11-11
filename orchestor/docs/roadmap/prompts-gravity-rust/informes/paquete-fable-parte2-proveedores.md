# Paquete para Fable 5.2 — Motor ORCHESTOR, parte 2/4: proveedores y llamadas al modelo

**Objetivo:** encontrar cómo ahorrar contexto y tokens por llamada. Analiza solo esta parte; las otras 3 (planificación, ejecución/reintentos, aislamiento/auditoría) vienen después.
**Código** (en `orchestor/`): `src/providers.mjs` (71 líneas), `src/provider-bridge.mjs` (80), `src/broker.mjs` (27), `server/agy-provider.mjs` (176, sandbox de `agy`, no llama a Codex/Claude).

## Datos medidos (prueba real, gpt-6-sol vía `codex exec`, 17 corridas)
- Entrada por corrida: 67 k–406 k tokens, ~89 % en caché. Sin caché: ~11 k (prosa/JSON) y ~29 k (`.sp`, por reintentos). Salida: 0,6 k–3,7 k.
- El costo lo dominan el contexto fijo del agente y los reintentos (cada reintento = conversación nueva, repite todo el contexto). Un formato de salida más corto ahorró ~300 tokens (US$0,003): irrelevante.
- Conclusión previa: `.sp` no ahorra; el ahorro hay que buscarlo en el motor.

## Lo que ya vi en el código (hipótesis para que valides, no verdades)
1. **Una llamada = un proceso nuevo y un prompt monolítico.** `executeProvider` lanza `codex exec --json --sandbox workspace-write --model M <prompt>` o `claude -p <prompt> --output-format stream-json`. No hay sesión reutilizable ni separación explícita entre prefijo estable (reglas, contrato, plan) y parte variable (tarea, error del intento previo). Para aprovechar la caché, lo estable debe ir primero y byte a byte idéntico entre llamadas.
2. **El agente debe emitir campos que el motor ya conoce.** `validateProposal` exige un JSON con 9 campos: `schema, plan_sha, task_id, attempt_id, provider, model, base_sha, files, execution_receipt`; y por archivo un `sha256`. Los LLM calculan mal hashes: es una fuente probable de rechazos y reintentos. `auditWorktreeScope` ya calcula la lista de cambios con sha256 desde el worktree, y `invokeAuthorized` sobrescribe `execution_receipt` después. ¿Se puede pedir al agente solo «hecho» (o nada) y que el motor construya la propuesta desde el diff real?
3. **Presupuestos en bytes, no en tokens ni turnos.** `budget = {context_bytes, output_bytes, timeout_ms}`. No hay tope de turnos, de tokens ni de costo (`claude -p` admite `--max-turns`; Codex no lo expone igual).
4. **El recibo no registra uso de tokens.** `receipt` guarda bytes y exit code; los eventos JSONL traen `input_tokens`, `cached_input_tokens`, `output_tokens` (mi `sp/prueba/ejecutar.js: usoEventos` los suma). Sin esto el motor no puede medir ahorros ni cortar por costo.
5. **Se parsea solo el último evento útil** de un stream que se pide completo (`--json`/`stream-json`); la salida llega a 64 KB. Posible ruido, no costo de tokens.
6. **Sin caché explícita ni modelo por tarea más barato:** `task.provider.model` es fijo por tarea; no hay enrutado por dificultad.

## Preguntas para Fable
- ¿Qué parte del prompt de `invokeAuthorized` es estable y cuál variable? Propón el orden y el formato para maximizar aciertos de caché.
- ¿Conviene quitar del contrato del agente los campos derivables (punto 2)? ¿Qué se pierde en seguridad (el contrato valida binding plan/attempt/base_sha)?
- ¿Qué presupuestos de turnos/tokens/costo añadirías al `budget` y dónde se aplican con cada adaptador (`codex`, `claude`)?
- ¿Qué campos de uso guardar en `receipt` sin romper la integridad (`canonicalJson`, hashes)?
- ¿Cuándo usar un modelo más barato por tarea y cómo decidirlo sin un LLM extra?

## Límites
No leí el código completo de `agy-provider.mjs` ni cómo llega `prompt` a `invokeAuthorized` (lo arma el llamador: partes 1 y 3). El motor Rust (`fiber/`) no está en este worktree.
