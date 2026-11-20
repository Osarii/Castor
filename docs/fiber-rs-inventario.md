# Inventario de Fiber (ORCHESTOR) y mapa de port a Rust (`prototipo/fiber-rs`)

Origen analizado (solo lectura): `/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor` (~10.900 líneas totales entre `src/`, `server/`, `bin/`, `infra/lima/` y `tests/`).

## 1. Comportamientos que ofrece Fiber

1. **Contratos y validación de planes (`src/contracts.mjs`, `src/dag.mjs`)**
   - Esquema `orchestor.plan/v2` y `orchestor.state/v2`, JSON canónico determinista, `planHash` y `approvalHash` (SHA-256), rutas protegidas (`.git`, `.osari`, `.orchestor`, `.worktrees`, `contracts`, `orchestor.md`, `agents.md`, `claude.md`, `.cursorrules`, `docs/rules`).
   - Validación de grafo acíclico dirigido (DAG) y cálculo de tareas listas (`nextReady`).
2. **Git seguro y auditoría de alcance (`src/safe-git.mjs`, `src/scope-audit.mjs`, `src/git-worktrees.mjs`)**
   - Ejecución de `git` con entorno limpio y verificación de repositorio desechable, SHA de `HEAD`, creación de worktrees aislados por tarea/agente.
   - Auditoría de alcance (`scope-audit`): compara archivos modificados contra `write_scope` permitido, bloquea rutas protegidas, symlinks y escapes fuera del worktree.
3. **Planificador DAG y ejecución (`src/m0-dag-scheduler.mjs`, `src/broker.mjs`, `src/executor.mjs`, `src/execution-coordinator.mjs`, `src/state-store.mjs`, `src/trusted-runner.mjs`)**
   - Planificador determinista con checkpoints, broker de comandos con límite de salida y timeout, coordinador de ejecución fail-closed.
4. **Orquestación de misiones S0 (`server/mission-orchestration.mjs`, `server/live-runner.mjs`, `server/live-projects.mjs`, `server/agy-provider.mjs`)**
   - Manifiesto de misión (`ORCHESTOR_MISSION_MANIFEST`), preflight, presupuesto de invocaciones (`invocationBudget`), límites (`MAX_REPAIRS = 2`, objetivo máx. 1200 caracteres), veredictos del auditor (`PASS`, `REPAIR`, `BLOCK`).
   - Proyectos desechables (`live-projects`): creación de repositorios temporales en `.data/live-projects/<id>/repo`.
   - Evidencia por corrida en `evidence/<run_id>.json` con recibos de invocación, candidato, pruebas y veredicto.
   - Consulta opcional a Castor para errores conocidos (`server/fiber-castor.mjs`) y replay de mutaciones (`server/experiment-replay.mjs`).
5. **Seguridad y API HTTP local (`server/security.mjs`, `server/app.mjs`, `server/workspace-store.mjs`, `server/engine-view.mjs`)**
   - Guardia estricta de loopback: allowlist de `Host` y `Origin`, cookie `orch_cid`, token CSRF HMAC-SHA256 en cabecera `x-orchestor-csrf`, código de operador `XXXX-XXXX` (con opt-in `ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1` solo en loopback), límite de cuerpo JSON (`16 KiB`).
   - Rutas: `GET /api/health`, `GET /api/bootstrap`, `POST /api/pair`, `POST /api/sessions/open`, `GET/POST /api/live-projects`, `POST /api/sessions/<id>/runs`, `GET /api/runs/<id>/events` (SSE), `POST /api/runs/<id>/cancel`, `GET /api/mission/readiness`, `GET /api/overview`.
6. **Aislamiento por sistema operativo (exclusivo de macOS en Node)**
   - **Exclusivo de macOS**: perfiles Seatbelt de `sandbox-exec` (`buildTestSandboxProfile` en `server/live-runner.mjs` y perfil de Antigravity en `server/agy-provider.mjs`) y lectura de sesión en el llavero vía `/usr/bin/security` cuando `ORCHESTOR_AGY_KEYCHAIN_CLI=1`.
   - **Equivalente Windows**: AppContainer para Codex y Claude Code, y token restringido (`--token`) para Antigravity (conservando el Administrador de credenciales), reutilizando el patrón probado en `prototipo/puente-windows/`.
7. **Infraestructura Lima (`infra/lima/`) y scripts auxiliares (`bin/`)**
   - Controlador de VM Linux con Lima (`runner-contract.mjs`, `runner-controller.mjs`, `runner-transport.mjs`, `workspace-transfer.mjs`): infraestructura de experimentación en VM, fuera del flujo local Tauri de macOS/Windows.

## 2. Mapa Módulo Node → Módulo Rust (`prototipo/fiber-rs/src/`)

| Origen Node (`orchestor/`) | Destino Rust (`prototipo/fiber-rs/src/`) | Estado objetivo |
|---|---|---|
| `src/contracts.mjs`, `src/dag.mjs` | `contracts.rs`, `dag.rs` | Port completo + pruebas |
| `src/scope-audit.mjs`, `src/safe-git.mjs` | `scope_audit.rs`, `safe_git.rs` | Port completo + pruebas |
| `server/mission-orchestration.mjs` | `mission.rs` | Port completo + pruebas |
| `server/security.mjs` | `security.rs` | Port completo + pruebas |
| `server/live-projects.mjs` | `live_projects.rs` | Port completo + pruebas |
| `server/agy-provider.mjs` + `sandbox-exec` + `puente-windows` | `isolation/mod.rs`, `isolation/macos.rs`, `isolation/windows.rs` | `trait Aislamiento` con `#[cfg(target_os)]` |
| `server/live-runner.mjs` (evidencia + runner con dobles) | `runner.rs`, `evidence.rs` | Port del flujo y formato JSON de evidencia |
| `server/app.mjs`, `server/workspace-store.mjs`, `bin/orchestor-api.mjs` | `api.rs`, `main.rs` | Servidor HTTP loopback + SSE + CLI |
| `infra/lima/*`, `server/experiment-replay.mjs` | — | Fuera de primer corte (documentado en informe) |

## 3. Dependencias mínimas elegidas para `fiber-rs`

- `serde` + `serde_json`: serialización/deserialización JSON de manifiestos, API y evidencia.
- `sha2` + `hmac` + `hex` + `base64`: SHA-256 canónico y tokens CSRF HMAC-SHA256 idénticos a Node.
- `uuid`: generación de `run_id`, `session_id` y `project_id` v4.
- `rand`: generación criptográfica del código de operador (`XXXX-XXXX`) y `orch_cid`.
- Servidor HTTP: `std::net::TcpListener` puro (cero runtime async pesado, soporta SSE y loopback con un hilo por conexión).
- Solo en `#[cfg(windows)]`: `windows = "0.58"` con los mismos features de `prototipo/puente-windows/Cargo.toml`.
