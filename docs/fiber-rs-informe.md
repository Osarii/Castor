# Informe final del port de Fiber (ORCHESTOR) a Rust (`prototipo/fiber-rs`)

Rama: `fiber-rust` (commits locales pequeños por módulo, sin push, sin tocar `prototipo/src-tauri` ni cambios ajenos).

## 1. Resumen del motor portado

Crate `prototipo/fiber-rs` (librería `fiber_rs` + binario `fiber-rs`, cero Node, cero sidecars, sin SQLite):

- **Núcleo de contratos y ejecución:** `contracts`, `dag`, `scope_audit`, `safe_git`, `git_worktrees`, `executor`, `broker`, `trusted_runner`, `state_store`, `execution_coordinator`.
- **Orquestación de misiones y agentes:** `mission`, `mission_orchestration` (ciclo completo Supervisor → Implementadores → Pruebas → Auditor independiente → Reparaciones), `evidence`, `agents` (`EjecutorAgentes` para Claude Code, Codex con `HOME`/`CODEX_HOME`/`auth.json` rw, y `agy` con token restringido), `runner` (`LiveRunner` + utilidades de sandbox y diagnóstico).
- **Aislamiento por sistema operativo:** `isolation` (`trait Aislamiento` con `macos::AislamientoMacOs` sobre `sandbox-exec` y `windows::AislamientoWindows` sobre AppContainer + token restringido reutilizando `prototipo/puente-windows`).
- **Directores y herramientas de soporte:** `director` (Markdown → PlanV2), `generative_director` (límite B5-A detrás de `trait ProveedorPlanificacion`), `provider_usage`, `experiment_replay`.
- **Puente con Castor y servidor local:** `bridge_inbox`, `fiber_castor`, `live_projects`, `security` (loopback, `Host`/`Origin`, `orch_cid`, CSRF HMAC-SHA256, rate limit 60 s en `/api/pair`), `stores` (`DraftStore`, `SupervisedStore`, `WorkspaceStore`), `chat` y `api` (HTTP loopback `std::net::TcpListener` + SSE por canal `mpsc`).

## 2. Decisión de persistencia (sin SQLite)

En Node, `src/state-store.mjs` usa `node:sqlite`. Para mantener `fiber-rs` ligero y sin dependencias nativas C (`rusqlite`/`libsqlite3-sys`) al empaquetar en Tauri (macOS y Windows), `state_store.rs` y `stores.rs` usan **archivos JSON atómicos** (escritura en `*.json.next` + `rename`, el mismo patrón que ya usaba `execution-coordinator.mjs`), conservando los recibos encadenados con `receipt_hash` y `verify_integrity()`. Si se prefiere SQLite más adelante, puede añadirse detrás de la misma interfaz pública de `StateStore`.

## 3. API pública estable para integración futura en `prototipo/src-tauri`

- `fiber_rs::api::{enlazar_loopback, crear_estado_api, atender_conexion, escribir_sse_desde_canal}`
- `fiber_rs::agents::{ConfigAgentes, EjecutorAgentes}`
- `fiber_rs::isolation::{aislamiento_nativo, Aislamiento, ModoAislamiento, SolicitudAislada}`
- `fiber_rs::mission::{cargar_y_validar_manifiesto, validar_manifiesto, invocation_budget}`
- `fiber_rs::evidence::{guardar_evidencia, leer_evidencia, EvidenciaCorrida}`
- `fiber_rs::fiber_castor::{extract_error_signature, evaluar_casos_castor, castor_guide}`
- `fiber_rs::bridge_inbox::{read_bridge_inbox, read_bridge_receipt}`

## 4. Qué quedó fuera de alcance (documentado en `docs/fiber-rs-cobertura.md`)

- `bin/orchestor.mjs` (CLI legacy de Node), `p5-p6-p7-reproduction.test.mjs` (regresiones históricas de SQLite en Node) e `infra/lima/` (VM Linux Lima).

## 5. Cómo correr las pruebas

Desde `prototipo/fiber-rs/`:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
```

Verificado en macOS: **50 passed, 0 failed**, **0 warnings** en Clippy. En Windows sin `git` instalado, las pruebas de `safe_git`, `git_worktrees`, `executor` y `live_projects` fallarán por falta del binario `git` y no por fallo del código.
