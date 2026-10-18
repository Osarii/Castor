# MVP-REAL-INTEGRATION-001 — Expediente de integración (pre-E2E)

Fecha: 2026-10-18 · Rama `mvp-real-integration-001` · Worktree `~/Documents/ORCHESTOR_MVP_REAL_001` · Base `5465be14de8962f4f93b884ef91d137d4dfc807d`
Estado: **integración implementada y verificada localmente; E2E con proveedores reales NO ejecutado** (pendiente del segundo GO). No se declara MVP COMPLETE.

## Commits locales
- `e89b1f3` feat(mission): Antigravity provider and Supervisor/Auditor mission mode in LiveRunner
- `51030de` feat(mission-control): show real mission runs from runtime events
- (este expediente) docs(evidence)

## Archivos
Nuevos: `orchestor/server/agy-provider.mjs`, `orchestor/server/mission-orchestration.mjs`, `orchestor/frontend/src/components/m0-observability/live-run-adapter.ts`, pruebas `server/agy-provider.test.mjs`, `server/mission-orchestration.test.mjs`, `live-run-adapter.test.ts`.
Modificados: `orchestor/server/live-runner.mjs`, `orchestor/server/app.mjs`, `orchestor/frontend/src/lib/api.ts`, `orchestor/frontend/src/pages/chat-workspace.tsx`.
Evidencia: `evidence-mvp-real/agy-containment-canary.{mjs,json}`, `evidence-mvp-real/smoke/` (Playwright 36/36 y captura del modo misión).
Sin cambios: scheduler, broker, executor, safe-git, git-worktrees, scope-audit, contratos, `tests/`, el resto del frontend, ORCHESTOR_MVP_INTEGRATION, Project_Osari, configuración global, credenciales. `frontend/node_modules` es un enlace de solo lectura al existente (sin instalaciones).

## Arquitectura integrada (sin motor nuevo)
```
API /api/sessions/:id/runs {mode:"mission"}  (requiere código de operador)
  └─ LiveRunner.start → missionPreflight (habilitado por entorno, CODEX_HOME aislado, agy fijado por SHA-256)
       └─ DagScheduler (plan aprobado, tarea aprobada por el operador) → dispatcher → executeMission
            1. Claude Supervisor  — sesión nueva, solo lectura (plan, Read/Glob/Grep, sin MCP, sin persistencia) → plan JSON validado
            2. Codex CLI          — worktree propio, CODEX_HOME aislado, --sandbox workspace-write, --ignore-user-config, --ephemeral
               Antigravity CLI    — worktree propio, copia fijada, sandbox-exec (perfil propio), stream-json → estados
               → auditoría de alcance del motor por worktree (scope-audit existente)
            3. Motor: candidato = commit del motor con solo los archivos en alcance; huella inmutable; npm test real
            4. Claude Auditor     — sesión nueva, solo lectura, en el worktree del candidato → PASS / REPAIR / BLOCK
            5. REPAIR → solo al dueño de cada archivo, máx. 2 ciclos; hallazgo sin dueño → BLOCK
            6. Motor decide: VERIFIED solo con pruebas ≥1 y sin fallos + alcance limpio + candidato inmutable + PASS del Auditor
  └─ Eventos SSE (provenance RUNTIME) → Mission Control (live-run-adapter, is_simulated=false)
  └─ Evidencia JSON por ejecución: recibos con ejecutable, SHA-256, argv redactado, hash del prompt, cwd, exit, terminación, perfil sandbox
```

## Pruebas
| Suite | Resultado |
|---|---|
| `npm test` (tests/, incluye invariante SI-09) | 200/202, 2 omitidas por diseño (SI-10/SI-11) |
| `node --test server/*.test.mjs` | 15/15 |
| Frontend vitest | 68/68 (8 archivos) |
| TypeScript + `vite build` | OK |
| Playwright smoke existente (API real en 127.0.0.1:4327, sin proveedores) | 36/36 |
| Navegador: modo misión visible, estado de preparación honesto, sin errores de página | OK |
| Canarios de contención AGY (perfil final, sandbox-exec real) | 31/31 |

Las pruebas de misión usan dobles de prueba para los CLI; Git, worktrees, scope-audit, sandbox-exec y `npm test` son reales. No son criterio de aceptación del E2E.

## Aislamiento de Antigravity (verificado, sin inferencia)
Perfil `sandbox-exec` (sha256 `77bbe468…712a`), binario fijado `agy-fa85a90abded17bc` (SHA-256 `fa85a90a…294c`, firma Google LLC):
- Escritura: solo worktree del agente, `~/.gemini/antigravity-cli` (estado del CLI), tmp por ejecución y caché de usuario. Denegado: home, /tmp, `~/.gemini/config` (compartido con el IDE), binario fijado, `~/.local/bin/agy` (sin autoactualización silenciosa).
- Lectura denegada: `~/.ssh`, `~/.codex`, `~/.claude`, `~/.config`, `~/.aws`, `~/.gnupg`, `~/Documents` (salvo el worktree), Desktop, Downloads, perfiles de navegador/aplicaciones, estado del IDE.
- Ejecución: lista blanca (sistema, node/npm, agy fijado). Denegado: Serena, uv, codex, claude, cloudflared, navegadores, open, osascript, security, ssh/scp/sftp, sudo, launchctl, crontab, defaults.
- MCP: la configuración compartida no se modifica; agy la lee (`serena` listado) pero no puede ejecutarlo.
- **Autenticación:** agy obtiene su sesión del llavero ejecutando `/usr/bin/security` y escribiendo la caché de usuario. Sin autorización (`keychainCli=false`, predeterminado) la invocación falla cerrada ("Please sign in"). Con `ORCHESTOR_AGY_KEYCHAIN_CLI=1` `agy models` funciona dentro del sandbox (13 modelos, sin inferencia).
- `--sandbox` de agy se pasa pero no cuenta como protección. Herramientas expuestas por agy: 60 (no limitables por CLI); la contención es la del perfil del SO.

## Estado de los adaptadores
| Rol | Implementación | Estado |
|---|---|---|
| Claude Supervisor | `claude -p … --permission-mode plan --tools Read Glob Grep --no-session-persistence --strict-mcp-config` | Listo (sesión del operador, sin sandbox de SO, solo herramientas de lectura) |
| Codex CLI (implementador) | adaptador existente + `CODEX_HOME` aislado obligatorio | **BLOCKED** hasta que exista un CODEX_HOME aislado autenticado |
| Antigravity CLI (implementador) | `agy-provider.mjs` + sandbox-exec + stream-json | **BLOCKED** hasta autorizar el acceso de agy al llavero (`/usr/bin/security`) |
| Claude Auditor | sesión nueva de solo lectura sobre el candidato inmutable | Listo |
| Mission Control | `live-run-adapter.ts` + `chat-workspace.tsx` | Listo (verificado con eventos de runtime simulados en pruebas; pendiente de una ejecución real) |

## Bloqueos reales pendientes
1. **AGY-KEYCHAIN:** permitir `/usr/bin/security` dentro del sandbox deja que cualquier proceso del árbol de agy consulte elementos del llavero que confíen en esa herramienta (posibles tokens de otras CLI). Mitigación parcial: lista blanca de ejecución (sin ssh, open, osascript ni otras CLI) y lectura denegada de configuraciones de otras herramientas; `curl` y la red siguen disponibles. No eliminado.
2. **CODEX-HOME:** la condición del GO prohíbe el estado global de Codex para escritura. Requiere crear y autenticar un CODEX_HOME aislado (acción interactiva del operador). El intento anterior con un hogar aislado (M1) falló con "workspace routing discovery failed"; puede repetirse.
3. **Red:** ningún agente puede quedar sin red (necesitan su API); el contenido legible del worktree puede salir hacia el proveedor.
4. **Claude sin sandbox de SO:** Supervisor y Auditor no escriben (herramientas de lectura, modo plan), pero su herramienta Read no está confinada por el SO.
5. **Modelo de AGY:** el CLI no informa el modelo servido; el recibo solo puede registrar el solicitado (`--model`).

## Contrato para autorizar el primer E2E real
**Nombre:** `GO_MVP_REAL_001_FIRST_E2E`

Precondiciones del operador (antes de arrancar):
- P1 — CODEX_HOME aislado: `mkdir -m 700 ~/Documents/ORCHESTOR_MVP_REAL_001/codex-home && CODEX_HOME=~/Documents/ORCHESTOR_MVP_REAL_001/codex-home codex login` (interactivo, lo ejecuta el operador; no se copian credenciales).
- P2 — Autorización explícita del riesgo AGY-KEYCHAIN para ese proceso de API (`ORCHESTOR_AGY_KEYCHAIN_CLI=1`).
- P3 — Aceptación de Claude Supervisor/Auditor con la sesión normal del operador, solo lectura.

Arranque (desde `~/Documents/ORCHESTOR_MVP_REAL_001/orchestor`):
```sh
npm --prefix frontend run build && \
ORCHESTOR_API_PORT=4327 ORCHESTOR_DATA_DIR="$PWD/.data" \
ORCHESTOR_MISSION_ENABLED=1 ORCHESTOR_MISSION_IMPLEMENTERS=codex,antigravity \
ORCHESTOR_MISSION_CODEX_HOME="$HOME/Documents/ORCHESTOR_MVP_REAL_001/codex-home" \
ORCHESTOR_AGY_KEYCHAIN_CLI=1 node bin/orchestor-api.mjs
```
Operación: `http://127.0.0.1:4327/workspace` → chat → crear proyecto desechable `agent-history` → Modo «Misión» → emparejar con el código de la terminal → enviar el objetivo.

Objetivo propuesto (funcionalidad útil y verificable para Mission Control, en repositorio desechable):
> Implement `src/agent-history.js` exporting `agentHistory(events, agent)` that returns that agent's ORCHESTOR run events in chronological order as `{ at, phase, state, summary }` entries (ignoring other agents and unknown event types), and `summarizeAgent(events, agent)` returning `{ invocations, completed, failed, last_state }`. Add `node:test` tests in `tests/agent-history.test.js` covering ordering, filtering, failures and empty input.

Presupuesto:
- Invocaciones de proveedor: máximo **10** (1 Supervisor + 2 implementadores + 1 Auditor + 2 ciclos × 3); esperado 4.
- Tiempo por invocación: 15 min (configuración actual); cancelación manual si la misión supera 30 min.
- Reparaciones: máximo 2. Sin reintentos automáticos de invocaciones fallidas.
- Un solo E2E; ante FAILED/BLOCKED no se relanza sin otro GO.

Criterio COMPLETE: run `VERIFIED` con recibos de las 4+ invocaciones reales (ejecutable + SHA-256 + exit 0 + terminación CONFIRMED), alcance limpio, `npm test` ≥1 prueba sin fallos sobre el candidato inmutable, veredicto PASS del Auditor en sesión separada, y Mission Control mostrando la ejecución con procedencia RUNTIME. Expediente con base, candidato, diff, hashes, eventos, recibos y auditoría.

Alternativas si P1 o P2 no se autorizan: misión con un único implementador (`ORCHESTOR_MISSION_IMPLEMENTERS=antigravity` o `=codex`), resultado como mucho PARTIAL.
