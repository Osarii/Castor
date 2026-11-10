# Informe de limpieza del proyecto Weir (Fases 1 y 2)

Fecha: 2026-11-09  
Repositorio: `/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001`  
Rama de trabajo: `limpieza/gravity` (creada desde `design/castor-redesign` en el commit de respaldo `2ce312c`)

---

## 1. Verificación previa obligatoria

- **`git status` inicial:** árbol de trabajo limpio (`nothing to commit, working tree clean`) sobre el commit `2ce312c` (*«respaldo: estado antes de la limpieza de Gravity (Fiber→Castor, modo experimento, captura de tokens, rediseño, docs Weir)»*).
- **Rama activa:** `limpieza/gravity`. La rama `main` no se tocó.
- **Buscador de Castor externo:** `~/castor-buscador` y `~/Documents/ORCHESTOR_BUSCADOR_INT` no se tocaron.
- **Datos, evidencias y experimentos:** `orchestor/.data/`, `evidence/`, `evidence-mvp-real/` y `orchestor/experiments/` se conservaron intactos.

---

## 2. Tabla general de análisis y acciones ejecutadas

| Ruta | Qué es | Si se usa (quién la importa o la llama) | Acción ejecutada | Por qué |
|---|---|---|---|---|
| **Raíz del repositorio (`/`)** | | | | |
| `.gitignore` | Reglas de exclusión de Git en la raíz | Git | **Conservado (editado)** | Se quitaron las referencias a `frontend/node_modules/` y `frontend/dist/`. |
| `idea de videos.md` | Guiones y notas de videos para el stand (49 líneas, 2026-10-21) | Nadie lo importa ni lo llama | **Borrado** | Notas viejas de difusión ya respaldadas fuera del repositorio. |
| `docs/MVP_SUPERVISED_RUNBOOK.md` | Guía vieja del flujo supervisado manual de JCVH (octubre 2026) | Nadie (copia duplicada de `orchestor/docs/`) | **Borrado** | Duplicado en la raíz y contradice el diseño actual de Fiber. |
| `docs/integration/MVP-CONSOLIDATION-V2.md` | Informe de integración del 2026-10-16 (73 líneas) | Nadie | **Borrado** | Documento histórico de un worktree anterior y del frontend en React/Vite. |
| `docs/m0-d-automation-contract.md` | Contrato viejo del planificador M0-D | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Documentación histórica duplicada de la etapa M0. |
| `docs/m0-f-integration-contract.md` | Contrato viejo del flujo simulado M0-F | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Documentación histórica de simulaciones sin ejecución real. |
| `docs/m0-k-security-consolidation.md` | Nota histórica de consolidación M0-K | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Documentación histórica duplicada de la etapa M0. |
| `docs/m0-provider-readiness.md` | Documento viejo del preflight M0 de Codex | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Describe `src/m0-provider-preflight.mjs`, reemplazado por el preflight real de `live-runner.mjs`. |
| `docs/m1-c1-scheduler-runner-seam.md` | Documento de adaptador ficticio M1-C.1 | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Describe transporte falso hacia una VM de Lima descartada. |
| `docs/m1-c1b-durable-execution.md` | Documento de bitácora M1-C.1b sobre `M0SimulationWorkflow` | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Documentación histórica duplicada de la etapa M1. |
| `docs/m1-c2-integration-snapshot.md` | Instantánea de integración offline M1-C.2 | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Documentación histórica duplicada de la etapa M1. |
| `docs/m1-c3-core-remediation.md` | Remediación offline M1-C.3 | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Documentación histórica duplicada de la etapa M1. |
| `docs/m1-c3-r2-integration-report.md` | Informe de integración M1-C.3-R2 | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Documentación histórica duplicada de la etapa M1. |
| `docs/m1-c3-r3-closure.md` | Cierre M1-C.3-R3 (`BLOCKED`) | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Documentación histórica duplicada de la etapa M1. |
| `docs/m1-c4-one-shot-launcher.md` | Documento del lanzador offline M1-C.4 | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Documentación histórica duplicada de la etapa M1. |
| `docs/m1-c4b-production-wiring.md` | Evidencia de cableado M1-C.4B | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Documentación histórica duplicada de la etapa M1. |
| `docs/m1-c4b-si09-hotfix.md` | Hotfix SI-09 sobre M1-C.4B | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Documentación histórica duplicada de la etapa M1. |
| `docs/m1-c4c-closure.md` | Cierre M1-C.4C (`BLOCKED_WITH_CAUSE`) | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Documentación histórica duplicada de la etapa M1. |
| `docs/m1-c4d-preanchor-closure.md` | Cierre M1-C.4D (`BLOCKED_WITH_CAUSE`) | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Documentación histórica duplicada de la etapa M1. |
| `docs/m1-ui-live-api-contract.md` | Auditoría vieja de contrato entre la UI de React y la API M0 simulada | Nadie (duplicado de `orchestor/docs/`) | **Borrado** | Contradice el diseño actual y se refiere a la UI en React descartada. |
| `docs/samples/jcvh-supervised-plan.demo.json` | Plan de demostración de JCVH supervisado | Nadie (duplicado de `orchestor/docs/samples/`) | **Borrado** | Muestra vieja del flujo supervisado manual de JCVH. |
| `docs/samples/jcvh-supervised-report.demo.json` | Reporte sintético de demostración de JCVH | Nadie (duplicado de `orchestor/docs/samples/`) | **Borrado** | Muestra vieja del flujo supervisado manual de JCVH. |
| `evidence/` (40 archivos `.json`) | Evidencias reales de corridas del motor (incluida la misión 006 verificada `79e410c6`) | `bin/corrida-medida.sh`, `bin/resumen-corrida.mjs`, `server/live-runner.mjs`, `server/mission-orchestration.test.mjs` | **Conservado** | Regla obligatoria: evidencia real y base de comparación para la versión en Rust. |
| `evidence-mvp-real/` | Manifiestos `E2E_MANIFEST_001..006.json`, cadena de candidatos (`candidates/`), canarios y capturas E2E | `server/live-runner.mjs`, `server/mission-orchestration.test.mjs`, `bin/corrida-medida.sh`, `bin/mutaciones-check.mjs` | **Conservado** | Regla obligatoria: manifiestos S0 y candidatos verificados que sirven de contrato para Rust. |
| **Interfaz visual y diseño (`orchestor/`)** | | | | |
| `orchestor/frontend/` (103 archivos versionados, 15.351 líneas + `node_modules/`, `dist/`, `tsconfig.tsbuildinfo`) | Aplicación web completa en React 19 + Vite + Tailwind + shadcn + XYFlow | `bin/orchestor-api.mjs`, `desktop/src-tauri/tauri.conf.json`, `server/mission-orchestration.test.mjs` | **Borrado** | Toda la parte visual en React y sus dependencias se eliminaron para rehacer la interfaz desde cero en Svelte. |
| `orchestor/castor-bocetos.html` | Bocetos visuales estáticos en HTML/CSS (695 líneas) | Nadie lo importa ni lo llama | **Borrado** | Boceto visual descartado. |
| `orchestor/design-references/halftone-wordmark-footer.reference.txt` | Código de referencia en React/Canvas del footer de la landing (545 líneas) | Solo citado en `frontend/` y `B3_CLAUDE_MASTER_PROMPT.md` | **Borrado** | Asset de referencia visual para la landing en React eliminada. |
| `orchestor/design-references/integration-card.reference.txt` | Código de referencia en React/SVG de la tarjeta de la landing (528 líneas) | Solo citado en `frontend/` y `B3_CLAUDE_MASTER_PROMPT.md` | **Borrado** | Asset de referencia visual para la landing en React eliminada. |
| `orchestor/B3_CLAUDE_MASTER_PROMPT.md` | Prompt maestro de la etapa M0.5-B3 para diseñar la landing y Mission Control en React (179 líneas) | Solo listado en `SHA256SUMS.txt` | **Borrado** | Especificación visual vieja de la interfaz en React descartada. |
| `orchestor/SHA256SUMS.txt` | Sumas SHA-256 de `B3_CLAUDE_MASTER_PROMPT.md`, `README.md` y `design-references/*` (4 líneas) | Ningún script ni prueba lo lee | **Borrado** | Archivo auxiliar del paquete de diseño B3 cuyos archivos referenciados se eliminaron. |
| **Archivos sueltos y configuración en `orchestor/`** | | | | |
| `orchestor/.DS_Store` | Archivo de metadatos de Finder de macOS (no versionado) | Nadie | **Borrado del disco** | Archivo basura del sistema operativo. |
| `orchestor/mcp_config.json` | Configuración suelta de MCP con token Bearer en texto plano (no versionado) | Ningún módulo lo lee | **Borrado del disco** | Archivo suelto sin uso en la raíz de `orchestor/`. |
| `orchestor/.claude/` | Configuración local de servidores de vista previa de Claude (no versionado) | Nadie en el motor | **Borrado del disco** | Apuntaba al `frontend` de Vite eliminado y a rutas temporales inexistentes. |
| `orchestor/.serena/` | Caché y configuración local del plugin Serena (no versionado) | Nadie en el motor | **Borrado del disco** | Estado local de herramienta externa que no forma parte del proyecto. |
| `orchestor/.gitignore` | Reglas de exclusión de Git dentro de `orchestor/` | Git | **Conservado (editado)** | Se quitaron las líneas de `frontend/` y se mantuvieron las de `.data/`, secretos (`mcp_config.json`, `.claude/`, `.serena/`) y `desktop/src-tauri/target/` + `gen/`. |
| `orchestor/package.json` | Manifiesto ESM del motor en Node (`node --test tests/*.test.mjs`, sin dependencias externas) | Node y `npm test` | **Conservado** | Sin dependencias de frontend; requerido para correr la batería de pruebas de contrato en Node. |
| `orchestor/README.md` | Documentación de arranque del motor y reconstrucción de candidatos | Operador / desarrollador | **Conservado (editado)** | Se conservaron las instrucciones de la API, manifiesto 006 y `rebuild-chain.mjs`, quitando el paso de compilar `frontend`. |
| `orchestor/.data/` | Datos locales, repositorios de `live-projects`, bases SQLite y binario fijado de `agy` | `server/app.mjs`, `server/live-runner.mjs`, `bin/corrida-medida.sh`, `bin/mutaciones-check.mjs` | **Conservado** | Regla obligatoria: contiene el repositorio base de la misión 006 (`caec839` / `7a4fe1b`) y el estado local. |
| **App de escritorio Tauri (`orchestor/desktop/`)** | | | | |
| `orchestor/desktop/README.md` | Guía de compilación y ejecución del contenedor Tauri 2 | Desarrollador | **Conservado (editado)** | Actualizado para reflejar que la interfaz se reconstruirá en Svelte. |
| `orchestor/desktop/src-tauri/` (`Cargo.toml`, `Cargo.lock`, `build.rs`, `tauri.conf.json`, `icons/`, `src/main.rs`, `src/processes.rs`) | Contenedor de escritorio en Rust (Tauri 2) con manejo de grupos de procesos y chequeo de salud | `cargo tauri dev` / `cargo test` | **Conservado (`tauri.conf.json` editado)** | Esqueleto en Rust/Tauri 2 para Weir; se quitaron los comandos `cd ../frontend && npm run build` de `tauri.conf.json`. |
| **Experimentos (`orchestor/experiments/`)** | | | | |
| `orchestor/experiments/mutaciones-006/` (`RESULTADOS.md` + 5 archivos `.json`) | Mutaciones reproducibles sobre el candidato 006 y tabla de resultados medidos | `bin/corrida-medida.sh`, `bin/mutaciones-check.mjs` | **Conservado** | Regla obligatoria: contrato experimental para verificar el motor en Rust y la integración Fiber → Castor. |
| **Documentación en `orchestor/docs/`** | | | | |
| `orchestor/docs/roadmap/Weir To Rust.md` | Plan de migración de Weir a Rust (Tauri 2 + Svelte) por etapas | Documento rector | **Conservado** | Regla obligatoria. |
| `orchestor/docs/roadmap/Fiber - motor de orquestacion.md` | Especificación técnica completa del motor Fiber para reconstruirlo en Rust | Documento rector | **Conservado** | Regla obligatoria. |
| `orchestor/docs/roadmap/limpieza-informe.md` | Este informe de análisis y limpieza | Usuario / equipo | **Conservado** | Registro de auditoría de la limpieza ejecutada en `limpieza/gravity`. |
| `orchestor/docs/roadmap/TOOLING_AND_FUTURE_IMPROVEMENTS.md` | Backlog antiguo de `Project_Osari` (1.132 líneas, 2026-10-21) | Nadie | **Borrado** | Documento previo a Weir/Fiber/Castor que contradecía la arquitectura actual. |
| `orchestor/docs/mysql-setup-mac.md` y `mysql-reset-root-mac.md` | Guías para instalar y restablecer MySQL 8 en MacPorts / DBeaver | Nadie | **Borrados** | Guías ajenas al proyecto (Weir no usa MySQL). |
| `orchestor/docs/MVP_SUPERVISED_RUNBOOK.md`, `m0-*.md`, `m1-*.md` y `samples/*` | Documentación histórica de las etapas M0/M1 y muestras JCVH (20 archivos) | Nadie | **Borrados** | Documentación histórica superada por `Fiber - motor de orquestacion.md` y `Weir To Rust.md`. |
| **MCP de Castor para implementadores (diseño viejo)** | | | | |
| `orchestor/server/castor-mcp.mjs` | Conectaba el MCP de Castor a los implementadores (`ORCHESTOR_CASTOR_MCP=1`) (29 líneas) | `server/app.mjs`, `server/live-runner.mjs`, `server/castor-mcp.test.mjs` | **Borrado** | En el diseño actual solo Fiber llama a Castor cuando fallan las pruebas; se limpiaron sus referencias en `server/app.mjs`, `server/live-runner.mjs` y `bin/corrida-medida.sh`. |
| `orchestor/server/castor-mcp.test.mjs` | Pruebas del MCP de Castor para implementadores (61 líneas) | `node --test server/*.test.mjs` | **Borrado (1 test movido)** | La prueba de `buildAgySandboxProfile` (`extraExec`/`extraWrite`) se movió a `server/agy-provider.test.mjs` antes de borrar este archivo. |
| `orchestor/bin/run-con-castor.sh` | Script que registraba el MCP de Castor en `agy`/`codex` (164 líneas) | Nadie (reemplazado por `bin/corrida-medida.sh`) | **Borrado** | Correspondía al diseño descartado en que los agentes usaban el MCP de Castor. |
| `orchestor/bin/castor-resumen.mjs` y `orchestor/server/castor-resumen.test.mjs` | Resumen de `llamadas.jsonl` de `castor-mcp` y su prueba (62 líneas) | Solo `bin/run-con-castor.sh` | **Borrados** | Reemplazados por `bin/resumen-corrida.mjs` (que lee `evidence/<run_id>.json` y `fiber_castor`). |
| **Demos y simulaciones M0 (Opción A aprobada)** | | | | |
| `orchestor/bin/orchestor-demo-project.mjs` | Creaba un repositorio demo desechable para la interfaz B3 (42 líneas) | Nadie lo ejecutaba | **Borrado** | Se borró el script y se quitó su mención en `server/chat.mjs`. |
| `orchestor/src/m0-provider-preflight.mjs` y `orchestor/tests/m0-provider-preflight.test.mjs` | Preflight antiguo M0 para Codex sin subprocesos y su prueba (361 líneas) | Ningún módulo de producción lo importaba | **Borrados** | Reemplazado en producción por `missionPreflight()` en `server/live-runner.mjs`. |
| `orchestor/server/m0-demo.mjs`, `orchestor/src/m0-simulation-workflow.mjs`, `orchestor/tests/m0-simulation-workflow.test.mjs` y `orchestor/tests/m0-workflow-api.test.mjs` | Fábrica y flujo de simulación M0-F (`SIMULATED_EXECUTION_ONLY`) y sus pruebas (620 líneas) | Solo las rutas `/api/sessions/:id/m0/*` | **Borrados** | Se eliminaron los módulos, sus pruebas dedicadas, las rutas `/api/sessions/:id/m0/*` en `server/app.mjs` y el test de simulación en `tests/b3-api.test.mjs`. |
| **Scripts, servidor, motor y pruebas conservados (`orchestor/bin/`, `server/`, `src/`, `tests/`)** | | | | |
| `orchestor/bin/corrida-medida.sh`, `mutaciones-check.mjs`, `resumen-corrida.mjs`, `orchestor-api.mjs`, `orchestor.mjs`, `m1-c4-one-shot-launcher.mjs` | Herramientas de medición de Fiber → Castor, CLI local y servidor HTTP | Operador y suites de pruebas | **Conservados (`corrida-medida.sh` y `orchestor-api.mjs` editados)** | Base operativa y de verificación del motor. |
| `orchestor/server/*` (`live-runner.mjs`, `mission-orchestration.mjs`, `fiber-castor.mjs`, `experiment-replay.mjs`, `agy-provider.mjs`, `app.mjs`, `security.mjs`, `live-projects.mjs`, `workspace-store.mjs`, `draft-store.mjs`, `supervised-store.mjs`, `engine-view.mjs`, `bridge-inbox.mjs`, `chat.mjs`) | Núcleo de orquestación Fiber, proveedores, almacenes SQLite y servidor HTTP | Motor y pruebas en `server/*.test.mjs` y `tests/*.test.mjs` | **Conservados (`app.mjs`, `live-runner.mjs` y `chat.mjs` editados)** | Base de las Etapas 1 a 4 en Rust (`Weir To Rust.md`). |
| `orchestor/src/*` (`contracts.mjs`, `dag.mjs`, `m0-dag-scheduler.mjs`, `scope-audit.mjs`, `safe-git.mjs`, `git-worktrees.mjs`, `trusted-runner.mjs`, `isolation.mjs`, `providers.mjs`, `broker.mjs`, `state-store.mjs`, `executor.mjs`, `director.mjs`, `generative-director.mjs`, `execution-coordinator.mjs`, `provider-bridge.mjs`, `m1-c4-one-shot-launcher.mjs`) | Primitivas deterministas, Git seguro, auditoría de alcance y coordinadores | Motor y pruebas en `tests/*.test.mjs` | **Conservados** | Base de las Etapas 1 y 2 en Rust (`Weir To Rust.md`), incluido `src/execution-coordinator.mjs` con su prueba `tests/execution-coordinator.test.mjs`. |
| `orchestor/server/*.test.mjs` (6 archivos) y `orchestor/tests/*.test.mjs` (21 archivos + helpers y fixtures) | Suites de pruebas del motor, seguridad, proveedores y contratos | `node --test` | **Conservados (`agy-provider.test.mjs`, `mission-orchestration.test.mjs` y `b3-api.test.mjs` editados)** | En `mission-orchestration.test.mjs` se actualizó la prueba de la línea 950 para validar `evidence-mvp-real/candidates/chain.json` contra `evidence/79e410c6-3911-4f36-b9bd-1e907fc8e723.json` sin leer `frontend/`, y se reemplazó `execFileSync('git', ['-C', ...])` en `commitOffHead` por `provisionWorktree` + `createSafeGit` para cumplir la invariante estática `SI-09`. |

---

## 3. Resumen cuantitativo de lo eliminado

- **Archivos versionados eliminados:** **166 archivos** (**23.025 líneas eliminadas** frente a 19 líneas insertadas en los archivos ajustados).
  - **Commit 1 (`b215abd`):** 108 archivos visuales (`orchestor/frontend/`, `orchestor/design-references/`, `orchestor/castor-bocetos.html`, `orchestor/B3_CLAUDE_MASTER_PROMPT.md`, `orchestor/SHA256SUMS.txt`).
  - **Commit 2 (`6ee8696`):** 12 archivos de código muerto / MCP de Castor en implementadores / simulaciones M0 (`server/castor-mcp.mjs`, `server/castor-mcp.test.mjs`, `bin/run-con-castor.sh`, `bin/castor-resumen.mjs`, `server/castor-resumen.test.mjs`, `bin/orchestor-demo-project.mjs`, `src/m0-provider-preflight.mjs`, `tests/m0-provider-preflight.test.mjs`, `server/m0-demo.mjs`, `src/m0-simulation-workflow.mjs`, `tests/m0-simulation-workflow.test.mjs`, `tests/m0-workflow-api.test.mjs`).
  - **Commit 3 (`1fc1dee`):** 46 archivos de documentación histórica duplicada u obsoleta (`docs/` en la raíz, `idea de videos.md`, y docs viejos M0/M1/MySQL/`TOOLING_AND_FUTURE_IMPROVEMENTS.md` en `orchestor/docs/`).
- **Archivos/carpetas no versionados eliminados del disco:** `orchestor/frontend/node_modules/`, `orchestor/frontend/dist/`, `orchestor/frontend/tsconfig.tsbuildinfo`, `orchestor/mcp_config.json`, `orchestor/.DS_Store`, `orchestor/.claude/` y `orchestor/.serena/`.

---

## 4. Resultado final de las pruebas tras la limpieza

Ejecutadas desde `orchestor/` tras completar los cambios:

- **`node --test server/*.test.mjs`:** 71 pruebas en total → **68 aprobadas, 3 falladas** (únicamente las 3 fallas previas conocidas en `server/mission-orchestration.test.mjs`: pruebas 12, 23 y 25). La prueba actualizada de `evidence-mvp-real/candidates/chain.json` contra `evidence/79e410c6-3911-4f36-b9bd-1e907fc8e723.json` y la prueba de `extraExec`/`extraWrite` en `server/agy-provider.test.mjs` pasan sin errores.
- **`node --test tests/*.test.mjs`:** 180 pruebas en total → **177 aprobadas, 1 fallada, 2 omitidas** (únicamente la falla previa conocida en `tests/live-runner-reliability.test.mjs` y las 2 pruebas omitidas por entorno `SI-10`/`SI-11` en `tests/security-m0-integration.test.mjs`; `SI-09` pasa en verde).
