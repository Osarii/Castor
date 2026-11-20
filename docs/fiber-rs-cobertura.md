# Cobertura de pruebas: Fiber Node → `prototipo/fiber-rs`

Tabla completa de las 25 suites de `tests/` y `server/*.test.mjs` de `/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor` frente a `prototipo/fiber-rs` (43 pruebas en verde).

| Archivo Node | Estado en `fiber-rs` | Prueba(s) en Rust / Motivo |
|---|---|---|
| `tests/contracts.test.mjs` | Portado | `contracts::tests::*` (4 pruebas) |
| `tests/m0-dag-scheduler.test.mjs` | Portado | `dag::tests::*` (3 pruebas) |
| `tests/security-m0-scope-audit.test.mjs` | Portado | `scope_audit::tests::*` (3 pruebas) |
| `tests/security-m0-safe-git.test.mjs` | Portado | `safe_git::tests::*` (2 pruebas) |
| `tests/security-m0-integration.test.mjs` | Portado | `scope_audit::tests::*`, `safe_git::tests::*`, `trusted_runner::tests::*`, `broker::tests::*` |
| `tests/security-p3-p4-bootstrap.test.mjs` | Portado | `security::tests::*` (4 pruebas, incluye rate limit 60 s) |
| `tests/trusted-runner.test.mjs` | Portado | `trusted_runner::tests::*` (2 pruebas) |
| `tests/engine.test.mjs` | Portado | `state_store::tests::ciclo_de_vida_recibos_integridad_y_recuperacion`, `executor::tests::ciclo_completo_create_plan_approve_next_inspect_y_verify`, `git_worktrees::tests::valida_repo_desechable_y_provisiona_worktree_real` |
| `tests/execution-coordinator.test.mjs` | Portado | `execution_coordinator::tests::prepare_approve_y_recuperacion_en_reinicio_ambiguo` |
| `tests/director.test.mjs` | Portado | `director::tests::compila_brief_markdown_valido_y_detecta_brechas_si_falta_objetivo` |
| `tests/generative-director.test.mjs` | Portado | `generative_director::tests::genera_y_valida_plan_con_doble_offline_y_rechaza_sin_autorizacion` |
| `tests/provider-bridge.test.mjs` | Portado | `agents::tests::*` (3 pruebas con dobles en memoria) |
| `tests/b3-api.test.mjs` | Portado | `api::tests::flujo_completo_api_bootstrap_sesion_proyecto_mision_y_sse`, `stores::tests::*`, `chat::tests::*` |
| `tests/live-runner-api.test.mjs` | Portado | `api::tests::*`, `evidence::tests::*`, `runner::tests::utilidades_de_live_runner_funcionan_igual_que_node`, `runner::tests::cancelacion_real_de_corrida_running_y_respeto_de_owner` |
| `tests/live-runner-reliability.test.mjs` | Parcial | Cubierto con `ProveedorMisionReal` + `Aislamiento` doble en `proveedor_real::tests::*`, `agents::tests::*` y `runner::tests::cancelacion_real_de_corrida_running_y_respeto_de_owner`; pendiente el `kill` directo de un subproceso hijo en vuelo (hoy la cancelación se revisa entre pasos). |
| `server/live-projects.test.mjs` | Portado | `live_projects::tests::crea_y_lista_proyecto_desechable_con_commit_inicial` |
| `server/mission-orchestration.test.mjs` | Portado | `mission::tests::*` (2 pruebas), `mission_orchestration::tests::flujo_feliz_pass_en_primer_ciclo`, `reparacion_ruteada_solo_al_dueno_y_pass_en_segundo_ciclo`, `agota_max_repairs_y_bloquea`, `violacion_de_alcance_y_auditor_block_y_fallo_de_supervisor` |
| `server/agy-provider.test.mjs` | Portado | `isolation::macos::tests::perfil_agy_bloquea_security_sin_opt_in`, `agents::tests::construye_invocacion_agy_con_token_restringido` |
| `server/fiber-castor.test.mjs` | Portado | `fiber_castor::tests::*` (3 pruebas) |
| `server/provider-usage.test.mjs` | Portado | `provider_usage::tests::extrae_tokens_desde_json_de_claude_y_jsonl_de_codex` |
| `server/experiment-replay.test.mjs` | Portado | `experiment_replay::tests::parsea_y_aplica_mutacion_prepend_y_replace_exacto` |
| `tests/cli.integration.test.mjs` (`bin/orchestor.mjs`) | No aplica | CLI legacy de línea de comandos de Node; Castor integra `fiber_rs` como librería Rust dentro de Tauri y el binario `fiber-rs` solo sirve la API loopback. |
| `tests/p5-p6-p7-reproduction.test.mjs` | No aplica | Reproducción histórica de regresiones internas del motor SQLite de Node (P5/P6/P7); en Rust la persistencia usa archivos JSON atómicos y la integridad se cubre en `state_store::tests`. |
| `tests/m1-c2-lima-integration.test.mjs`, `m1-c3-r2`, `m1-c4-bootstrap`, `m1-c4-one-shot-launcher` (`infra/lima/`) | No aplica | Infraestructura experimental de VM Linux con Lima; no hace falta para la app Tauri local en macOS y Windows. |
| `tests/fixtures/*`, `helpers.mjs`, `security-helpers.mjs`, `live-runner-harness.mjs` | No aplica | Auxiliares internos de pruebas de Node. |
