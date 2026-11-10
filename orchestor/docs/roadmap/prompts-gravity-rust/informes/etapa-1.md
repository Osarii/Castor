# Informe Etapa 1 — Crate `fiber` (base del motor de orquestación en Rust)

## 1. Qué quedó hecho (archivos y módulos)

Se creó la librería `orchestor/fiber/` (`edition = "2021"`, `Cargo.toml` propio sin workspace en `orchestor/`) y se agregó `fiber/target/` a `orchestor/.gitignore`.

| Módulo (`fiber/src/`) | Origen Node | Responsabilidad |
|---|---|---|
| `lib.rs` | — | Exportación de módulos y re-exportación de la API pública para Etapa 2 |
| `contracts.rs` | `src/contracts.mjs` + S0 | Hash canónico SHA-256, validación de planes (`validate_plan`), manifiesto S0 (`validate_s0_manifest`, `validate_s0_assignments`), presupuesto `1 + impl + 1 + max_repairs × (impl + 1)` con `max_repairs ≤ 2` |
| `dag.rs` | `src/dag.mjs` | Validación de aciclicidad (`validate_dag`) y tareas listas en orden determinístico (`next_ready`) |
| `scheduler.rs` | `src/m0-dag-scheduler.mjs` | Planificador determinístico (`DagScheduler`) con aprobaciones, recuperación en frío y despachador inyectable (`TaskDispatcher`) |
| `scope_audit.rs` | `src/scope-audit.mjs` | Auditoría física post-ejecución contra el árbol `HEAD` (`audit_worktree_scope`), detección de nuevos/modificados/borrados/symlinks/permisos/hardlinks, límites 50.000 entradas / 64 MiB archivo / 512 MiB total y fallo cerrado (`ORCH_M0S_SCOPE_UNVERIFIABLE`) |
| `safe_git.rs` | `src/safe-git.mjs` | Identidades fijadas (`capture_git_identity`, `verify_git_identity`, `SafeGitClient`), lista cerrada de subcomandos, `--git-dir`/`--work-tree` explícitos, `--no-replace-objects`, `--no-ext-diff --no-textconv`, entorno limpio, timeout y límite de salida |
| `worktrees.rs` | `src/git-worktrees.mjs` | Creación y limpieza segura de worktrees (`provision_worktree`, `provision_agent_worktree` con formato `task-<id>-<agente>`, `cleanup_worktree`, `cleanup_agent_worktree`) y persistencia de estado JSON sin symlinks |
| `experiment.rs` | `server/experiment-replay.mjs` | Parseo y aplicación cerrada de mutaciones (`prepend`, `replace_once`) y configuración por entorno (`experiment_from_env`) |

### API pública principal expuesta en `fiber` (para Etapa 2)

| Módulo | Tipos y funciones clave |
|---|---|
| `fiber::contracts` | `ContractError`, `Plan`, `PlanTask`, `S0Manifest`, `S0TaskAssignment`, `validate_plan`, `validate_s0_manifest`, `validate_s0_assignments`, `compute_budget_ceiling`, `canonical_hash`, `normalize_relative_path`, `scopes_overlap`, `path_within_scope` |
| `fiber::dag` | `DagTask`, `validate_dag`, `next_ready` |
| `fiber::scheduler` | `DagScheduler`, `SchedulerOptions`, `TaskDispatcher`, `DispatchInput`, `DispatchResult`, `AdvanceResult`, `SchedulerSnapshot`, `ApprovalInput` |
| `fiber::safe_git` | `SafeGitError`, `SafeGitErrorCode`, `GitIdentity`, `SafeGitClient`, `GitRunOptions`, `GitRunResult`, `capture_git_identity`, `verify_git_identity`, `resolve_git_binary`, `create_safe_git_client` |
| `fiber::scope_audit` | `ScopeAuditInput`, `ScopeAuditReport`, `ScopeViolation`, `ScopeViolationCode`, `audit_worktree_scope`, `assert_worktree_within_write_scope`, `path_matches_scope`, `path_matches_any_scope` |
| `fiber::worktrees` | `WorktreeError`, `ProvisionedWorktree`, `provision_worktree`, `provision_agent_worktree`, `cleanup_worktree`, `cleanup_agent_worktree`, `ensure_disposable_root`, `write_state_file`, `read_state_file` |
| `fiber::experiment` | `ExperimentError`, `MutationSpec`, `MutationOp`, `ExperimentConfig`, `parse_mutation`, `apply_mutation`, `experiment_from_env` |

## 2. Pruebas

Comando ejecutado:
```bash
export PATH="$HOME/.cargo/bin:/opt/local/bin:$PATH" && cd orchestor/fiber && cargo fmt --check && cargo clippy --all-targets && cargo test
```

Resultado: **48 pasan, 0 fallan, 0 ignoradas, 0 advertencias de clippy**.
```text
running 48 tests
test contracts::tests::... (8 ok, incluido E2E_MANIFEST_006.json real y variantes rotas)
test dag::tests::... (2 ok)
test scheduler::tests::... (13 ok, todos los casos de tests/m0-dag-scheduler.test.mjs)
test safe_git::tests::... (9 ok, SG-01..SG-09 de tests/security-m0-safe-git.test.mjs)
test scope_audit::tests::... (10 ok, SC-01..SC-10 de tests/security-m0-scope-audit.test.mjs)
test worktrees::tests::... (3 ok, fronteras, estado y task-<id>-<agente>)
test experiment::tests::... (3 ok, incluidos los 5 JSON reales de mutaciones-006)
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

## 3. Qué falta o quedó a medias

Nada de la Etapa 1 quedó pendiente.

## 4. Decisiones que tomé

- **Doble validador en `contracts.rs`**: se portó tanto `validate_plan` (esquema de `src/contracts.mjs`) como `validate_s0_manifest` / `validate_s0_assignments` (esquema real de `E2E_MANIFEST_006.json` y asignación S0 de `server/mission-orchestration.mjs`) para que la Etapa 2 tenga ambos contratos listos.
- **Limpieza física en `worktrees.rs`**: dado que `safe_git` prohíbe cualquier subcomando `git worktree` distinto de `worktree add`, `cleanup_worktree` verifica que no existan symlinks en las rutas y elimina directamente el árbol en `<worktree_root>/<name>`, el registro `.git/worktrees/<name>` y la rama `.git/refs/heads/task/<name>`.
- **Timestamps en nanosegundos en `ProtectedFilePin`**: en `safe_git.rs` se fijan `mtime_ns` y `ctime_ns` (`i128`) además de `dev`, `ino`, `mode`, `size` y `sha256` con apertura `O_NOFOLLOW` + `fstat`.

## 5. Commits hechos

- `0be97d6` — `feat(fiber-rust): etapa 1 - contratos S0, dag, scheduler y modo experimento`
- `000e253` — `feat(fiber-rust): etapa 1 - git seguro, auditoría de alcance y worktrees`
