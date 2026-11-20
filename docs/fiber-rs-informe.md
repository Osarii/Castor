# Informe del port de Fiber (ORCHESTOR) a Rust (`prototipo/fiber-rs`)

Rama: `fiber-rust` (commits locales pequeños por módulo, sin push y sin tocar archivos ajenos).

## 1. Qué se portó

Crate `prototipo/fiber-rs` (librería `fiber_rs` + binario `fiber-rs`, sin Node ni sidecars):

- **`src/contracts.rs`**: esquema `orchestor.plan/v2`, JSON canónico determinista, `plan_hash`, `approval_hash`, validación de plan y rutas protegidas (`PROTECTED_PATHS`).
- **`src/dag.rs`**: validación de DAG (detección de ciclos, ids duplicados, dependencias inexistentes) y selección de tareas listas (`next_ready`).
- **`src/scope_audit.rs`**: auditoría de alcance de archivos modificados contra `write_scope` (exacto, `/*`, `/**`), bloqueo de rutas protegidas y escapes (`..`, rutas absolutas).
- **`src/safe_git.rs`**: ejecución de `git` con entorno limpio (`env_clear`), validación de SHA, lectura de `HEAD`, listado de archivos modificados e inicialización de repositorios desechables.
- **`src/mission.rs`**: manifiestos S0 (`ManifiestoMision`), preflight (`cargar_y_validar_manifiesto`), límite de objetivo (1–1200 caracteres), detección de solapamiento de alcances entre agentes, `invocation_budget` y veredictos (`PASS`, `REPAIR`, `BLOCK`).
- **`src/evidence.rs`**: lectura y escritura de evidencia por corrida en `evidence/<run_id>.json`.
- **`src/isolation/` (`mod.rs`, `macos.rs`, `windows.rs`)**: `trait Aislamiento` seleccionado por `#[cfg(target_os)]`:
  - **macOS**: `sandbox-exec` (perfil Seatbelt write-deny + worktree + red opcional) y bloqueo de `/usr/bin/security` para `agy` salvo opt-in explícito.
  - **Windows**: AppContainer para Codex/Claude Code y token restringido (`CreateRestrictedToken`, sin grupo Administradores ni privilegios) para Antigravity (`agy`), reutilizando el diseño y llamadas Win32 de `prototipo/puente-windows/src/main.rs`.
- **`src/security.rs`**: guardia loopback (`Host`, `Origin`, cookie `orch_cid`, token CSRF HMAC-SHA256 en `x-orchestor-csrf`, código de operador `XXXX-XXXX` y opt-in `ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1` solo en loopback).
- **`src/live_projects.rs`**: creación y listado de proyectos desechables en `<data_dir>/live-projects/<id>/repo`.
- **`src/runner.rs`**: motor de corridas en memoria con `trait EjecutorMision` (fail-closed por defecto; dobles inyectables en pruebas) y persistencia de `evidence/<run_id>.json`.
- **`src/api.rs` y `src/main.rs`**: servidor HTTP loopback puro (`std::net::TcpListener`, cero runtime async) con `/api/health`, `/api/bootstrap`, `/api/pair`, `/api/sessions/open`, `/api/live-projects`, `/api/sessions/<id>/runs` y `/api/runs/<id>/events` (SSE).

## 2. Qué quedó pendiente

- Invocación real de los procesos de agentes (Claude Supervisor → Codex + Antigravity → Claude Auditor) y ciclo de reparaciones real con worktrees múltiples (el `EjecutorMision` queda listo para conectarse cuando se autorice).
- Rutas secundarias del servidor Node (`draft-store`, `supervised-store`, `bridge-inbox`, `fiber-castor`, `experiment-replay`) e infraestructura de VM Linux (`infra/lima/`).
- Integración directa como dependencia de `prototipo/src-tauri` y verificación de compilación/ejecución real en una PC con Windows (`cargo check` en target Windows).

## 3. Diferencias de comportamiento respecto a Node

- **Servidor HTTP**: usa `std::net::TcpListener` (un hilo por conexión) en lugar de `node:http`; los endpoints principales y cabeceras de seguridad (`Host`, `Origin`, `orch_cid`, `x-orchestor-csrf`, códigos HTTP y JSON) mantienen el mismo contrato.
- **SSE (`/api/runs/<id>/events`)**: en este primer corte emite los eventos acumulados de la corrida y cierra la conexión (adecuado para corridas síncronas con dobles de prueba); para corridas largas reales se añadirá suscripción por canal `mpsc`.
- **Rate limit de `/api/pair`**: simplificado respecto a la ventana deslizante de 60 s de Node (se puede portar si se expone el emparejamiento interactivo).

## 4. Cómo correr las pruebas

Desde `prototipo/fiber-rs/`:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

En Windows (para verificar el módulo `isolation/windows.rs`):

```sh
cargo check --all-targets
```
