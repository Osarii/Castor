# Revisión del port de Fiber a Rust (2026-11-19)

Rama `fiber-rust`. Revisión de solo lectura del Rust contra el Node original. Verificado: `cargo test` 43/43, clippy limpio, `cargo check` compila en Windows.

## Lo que sí está
Contratos, DAG, auditoría de alcance, git seguro, manifiestos S0, evidencia, trait de aislamiento (macOS y Windows), seguridad loopback, API HTTP + SSE por canal, trusted-runner, bridge-inbox, fiber-castor, directores, provider-usage, experiment-replay, stores, chat, broker, state-store (JSON atómico) y coordinador.

## Huecos reales (la tabla de cobertura los marca como «Portado» o ni los menciona)
1. **`src/git-worktrees.mjs` no está portado.** Faltan `assertDisposableRepository`, `assertStateFile`, `provisionWorktree` y las identidades fijadas (`pinnedWorktreeIdentity`, `pinnedRepositoryIdentity`). Sin esto no se crean los worktrees por agente ni se valida que el repo sea desechable. Solo hay restos de «pinned» dentro de `state_store.rs`.
2. **`src/executor.mjs` (`createPlan`, `inspect`, `approve`, `next`, `verify`) no tiene equivalente directo.** Solo existen `approve` en `state_store.rs` y en `execution_coordinator.rs`.
3. **`server/live-runner.mjs` (874 líneas) está portado en unas 170.** `runner.rs` solo envuelve un `EjecutorMision` y guarda evidencia. Faltan: `claudeFinalText`, `diagnosticText`, `resolveExecutable`, `buildTestSandboxProfile`, `credentialProbe`, `testCanaryExpected`, `runtimeIdentity`, `buildClaudeReadOnlyProfile` y toda la clase `LiveRunner` real (ciclo supervisor → implementadores → auditor → reparaciones).
4. **`server/mission-orchestration.mjs` (371 líneas) vs `mission.rs` (181):** solo manifiesto, preflight y presupuesto; falta la orquestación. Su prueba tiene 1.083 líneas y el Rust no la iguala.
5. Por tanto las filas `live-runner-api` y `live-runner-reliability` de la tabla de cobertura sobreestiman: lo probado es la API y el ejecutor con dobles, no el ciclo real de una misión.

## Qué sigue
- Cuarta tanda: portar (1), (2), (3) y (4) con sus pruebas, y corregir la tabla de cobertura. Es el núcleo; sin él Fiber en Rust no puede ejecutar una misión real.
- Después, integrar en `prototipo/src-tauri` y probar en la PC con los agentes reales (ya validado el aislamiento por separado).
