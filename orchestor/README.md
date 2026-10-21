# ORCHESTOR engine — B2 + LiveRunner

ORCHESTOR has two separate execution paths. The generic B2 CLI validates approved disposable plans, provisions one task worktree and stops at `AWAITING_INFERENCE_APPROVAL`; its runtime isolation status is `ISOLATION_UNAVAILABLE`, so that path cannot invoke a model. The local API also exposes LiveRunner (`single`, `mission`, and `gravity-codex`) which can invoke real provider CLIs under per-agent macOS sandbox profiles and per-run containment checks when explicitly enabled and authorized.

State uses Node 22's built-in `node:sqlite` with WAL enabled. Node currently labels that module experimental; its API compatibility is checked by `orchestor doctor` and the test suite. A future release must reassess the API before upgrading Node.

All mutating commands require an explicit `--state` path and a disposable repository boundary. No command performs a remote Git operation, merge, cleanup, or retry.

## LiveRunner modes and operator controls

LiveRunner does not inherit the generic B2 launcher status. The API's `engine_generic_isolation` describes only B2; `implementer_containment` and `implementer_network` describe the provider profiles used by LiveRunner. Every run binds a disposable project and worktree, applies process-group containment, records provider receipts and requires operator pairing by default. `ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1` is a loopback-only local bypass; authentication, manifests and limits still apply.

| Mode | Flow | Enablement and limits |
|---|---|---|
| `single` | Selected Codex or Claude implements; the other provider audits read-only. | `ORCHESTOR_SINGLE_ENABLED=1`; isolated `ORCHESTOR_SINGLE_CODEX_HOME` (or `ORCHESTOR_MISSION_CODEX_HOME`); 6 provider invocations maximum, at most 2 repairs and 3 audits. |
| `mission` | Claude supervises; manifest-assigned Codex/Antigravity implement sequentially in separate worktrees; Claude audits. | `ORCHESTOR_MISSION_ENABLED=1`, `ORCHESTOR_MISSION_MANIFEST`, `ORCHESTOR_MISSION_IMPLEMENTERS`, isolated `ORCHESTOR_MISSION_CODEX_HOME`; S0 caps repairs at 2 and fixes the invocation and timeout budgets. |
| `gravity-codex` | Antigravity plans and audits; Codex implements in its assigned worktree. | `ORCHESTOR_MISSION_ENABLED=1`, `ORCHESTOR_GRAVITY_CODEX_MANIFEST`, isolated Codex home; S0 controls budgets. |

Additional mission controls are `ORCHESTOR_MISSION_MAX_REPAIRS`, `ORCHESTOR_MISSION_MAX_PROVIDER_INVOCATIONS`, `ORCHESTOR_AGY_KEYCHAIN_CLI=1`, `ORCHESTOR_AGY_MODEL`, and `ORCHESTOR_AGY_EFFORT`. Configured environment limits must match the manifest. The UI/API readiness endpoint exposes only status and fixed budgets; it never invokes a provider. A provider run requires the operator code before the worktree is created. Implementers run one after another; the engine checks each worktree against its S0 write scope before it assembles a candidate.

### LiveRunner containment and accepted limits

| Agent | OS profile and allowed writes | Read restrictions and network | Evidence / residual risk |
|---|---|---|---|
| Codex | `sandbox-exec`; per-run canary; own worktree, isolated `CODEX_HOME`, per-run temp and implementer cache. | Denies credential/config directories, source repository and sibling worktrees. Network permits DNS and outbound TCP 443 to any domain. | Runtime receipt includes profile SHA-256 and canary; real host evidence: `../evidence-mvp-real/implementer-containment-canary-1792470861590.json`. Accepted risk: HTTPS is not domain-restricted. |
| Claude | `sandbox-exec`; per-run implementer profile for writes; auditor uses a read-only system profile; per-run temp/cache. | Denies credential/config directories and sibling worktrees; default network policy remains available. Claude's user cache is writable. | Implementer runtime receipt includes profile SHA-256 and per-run canary; read-only audit receipt includes profile SHA-256 but has no per-run canary. Host canary evidence above. Accepted risk: user-cache writes. |
| Antigravity | `sandbox-exec`; own worktree, pinned CLI state and temp; pinned executable hash. | Reads of credentials and other projects denied. Default networking remains available. `/usr/bin/security` is denied unless `ORCHESTOR_AGY_KEYCHAIN_CLI=1`, which permits keychain CLI access. | Existing host canary: `../evidence-mvp-real/agy-containment-canary.json`; the current LiveRunner path does not run a canary for each Antigravity invocation. Accepted risk when enabled: processes can query keychain items that trust `/usr/bin/security`. |

Other known limits: sandbox profiles deny writes to the source repository's `.git`, which can break provider Git operations; run state is memory-only and disappears when the API restarts, while evidence JSON is persisted. `../evidence-mvp-real/MVP_REAL_001_INTEGRATION.md` is a historical pre-E2E report and does not describe the current LiveRunner contract; treat its claims as historical evidence only.

## B5-A offline Director path

`POST /api/sessions/:id/generative-drafts` accepts only the explicitly authorized `offline_fixture` mode. It binds the objective, specification SHA-256, provider/model selection, planning budget, attempt ID, and selected disposable project's Git SHA (when present); it then validates the fixture response with the existing Plan v2 and DAG contracts and saves a private draft. Provider invocations remain zero. Any other mode returns `ORCH_M05B5_INFERENCE_DISABLED`.

On this macOS host, `verifyRuntimeIsolation()` returns `ISOLATION_UNAVAILABLE`: no host-enforced isolation proof exists for filesystem, sibling-worktree, credential, network, child-process, cancellation, and cleanup boundaries. Consequently B5-A does not start Codex or Claude. B5-B requires a separately demonstrated launcher with those canary proofs before a real authorized inference can be enabled.

## Local MVP quick-start (Mission Control, verified multi-agent flow)

Mission mode runs real providers: Claude Supervisor → ORCHESTOR → Codex + Antigravity → Claude Auditor. ORCHESTOR fixes the S0 (agents, files, limits) from a manifest and runs acceptance itself (`node --test` in its test sandbox). Use the ORCHESTOR branch `mvp-mc-insights-001`: its live run view also shows phase durations and the per-agent Markdown summary. The latest verified run is `737c543a-f142-4e3f-9f98-410bee24d295` (`evidence/737c543a-….json`).

1. **Project branch.** In the disposable project repository `.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo`, check out `mvp-integration-003` (candidate `caec839` of that run; `main` stays at `57e9176`). The working tree must be clean, because a manifest binds the mission to that exact base. If the repository is lost, rebuild its whole history (`57e9176 → 09b8df4 → 50c963c → caec839`, plus `mvp-mc-insights-001`) from the tracked patches alone, running this from this directory (`orchestor/`):
   ```sh
   node ../evidence-mvp-real/candidates/rebuild-chain.mjs --keep /path/to/new-empty-dir   # prints ok: true when every commit SHA matches
   ```
   `candidates/chain.json` lists the order, and each export's `candidate.json` records its patch SHA-256.
2. **Manifest.** `evidence-mvp-real/E2E_MANIFEST_006.json` is pinned to `caec839` (Codex → `src/mission-control-events.js`, Antigravity → `src/run-insights.js`, each with its test). Run it only with a Director GO. Manifests 001–005 are historical: 001–004 have older bases, and 005's objective exceeds the 1200-character plan limit, so preflight refuses it.
3. **Build the UI** (needed after a fresh checkout, since `frontend/dist` is not tracked): `npm --prefix frontend run build`.
4. **Start the API** from this directory. Choose your own operator code (format `ABCD-EFGH`, at least 4 distinct characters). It is set only for this process: it is not exported, not stored, and the server never prints it.
   ```sh
   printf 'Operator code (ABCD-EFGH): '; read -rs code; echo   # works in zsh and bash; nothing is echoed
   ORCHESTOR_OPERATOR_CODE="$code" ORCHESTOR_API_PORT=4327 ORCHESTOR_DATA_DIR="$PWD/.data" \
   ORCHESTOR_MISSION_ENABLED=1 ORCHESTOR_MISSION_IMPLEMENTERS=codex,antigravity \
   ORCHESTOR_MISSION_CODEX_HOME="$HOME/Library/Application Support/ORCHESTOR/mvp-real-001/codex-home" \
   ORCHESTOR_MISSION_MANIFEST="$PWD/../evidence-mvp-real/E2E_MANIFEST_006.json" \
   node bin/orchestor-api.mjs; unset code
   ```
   Codex uses only the isolated, already authenticated `CODEX_HOME` above.
5. **Mission Control.** Open `http://127.0.0.1:4327/workspace` and open the chat. Set *Modo de ejecución* to *Misión*. Check the *Misión S0* panel (objective, project, agent → files, limits, preflight `READY`), then press **Iniciar misión S0**. When asked, type your operator code: the mission starts once pairing succeeds. The live Mission Control panel shows the real runtime events, receipts and result.

**Local tests without the operator code (opt-in).** Prefix the start command with `ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1` (for example `ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1 ORCHESTOR_API_PORT=4327 … node bin/orchestor-api.mjs`, without `ORCHESTOR_OPERATOR_CODE`).
- It applies only to that process, and only on loopback. Any other value, or a non-loopback bind address or origin, stops the server at startup.
- It removes only the operator code step (pairing) for mission start, cancel and engine approvals. Host and Origin checks, the browser cookie, CSRF, provider authentication, S0, limits and acceptance are unchanged.
- The banner and Mission Control show "Código de operador DESACTIVADO". Never use it for a shared or deployed server.

**Antigravity keychain access.** Antigravity authenticates only through its existing keychain session. `ORCHESTOR_AGY_KEYCHAIN_CLI=1` lets it read that session from inside its sandbox, which also lets processes in agy's tree query other keychain items that trust `/usr/bin/security`.
- Add it to the start command above (never export it) only for a specifically authorized Antigravity run.
- Restart the API without it afterwards.
- Without it, preflight still shows `READY`, but the Antigravity invocation fails closed ("Please sign in").

Runs live in the API process: after a restart the live view is gone, but `evidence/<run_id>.json` keeps the full record.
