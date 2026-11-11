# ORCHESTOR (Fiber) — Local Mission Engine

## Local MVP quick-start (verified multi-agent flow)

Mission mode runs real providers: Claude Supervisor → ORCHESTOR → Codex + Antigravity → Claude Auditor. ORCHESTOR fixes the S0 (agents, files, limits) from a manifest and runs acceptance itself (`node --test` in its test sandbox). The latest verified run on manifest 006 is `79e410c6-3911-4f36-b9bd-1e907fc8e723` (`evidence/79e410c6-….json`, candidate `7a4fe1b`).

1. **Project branch.** In the disposable project repository `.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo`, check out `mvp-integration-003` (candidate `caec839` of that run; `main` stays at `57e9176`). The working tree must be clean, because a manifest binds the mission to that exact base. If the repository is lost, rebuild its whole history (`57e9176 → 09b8df4 → 50c963c → caec839`, plus `mvp-mc-insights-001`) from the tracked patches alone, running this from this directory (`orchestor/`):
   ```sh
   node ../evidence-mvp-real/candidates/rebuild-chain.mjs --keep /path/to/new-empty-dir   # prints ok: true when every commit SHA matches
   ```
   `candidates/chain.json` lists the order, and each export's `candidate.json` records its patch SHA-256.
2. **Manifest.** `evidence-mvp-real/E2E_MANIFEST_006.json` is pinned to `caec839` (Codex → `src/mission-control-events.js`, Antigravity → `src/run-insights.js`, each with its test). Run it only with a Director GO. Manifests 001–005 are historical: 001–004 have older bases, and 005's objective exceeds the 1200-character plan limit, so preflight refuses it.
3. **Start the API** from this directory. Choose your own operator code (format `ABCD-EFGH`, at least 4 distinct characters). It is set only for this process: it is not exported, not stored, and the server never prints it.
   ```sh
   printf 'Operator code (ABCD-EFGH): '; read -rs code; echo   # works in zsh and bash; nothing is echoed
   ORCHESTOR_OPERATOR_CODE="$code" ORCHESTOR_API_PORT=4327 ORCHESTOR_DATA_DIR="$PWD/.data" \
   ORCHESTOR_MISSION_ENABLED=1 ORCHESTOR_MISSION_IMPLEMENTERS=codex,antigravity \
   ORCHESTOR_MISSION_CODEX_HOME="$HOME/Library/Application Support/ORCHESTOR/mvp-real-001/codex-home" \
   ORCHESTOR_MISSION_MANIFEST="$PWD/../evidence-mvp-real/E2E_MANIFEST_006.json" \
   node bin/orchestor-api.mjs; unset code
   ```
   Codex uses only the isolated, already authenticated `CODEX_HOME` above.

**Local tests without the operator code (opt-in).** Prefix the start command with `ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1` (for example `ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1 ORCHESTOR_API_PORT=4327 … node bin/orchestor-api.mjs`, without `ORCHESTOR_OPERATOR_CODE`).
- It applies only to that process, and only on loopback. Any other value, or a non-loopback bind address or origin, stops the server at startup.
- It removes only the operator code step (pairing) for mission start, cancel and engine approvals. Host and Origin checks, the browser cookie, CSRF, provider authentication, S0, limits and acceptance are unchanged.
- The server banner reports "Código operador DESACTIVADO". Never use it for a shared or deployed server.

**Antigravity keychain access.** Antigravity authenticates only through its existing keychain session. `ORCHESTOR_AGY_KEYCHAIN_CLI=1` lets it read that session from inside its sandbox, which also lets processes in agy's tree query other keychain items that trust `/usr/bin/security`.
- Add it to the start command above (never export it) only for a specifically authorized Antigravity run.
- Restart the API without it afterwards.
- Without it, preflight still shows `READY`, but the Antigravity invocation fails closed ("Please sign in").

Runs live in the API process: after a restart the live view is gone, but `evidence/<run_id>.json` keeps the full record.

## Ejecución de pruebas

El ejecutor oficial de pruebas es `node --test tests/*.test.mjs` y `node --test server/*.test.mjs` (Node 22).

> **Nota:** `bun test` da ~34 fallos falsos por SQLite WAL y hooks de módulos; debe utilizarse el ejecutor oficial con Node 22.

