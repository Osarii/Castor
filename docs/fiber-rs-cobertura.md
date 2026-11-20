# Cobertura de pruebas: Fiber Node → `prototipo/fiber-rs`

Tabla de correspondencia entre las suites de pruebas de `/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor` (`tests/` y `server/*.test.mjs`) y `prototipo/fiber-rs`.

| Archivo Node | Estado en `fiber-rs` | Prueba(s) en Rust / Motivo |
|---|---|---|
| `tests/contracts.test.mjs` | Portado | `contracts::tests::canonical_json_ordena_claves_anidadas`, `detecta_rutas_protegidas`, `valida_plan_y_rechaza_alcances_protegidos`, `approval_hash_y_receipt_hash_son_deterministas` |
| `tests/m0-dag-scheduler.test.mjs` | Portado | `dag::tests::rechaza_ciclos_y_dependencias_desconocidas`, `calcula_tareas_listas_segun_dependencias`, `rechaza_ids_duplicados` |
| `tests/security-m0-scope-audit.test.mjs` | Portado | `scope_audit::tests::permite_archivos_exactos_y_glob_doble_asterisco`, `bloquea_fuera_de_alcance_protegidos_y_escapes`, `bloquea_glob_nivel_unico_en_subdirectorios` |
| `tests/security-m0-safe-git.test.mjs` | Portado | `safe_git::tests::inicializa_repo_desechable_y_detecta_archivos_modificados`, `rechaza_sha_invalido` |
| `tests/security-m0-integration.test.mjs` | Portado | `scope_audit::tests::*`, `safe_git::tests::*`, `trusted_runner::tests::*` |
| `tests/security-p3-p4-bootstrap.test.mjs` | Portado | `security::tests::bypass_solo_se_permite_en_loopback`, `bootstrap_csrf_y_pairing_funcionan_y_rechazan_sin_csrf`, `rechaza_host_y_origen_no_permitidos`, `rate_limit_pairing_bloquea_tras_cinco_intentos` |
| `tests/trusted-runner.test.mjs` | Portado | `trusted_runner::tests::ejecuta_comando_en_lista_blanca_y_rechaza_desconocidos`, `rechaza_cwd_fuera_de_raiz_permitida` |
| `tests/b3-api.test.mjs` | Portado (flujo núcleo) | `api::tests::flujo_completo_api_bootstrap_sesion_proyecto_mision_y_sse` |
| `tests/live-runner-api.test.mjs` | Portado (flujo núcleo) | `api::tests::flujo_completo_api_bootstrap_sesion_proyecto_mision_y_sse`, `evidence::tests::guarda_y_lee_evidencia_json_con_mismo_formato` |
| `tests/live-runner-reliability.test.mjs` | Portado (parcial) | `runner::tests::*`, `agents::tests::*` (ejecutor con scripts falsos) |
| `server/live-projects.test.mjs` | Portado | `live_projects::tests::crea_y_lista_proyecto_desechable_con_commit_inicial` |
| `server/mission-orchestration.test.mjs` | Portado (contratos S0) | `mission::tests::calcula_presupuesto_de_invocaciones`, `valida_manifiesto_y_rechaza_objetivo_largo_o_solapamiento` |
| `server/agy-provider.test.mjs` | Portado | `isolation::macos::tests::perfil_agy_bloquea_security_sin_opt_in`, `agents::tests::construye_invocacion_agy_con_token_restringido` |
| `server/fiber-castor.test.mjs` | Portado | `fiber_castor::tests::*` (firma de error, lógica vs herramienta, identidad, umbral/margen, guía) |
| `server/provider-usage.test.mjs` | Pendiente | Parseo de métricas de uso/tokens de salida de proveedores |
| `server/experiment-replay.test.mjs` | Pendiente | Replay de mutaciones para experimentos medidos (opt-in) |
| `tests/provider-bridge.test.mjs` | Portado (base) | `agents::tests::*` (construcción de comandos y ejecución con scripts falsos) |
| `tests/director.test.mjs` | Pendiente | Compilador offline de briefs Markdown (`director.mjs`) |
| `tests/generative-director.test.mjs` | Pendiente | Límite B5-A de planificación generativa (`generative-director.mjs`) |
| `tests/engine.test.mjs` | Pendiente | Motor completo de estado persistente SQLite/JSON (`executor.mjs`) |
| `tests/execution-coordinator.test.mjs` | Pendiente | Coordinador fail-closed M0 (`execution-coordinator.mjs`) |
| `tests/cli.integration.test.mjs` | Pendiente | Subcomandos CLI legacy de `bin/orchestor.mjs` |
| `tests/p5-p6-p7-reproduction.test.mjs` | Pendiente | Reproducción histórica de bugs P5/P6/P7 del planificador |
| `tests/m1-c2-lima-integration.test.mjs` | No aplica | Infraestructura de VM Linux con Lima (`infra/lima/`), fuera de alcance Tauri macOS/Windows |
| `tests/m1-c3-r2-integration.test.mjs` | No aplica | Transferencia de workspace hacia VM Lima (`infra/lima/`), fuera de alcance |
| `tests/m1-c4-bootstrap.test.mjs` | No aplica | Bootstrap de canario en VM Lima (`infra/lima/`), fuera de alcance |
| `tests/m1-c4-one-shot-launcher.test.mjs` | No aplica | Lanzador one-shot de canario en VM Lima (`infra/lima/`), fuera de alcance |
| `tests/fixtures/*`, `tests/helpers.mjs`, `tests/security-helpers.mjs`, `tests/live-runner-harness.mjs` | No aplica | Auxiliares de prueba internos de Node |
