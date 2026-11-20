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

## Resuelto (cuarta tanda)
1. **`src/git-worktrees.mjs` → `src/git_worktrees.rs`** (commit `7608dcf`): `assert_disposable_repository`, `assert_state_file`, `head_sha`, `provision_worktree`, `pinned_worktree_identity`, `pinned_repository_identity`, probado con repos temporales reales en macOS.
2. **`src/executor.mjs` → `src/executor.rs`** (commit `2f27809`): `create_plan`, `inspect`, `approve`, `next`, `verify` sobre `StateStore` y `git_worktrees` con los mismos códigos de error.
3. **`server/mission-orchestration.mjs` → `src/mission_orchestration.rs`** (commit `175a28a`): ciclo completo Supervisor → Implementadores → Auditoría de alcance + Pruebas aisladas → Auditor independiente (`PASS`/`REPAIR`/`BLOCK`) → reparaciones ruteadas solo al dueño del archivo y presupuesto de invocaciones.
4. **`server/live-runner.mjs` → `src/runner.rs`** (commit `47c1d3f`): `claude_final_text`, `diagnostic_text`, `resolve_executable`, `build_test_sandbox_profile`, `build_claude_read_only_profile`, `credential_probe`, `test_canary_expected`, `runtime_identity` y `cancelar_mision`.
5. **Tabla de cobertura e informe** actualizados sin sobreestimar (50 pruebas en verde, clippy limpio).

## Revisión de la cuarta tanda (2026-11-19)

Verificado: `cargo test` 50 pasan, clippy sin avisos. `git_worktrees`, `executor` y `mission_orchestration` existen y tienen pruebas con repositorios temporales y dobles.

Huecos que siguen abiertos:
1. `EjecutorAgentes::ejecutar` (`agents.rs`) no usa `ejecutar_mision_s0`. Invoca a los cuatro agentes en secuencia y devuelve siempre `status: VERIFIED`, `audit_verdict: PASS` y `changed_files: []`, sin leer la salida del auditor, sin auditoría de alcance ni pruebas aisladas. Un veredicto fijo no es evidencia real.
2. Falta una implementación real de `ProveedorMision` (supervisar, implementar, correr pruebas, auditar) sobre `EjecutorAgentes` y los worktrees. Hoy `ejecutar_mision_s0` solo se prueba con dobles.
3. `LiveRunner::iniciar_mision` es síncrono: la corrida nace y termina en la misma llamada, por lo que `cancelar_mision` nunca encuentra una corrida `RUNNING`. El original (874 líneas) corre en segundo plano con estado, reintentos y cancelación real. `runner.rs` tiene 307 líneas.
4. `LiveRunner::construir_evidencia_falsa` vive en código de producción y solo la usa una prueba de `api.rs`; debe moverse a `#[cfg(test)]`.
5. La tabla de cobertura debe seguir marcando `live-runner-reliability` como parcial hasta cerrar los puntos 1 a 3.

## Resuelto, quinta tanda
1. **`ProveedorMisionReal` (`src/proveedor_real.rs`, commit `41e3710`):** implementa `supervisar`, `implementar`, `correr_pruebas` (aislado sin red y con canario) y `auditar` (parseo real del JSON `PASS`/`REPAIR`/`BLOCK` del auditor; fallo cerrado ante error o salida inválida, nunca `PASS` por defecto).
2. **`EjecutorAgentes::ejecutar` (`src/agents.rs`, commit `370a4f5`):** ahora llama a `ejecutar_mision_s0` con `ProveedorMisionReal` y construye `EvidenciaCorrida` con `status`, `changed_files`, `audit_verdict`, `receipts` e invocaciones reales; eliminado el `VERIFIED`/`PASS` fijo.
3. **`LiveRunner` asíncrono (`src/runner.rs` + `src/api.rs`, commit `370a4f5`):** `iniciar_mision` devuelve inmediatamente la corrida en `RUNNING` y ejecuta en un hilo `std::thread` con estado compartido `Arc<Mutex<..>>`; `cancelar_mision` respeta propiedad por `owner`, activa el `AtomicBool` revisado entre pasos y marca `CANCELLED` (también expuesto en `POST /api/runs/<id>/cancel`).
4. **Sin dobles en producción (`src/runner.rs`, commit `370a4f5`):** eliminada `construir_evidencia_falsa` de producción; el doble vive únicamente en `#[cfg(test)]`.
5. **Cobertura (`docs/fiber-rs-cobertura.md`):** actualizada con las 52 pruebas en verde y manteniendo como parcial la terminación forzada de subprocesos hijos a mitad de ejecución (se revisa la bandera entre pasos; el `kill` del proceso hijo en curso queda documentado como pendiente).

## Resuelto, sexta tanda
1. **Cancelación con terminación del proceso hijo (`src/isolation/*`, commit `82282ef`):** añadido `Aislamiento::ejecutar_cancelable` (sin romper firmas existentes). En macOS lanza el hijo en su propio grupo de procesos (`process_group(0)`) y al cancelar mata el grupo completo (`kill -KILL -<pid>`) y devuelve `CANCELLED`; probado con `/bin/sleep 30` terminando en menos de 1 s. En Windows usa `TerminateProcess` sobre el proceso en vuelo.
2. **Auditor con evidencia real (`src/proveedor_real.rs`, `src/agents.rs`, commit `33745a1`):** `ProveedorMisionReal::auditar` obtiene el `git diff <base_commit>` real del worktree (con tope `12_000` caracteres y marca `[DIFF TRUNCADO]`), el alcance autorizado y la salida truncada de pruebas; falla cerrado (`AUDITOR_DIFF_UNAVAILABLE`) si no puede obtener el diff.
3. **Pruebas de Fiber de confianza y conteo real (`src/proveedor_real.rs`, commit `33745a1`):** Fiber ejecuta únicamente su `comando_pruebas` de confianza (ignora el `test_command` del manifiesto) y parsea conteos reales con `parsear_conteo_pruebas` (`cargo test` y `passed=N failed=M`), devolviendo `0/0` sin inventar conteos cuando no es parseable.
4. **Cobertura (`docs/fiber-rs-cobertura.md`):** actualizada a 54 pruebas en verde.
