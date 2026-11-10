# Fiber · Motor de Orquestación de Weir (Rust)

**Fiber** es el motor central de orquestación de misiones y agentes de Weir, reescrito íntegramente en Rust para reemplazar el servidor y runner legado en Node.js, garantizando seguridad estricta, aislamiento de procesos, auditoría de alcance y ejecución determinista sin dependencias de Node en el producto.

## Módulos y Arquitectura

| Módulo (`src/`) | Responsabilidad |
|---|---|
| `contracts.rs` | Contratos S0 y de planes: validación de esquemas, hashes canónicos SHA-256, cálculo de presupuesto de invocaciones (`1 + N + 1 + R*(N+1)`), contratos de prueba y límites estandarizados. |
| `dag.rs` | Validación de aciclicidad de grafos y determinación determinista de tareas listas para despacho (`next_ready`). |
| `scheduler.rs` | Planificador determinista de tareas DAG con aprobaciones humanas, recuperación en frío tras interrupciones y verificación de estado. |
| `processes.rs` | Gestión segura de procesos en grupos propios (`setpgid`), timeout estricto, terminación forzada en dos fases (SIGTERM + SIGKILL) con confirmación activa de muerte del grupo (`waitpid`/`kill(0)`), detección de hijos sueltos y entorno mínimo higiénico (`minimal_env`). |
| `sandbox.rs` | Generación y compilación de perfiles macOS Seatbelt (`sandbox-exec`) para ejecución de pruebas en worktrees, proveedor `agy` y `claude` en solo lectura, con hash SHA-256 canónico en recibos. Trait extensible `SandboxBackend`. |
| `providers.rs` | Constructores de argumentos CLI exactos para Claude, Codex y Antigravity (`agy`); fijación y verificación de binario de `agy` por SHA-256; aislamiento de `CODEX_HOME`; parsers de streaming de salida (JSON estructurado, NDJSON acumulativo); recibos `InvocationReceipt` con uso de tokens. |
| `safe_git.rs` | Cliente Git seguro con identidades fijadas (`capture_git_identity`), lista cerrada de subcomandos permitidos, banderas seguras (`--no-replace-objects`, `--no-ext-diff`) y verificación de integridad previa a cualquier subproceso. |
| `worktrees.rs` | Aprovisionamiento y limpieza física de worktrees temporales (`task-<id>-<agente>`), marcador `.orchestor-disposable` y persistencia de estado JSON. |
| `scope_audit.rs` | Auditoría física de alcance post-implementador contra el árbol `HEAD`: detección de archivos modificados, nuevos, borrados, symlinks, permisos y fallo cerrado ante violaciones (`SCOPE_VIOLATION`). |
| `castor.rs` | Puente HTTP con Castor (`127.0.0.1:8080` y reranker `192.168.1.145:11435`): extracción de firma de error (códigos `ERR_*`, `TS*`), normalización de consultas, filtro estricto de casos (puntaje >= 3.0, margen <= 2.0, coincidencia de herramienta/código) y formateo de guía para el implementador. |
| `live_projects.rs` | Registro y creación de repositorios temporales desechables limpios con pruebas configuradas. |
| `live_runner.rs` | Coordinador del ciclo de vida de misiones: preflight sin modelos, validación de contrato de test, commit candidato inmutable `ORCHESTOR Engine <run_id>`, pruebas en sandbox, llamada al auditor, ciclo de reparación y escritura atómica de evidencia (`evidence/<run_id>.json`). |
| `experiment.rs` | Modo experimento: lectura y aplicación de mutaciones exactas (`prepend`, `replace_once`) sobre repositorios de prueba. |

## CLI `fiber`

Fiber incluye un binario de línea de comandos en `src/bin/fiber.rs` con tres modos principales:

```sh
# 1. Validar un manifiesto S0
fiber validar <ruta-manifiesto.json>

# 2. Prueba de humo en modo seco (preflight + plan de invocaciones sin invocar modelos)
fiber correr <ruta-manifiesto.json> --repo <ruta-al-repositorio> --seco

# 3. Verificación de suites de mutaciones con o sin Castor
fiber mutaciones-check [--castor] [--json] <carpeta-mutaciones>
```

### Ejemplo de uso con manifiesto real:

```sh
fiber validar ../evidence-mvp-real/E2E_MANIFEST_006.json
fiber correr ../evidence-mvp-real/E2E_MANIFEST_006.json \
  --repo /Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo \
  --seco
```

## Pruebas

Fiber cuenta con una suite completa de pruebas unitarias y de integración punta a punta:

```sh
# Pruebas unitarias de la librería (88 pruebas)
cargo test -p fiber --lib

# Pruebas de integración punta a punta con agentes y Castor falsos (6 pruebas)
cargo test -p fiber --test mission_e2e

# Formato y linter sin advertencias
cargo fmt --check -p fiber
cargo clippy -p fiber --all-targets
```
