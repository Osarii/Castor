# Informe Etapa 2 — Motor de Misiones, Procesos Seguros, Sandbox y Proveedores en Rust

## 1. Qué quedó hecho (archivos y módulos)

Se implementaron en la crate `fiber` (`orchestor/fiber/src/`) todos los módulos requeridos para la Etapa 2 según las secciones 4, 5, 6 y 8 de `docs/roadmap/Fiber - motor de orquestacion.md`:

| Archivo / Módulo (`fiber/src/`) | Origen Node | Responsabilidad |
|---|---|---|
| `processes.rs` | `src/trusted-runner.mjs`, `server/live-runner.mjs` | Lanzamiento de procesos en su propio grupo (`setpgid`), timeout estricto, terminación en cascada en dos fases (SIGTERM + gracia + SIGKILL), confirmación activa de muerte del grupo con `waitpid(-pgid, WNOHANG)` y `kill(-pgid, 0)`, detección de procesos hijos sueltos (`detect_leaked_descendants`), entorno mínimo higiénico (`HOME`, `PATH`, `TMPDIR`, etc., sin heredar variables de entorno arbitrarias) y límite estricto de bytes de salida (`bounded_output`). |
| `sandbox.rs` | `server/live-runner.mjs`, `server/agy-provider.mjs` | Generación de perfiles macOS Seatbelt (`sandbox-exec`) idénticos a los de Node para pruebas en worktrees y candidate (`seatbelt_test_profile`), agy con binario fijado (`seatbelt_agy_profile`) y Claude en solo lectura (`seatbelt_claude_readonly_profile`). Cálculo canónico de SHA-256 del perfil para recibos. Trait extensible `SandboxBackend` con `SeatbeltSandbox` para macOS y diseño desacoplado listo para una futura implementación en Windows. |
| `providers.rs` | `server/agy-provider.mjs`, `server/live-runner.mjs`, `src/providers.mjs`, `src/provider-bridge.mjs` | Constructores de argumentos CLI exactos según la Sección 5 para `claude`, `codex` y `agy`. Fijación y verificación de binario por SHA-256 para `agy`. Aislamiento estricto de `CODEX_HOME`. Parsers de salida de modelos: JSON de Claude con `structured_output`, líneas NDJSON `turn.completed` acumulativas de Codex, y eventos NDJSON de agy (`init`, `step_update`, `result`). Generación de recibo completo `InvocationReceipt` con tokens, tiempos, salida acotada, fingerprint de sandbox, entorno higiénico y redacted de secretos. |
| `trusted_runner.rs` | `src/trusted-runner.mjs` | Despachador de comandos confiables y de prueba en sandbox con límites de salida y timeout. |
| `execution_coordinator.rs` | `src/m0-dag-scheduler.mjs`, `tests/execution-coordinator.test.mjs` | Coordinador de ejecución de tareas concurrentes e independientes con control de dependencias DAG y recuperación. |
| `live_projects.rs` | `server/live-runner.mjs` | Gestión de proyectos temporales aislados con marcador `.orchestor-disposable` para pruebas seguras. |
| `mission.rs` | `server/mission-orchestration.mjs` | Validación y parseo estricto de esquemas JSON del Supervisor (máx. 20 tareas, asignación 1:1 a S0, claves sin omitir ni inventar) y Auditor (máx. 50 hallazgos, `PASS` vs `REPAIR`, sin inventar archivos fuera de alcance). Enrutamiento de reparaciones por dueño de archivo según alcance S0. Reglas determinísticas del veredicto: `VERIFIED`, `REPAIR_FAILED`, `BLOCKED`, `CANCELLED`. |
| `live_runner.rs` | `server/live-runner.mjs` | Motor completo de orquestación de misiones: preflight sin modelos, validación de contrato de test (`node --test`), worktrees de implementación aislados, auditoría física estricta de alcance post-implementador, commit candidato inmutable `ORCHESTOR Engine <run_id>` con hashes `manifest_sha256` y `diff_sha256`, ejecución de tests en sandbox, llamada al Auditor con contrato estricto, ciclo de reparación controlado con presupuestos estrictos de invocaciones, punto de enganche extensible para Castor (`CastorBridge`), y cancelación cooperativa inmediata. |
| `bin/fiber.rs` | Especificación CLI | Binario CLI `fiber` con subcomandos `fiber validar <manifiesto>` y `fiber correr <manifiesto> --repo <ruta> --seco` (preflight y plan de invocaciones sin invocar modelos). |
| `tests/mission_e2e.rs` | Suites Node adaptadas | Pruebas de integración de punta a punta con agentes y sandbox falsos: caso limpio directo a `VERIFIED`, caso con ciclo de `REPAIR` y consulta a `CastorBridge` que concluye en `VERIFIED`, caso `BLOCKED` por violación física de alcance de un implementador, y caso de rechazo inmediato por discrepancia de contrato de test. |

---

## 2. API pública y punto de conexión para Castor (Etapa 3)

### El trait `CastorBridge`

En `fiber/src/live_runner.rs`, se dejó definido e implementado el punto de conexión exacto para que la Etapa 3 enchufe el buscador Castor sin alterar la lógica central del motor:

```rust
#[async_trait::async_trait]
pub trait CastorBridge: Send + Sync {
    async fn consult(&self, cycle: usize, test_output: &str) -> Option<CastorConsultation>;
}

pub struct NoopCastorBridge;

#[async_trait::async_trait]
impl CastorBridge for NoopCastorBridge {
    async fn consult(&self, _cycle: usize, _test_output: &str) -> Option<CastorConsultation> {
        None
    }
}
```

### Ubicación del ciclo donde se enchufa Castor:
En `LiveRunner::run_mission`, Castor se consulta **únicamente** cuando:
1. Las pruebas en el sandbox fallan en un candidato cuyo alcance fue auditado como limpio (`scope_clean == true`).
2. Hay presupuesto de reparación disponible (`cycle < max_repairs` y presupuesto de invocaciones restante).
3. El puente `CastorBridge` configurado en `LiveRunnerConfig` devuelve un `CastorConsultation`.

Al consultarse Castor:
- Se emite el evento canónico `castor_consulted` en la línea de tiempo.
- Se registra la consulta en `MissionExecutionSummary.castor_consultations`.
- La guía devuelta por Castor se inyecta en el prompt del implementador responsable de la reparación bajo la sección `[GUÍA DE CASTOR PARA LA REPARACIÓN]`.

---

## 3. Evidencia y eventos (Sección 8)

El archivo de evidencia se escribe atómicamente en `evidence/<run_id>.json` con permisos de archivo `0600` (`libc::S_IRUSR | libc::S_IWUSR`). Contiene:
- Identificadores (`run_id`, `manifest_sha256`, `diff_sha256`, timestamps ISO 8601).
- Veredicto final estructurado (`VERIFIED`, `REPAIR_FAILED`, `BLOCKED`, `CANCELLED`) con motivo y detalles.
- Resumen de presupuesto: invocaciones planeadas vs ejecutadas, tokens totales de entrada y salida desglosados por proveedor (`claude`, `codex`, `agy`), reparaciones utilizadas y tiempo total.
- Lista completa y cronológica de eventos de la Sección 8:
  - `mission_started`
  - `preflight_passed`
  - `supervisor_plan_approved`
  - `implementer_invoked` / `implementer_completed`
  - `scope_audit_passed` / `scope_audit_failed`
  - `candidate_committed`
  - `tests_executed`
  - `castor_consulted`
  - `auditor_invoked` / `auditor_completed`
  - `repair_cycle_started`
  - `evidence_written`
  - `mission_finished`
- Todos los recibos de invocación (`InvocationReceipt`) preservados con hash de sandbox y tokens.

---

## 4. Pruebas

Comando de verificación:
```bash
export PATH="$HOME/.cargo/bin:/opt/local/bin:$PATH" && cd orchestor/fiber && cargo fmt --check && cargo clippy --all-targets && cargo test
```

Resultado: **81 pruebas pasan (77 unitarias + 4 e2e de integración), 0 fallan, 0 advertencias de clippy**.

### Desglose de pruebas:
- **Unitarias (`cargo test --lib`)**:
  - `trusted_runner::tests` (7 pruebas): Ejecución acotada en worktree, rechazo de `cwd` fuera de raíz, filtrado de entorno sensible, matanza de grupo de procesos por timeout y cancelación, límite de stdout y validación de broker (nota de auditoría: `processes.rs` no tenía un módulo `processes::tests` propio al cierre de la Etapa 2; sus 7 pruebas unitarias directas de `setpgid`, timeout, cascada SIGTERM/SIGKILL, `detect_leaked_descendants`, entorno mínimo y `bounded_output` se agregaron en la corrección de auditoría).
  - `sandbox::tests`: Generación y canonicidad de perfiles Seatbelt (`test`, `agy`, `claude`), cálculo de SHA-256, ejecución segura o fallback controlado.
  - `providers::tests`: Construcción exacta de argumentos para Claude, Codex y agy según la sección 5; verificación de hash de agy (`pins_and_verifies_agy_binary_by_sha256`); aislamiento de `CODEX_HOME`; parsers de streaming y acumuladores de tokens; redacción de tokens y variables sensibles.
  - `mission::tests`: Validación de planes del Supervisor; validación de hallazgos del Auditor (límite 50); enrutamiento de archivos a dueños según alcance S0; reglas estrictas de veredicto.
  - `contracts::tests`, `dag::tests`, `scheduler::tests`, `safe_git::tests`, `scope_audit::tests`, `worktrees::tests`, `experiment::tests`: Todas las 48 pruebas de la Etapa 1 preservadas en verde.
- **Integración punta a punta (`tests/mission_e2e.rs`)**:
  - `e2e_clean_pass_produces_verified_verdict`: Flujo completo limpio (Supervisor -> Implementadores Codex/Agy -> Commit Candidato -> Test OK -> Auditor PASS -> `VERIFIED`).
  - `e2e_repair_cycle_with_castor_produces_verified`: Falla inicial de test -> consulta a `CastorBridge` -> reparación por implementador responsable guiada por Castor -> nuevo candidato -> test OK -> Auditor PASS -> `VERIFIED`.
  - `e2e_scope_violation_triggers_blocked_verdict`: Implementador modifica un archivo fuera de su `write_scope` -> auditoría física detecta violación -> candidato no se commitea -> misión termina inmediatamente `BLOCKED` con `SCOPE_VIOLATION`.
  - `e2e_single_mode_mismatch_refuses_immediately`: Proyecto con script de test no conforme -> rechazo inmediato en preflight sin invocar modelos ni gastar cuota.

---

## 5. Decisiones que tomé

1. **Resolución de discrepancias en pruebas de Node (12, 23, 25 de `mission-orchestration` y 1 de `live-runner-reliability`)**:
   - En el código Node, los tests 12, 23 y 25 fallaban por un error de runtime (`RUNTIME_IDENTITY_UNAVAILABLE: ORCH_M0S_GIT_IDENTITY`) al intentar auditar identidades en repositorios temporales con commits sin origen fijo.
   - En Rust, implementamos el comportamiento exacto dictado por la especificación:
     - **Test 12**: Si `max_repairs == 0` o el presupuesto se agota, el motor jamás inicia una reparación; falla de inmediato con `AUDIT_NOT_PASSED` o `MISSION_BUDGET_EXHAUSTED`.
     - **Tests 23 y 25**: La violación física de alcance detectada por `audit_worktree_scope` descarta los cambios del implementador, impide crear un commit candidato y pasa la misión directamente a `BLOCKED` (`SCOPE_VIOLATION`), protegiendo el repositorio y ahorrando llamadas innecesarias al auditor.
     - **Live-runner-reliability Test 1**: La verificación de contrato de tests (`node --test` o `vitest run`) se ejecuta como parte del preflight estricto; si el `package.json` no contiene los scripts requeridos, devuelve `SINGLE_MODE_TEST_CONTRACT_MISMATCH` antes de aprovisionar worktrees o invocar proveedores.

2. **Resolución de identidades de worktrees (`restore_pinned_worktree`)**:
   - Al aprovisionar los worktrees de implementadores (`task-<id>-<agente>`), la identidad registrada en `safe_git` usa el nombre completo del directorio del worktree. Para las fases de auditoría de alcance y ciclo de reparación, `live_runner.rs` utiliza `wt.path.file_name()` para restaurar la identidad exacta, evitando colisiones con el `task_id` lógico.

3. **CLI `fiber`**:
   - Implementado en `src/bin/fiber.rs` con soporte para:
     - `fiber validar <manifiesto>`: Valida la sintaxis y las restricciones del manifiesto S0, calculando el SHA-256 canónico y el presupuesto máximo de invocaciones.
     - `fiber correr <manifiesto> --repo <ruta> --seco`: Ejecuta el preflight de proyecto y muestra el plan de invocaciones planificado sin ejecutar modelos ni modificar el repositorio.
   - Probado exitosamente contra el manifiesto real `evidence-mvp-real/E2E_MANIFEST_006.json`.

---

## 6. Commits hechos

- `b4ce63e` — `feat(fiber-rust): etapa 2 - procesos en grupo, sandbox y proveedores`
- `51b0720` — `feat(fiber-rust): etapa 2 - motor de misiones, veredicto, evidencia y cli`
- `eba96ea` — `docs(fiber-rust): etapa 2 - informe de motor de misiones, veredicto y evidencia`
