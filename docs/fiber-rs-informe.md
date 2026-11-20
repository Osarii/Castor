# Informe del port de Fiber (ORCHESTOR) a Rust (`prototipo/fiber-rs`)

Rama: `fiber-rust` (commits locales pequeños por módulo, sin push y sin tocar archivos ajenos).

## 1. Qué se portó

Crate `prototipo/fiber-rs` (librería `fiber_rs` + binario `fiber-rs`, cero Node y cero sidecars):

### Primera tanda
- **`src/contracts.rs`**: esquema `orchestor.plan/v2`, JSON canónico determinista, `plan_hash`, `approval_hash`, `receipt_hash`, validación de plan y rutas protegidas.
- **`src/dag.rs`**: validación de DAG (ciclos, ids duplicados, dependencias desconocidas) y `next_ready`.
- **`src/scope_audit.rs`**: auditoría de alcance contra `write_scope` (exacto, `/*`, `/**`), rutas protegidas y escapes.
- **`src/safe_git.rs`**: ejecución de `git` con entorno limpio, validación de SHA, `head_sha`, listado de cambios e inicialización de repositorios desechables.
- **`src/mission.rs` y `src/evidence.rs`**: manifiestos S0, preflight, límite de 1200 caracteres, `invocation_budget`, veredictos (`PASS`/`REPAIR`/`BLOCK`) y persistencia de `evidence/<run_id>.json`.
- **`src/isolation/` (`mod.rs`, `macos.rs`, `windows.rs`)**: `trait Aislamiento` por `#[cfg(target_os)]` (macOS: `sandbox-exec` + llavero opt-in; Windows: AppContainer para Codex/Claude y token restringido `--token` para `agy` reutilizando `prototipo/puente-windows`).
- **`src/security.rs`, `src/live_projects.rs`, `src/runner.rs`, `src/api.rs`, `src/main.rs`**: guardia loopback (`Host`, `Origin`, `orch_cid`, CSRF HMAC-SHA256, `XXXX-XXXX`, opt-in `ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1`), proyectos desechables, motor de corridas con dobles y servidor HTTP loopback + SSE.

### Segunda tanda
- **Cobertura y seguridad (`docs/fiber-rs-cobertura.md`, `src/trusted_runner.rs`, `src/security.rs`)**:
  - Tabla completa de correspondencia entre las 25 suites de `tests/` + `server/*.test.mjs` y `fiber-rs`.
  - Port de `trusted_runner.rs` (lista blanca de comandos + verificación canónica de `cwd` dentro de la raíz permitida).
  - Límite de intentos de `/api/pair` con ventana deslizante de 60 s (5 intentos por cliente, 20 fallos globales → HTTP 429), verificado con prueba de mutación (al relajar el límite, la prueba falló y volvió a pasar al revertir).
- **Piezas del puente con Castor (`src/bridge_inbox.rs`, `src/fiber_castor.rs`)**:
  - `bridge_inbox.rs`: lectura segura de `bridge/receipts/*.json` (`orchestor.bridge-receipt/v1`, sin symlinks, claves exactas para `PING` y `TASK_PROPOSAL`, `receipt_hash`).
  - `fiber_castor.rs`: extracción de firma de error (`tool` / `logic` / `none`), enmascarado de comillas, evaluación por umbral/margen/identidad y generación de `castor_guide`.
  - *Nota de contrato*: ni `bridge-inbox.mjs` ni `fiber-castor.mjs` en el original hablan con Supabase ni usan `service_role`; `bridge-inbox` lee archivos locales y `fiber-castor` consulta el buscador HTTP local de Castor (`http://127.0.0.1:8080/search`). El puente de la app con Supabase queda separado y listo para operar con sesión del FDE.
- **Ejecutor de agentes (`src/agents.rs`)**:
  - Implementa `EjecutorMision` usando `Box<dyn Aislamiento>` para Claude Code, Codex y Antigravity (`agy`).
  - Rutas configurables vía entorno (`ORCHESTOR_CLAUDE_BIN`, `ORCHESTOR_CODEX_BIN`, `ORCHESTOR_AGY_BIN`, `ORCHESTOR_MISSION_CODEX_HOME`, `ORCHESTOR_AGY_KEYCHAIN_CLI`), sin rutas fijadas en código.
  - Codex recibe `HOME`, `CODEX_HOME` y permisos `escritura_rw` sobre `codex_home` y `codex_home/auth.json` (necesario en Windows porque su DACL no hereda). `agy` usa `ModoAislamiento::TokenRestringidoAgy`.
  - Probado exclusivamente con dobles en memoria; nunca se invocaron agentes reales.

## 2. Qué sigue pendiente

- Almacenes secundarios de la interfaz web legacy (`draft-store`, `supervised-store`, `workspace-store`), `experiment-replay`, `director`/`generative-director` y parseo de `provider-usage`.
- SSE con canal `mpsc` para corridas largas asíncronas en tiempo real (hoy emite eventos acumulados y cierra).
- `infra/lima/` (VM Linux Lima): fuera de alcance; no hace falta para la app Tauri local en macOS/Windows.
- Integración directa como dependencia en `prototipo/src-tauri`.

## 3. Diferencias respecto a Node

- Servidor HTTP en `std::net::TcpListener` puro (un hilo por conexión, sin runtime async).
- En Windows sin `git` instalado, las pruebas de `safe_git` y `live_projects` fallarán por ausencia del binario `git` en el sistema, no por fallo del código.

## 4. Cómo correr las pruebas

Desde `prototipo/fiber-rs/`:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

En la Mac: **34 passed, 0 failed** y **0 warnings** en Clippy.
