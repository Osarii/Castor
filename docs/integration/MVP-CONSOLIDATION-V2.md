# ORCHESTOR MVP Consolidation V2

**Status:** PASS for local operator use, with the residual limitations below.
**Date:** 2026-10-16
**Candidate:** `/Users/osariii/Documents/ORCHESTOR_MVP_INTEGRATION/orchestor`

## Baseline and provenance

- Source: `/Users/osariii/Documents/ORCHESTOR_MVP_LAB/orchestor`, working-tree state captured before integration; source commit `88e254409444864b3541f213a86b1dbe2bce1b05`.
- The source lab, Claude workspace, Antigravity workspace, credentials, and existing lab processes were not modified.
- Source application manifest digest (sorted path + SHA-256 list): `99c7a882a46f3c569109f85319b10e20e5887a08e0bcd28b3e316b9e386e8d57`.
- Candidate application manifest digest: `bd9c40eaa38ff8288c675d80e356fd2b198c2798c8eba7557e565aee3f688855`.
- Candidate is an independent Git linked worktree backed by `ORCHESTOR_MVP_INTEGRATION_ANCHOR`; no source symlinks are present.

Incoming patch hashes:

- Claude runtime: `0bdad96ca4f8870dbab79e8fd14035aada46659ca7ce024aa679b83a2d65a5a4`.
- Claude SI-09: `f9a7e02ca865dbc08af01d40a86202a37f30652fa09a0e9732fc95901890a97b`.
- Antigravity UX: `576da801d34a9352acb2c3e474ddacc8ef1bbe983f4c3d255c77d0fb8a243e5a`.

## Integrated contributions and conflicts

- Codex baseline was preserved, including generalized task creation, disposable projects, managed worktrees, both provider directions, SSE, receipts, and status contracts.
- Claude runtime integration: process-group ownership, SIGTERM → grace → SIGKILL escalation, group-emptiness confirmation, bounded `UNCONFIRMED` outcomes, shutdown waiting, receipt evidence, and the explicit no-VERIFIED-on-cancel guard.
- Claude SI-09 integration: manual initial Git metadata creation with exclusive writes; all subsequent Git operations remain through `safe-git`.
- Antigravity integration: history-safe workspace entry, immediate draft clearing and submission lock, optimistic user messages, reload/SSE recovery, project/provider persistence, invalid-session recovery, long-text wrapping, structured runtime evidence, and operator pairing UI. The patch was reconciled against the latest Codex files; dependency and hard-coded external screenshot/QA artifacts were not copied.
- No conflicting backend contract or invented event status was retained.

## Verification

### Backend

- `npm test`: **202 total, 200 passed, 0 failed, 2 skipped**, exit 0. The skips are the existing sandbox-gated SI-10/SI-11 tests (`ORCHESTOR_SECURITY_SANDBOX` not verified).
- `node --test server/live-projects.test.mjs`: **2/2 passed**, exit 0.
- `node --test --test-name-pattern=SI-09 tests/security-m0-integration.test.mjs`: **1/1 passed**, exit 0.
- `node --test tests/m1-c4-one-shot-launcher.test.mjs`: **5/5 passed**, exit 0.
- `node --test --test-timeout=200000 tests/live-runner-reliability.test.mjs tests/live-runner-api.test.mjs`: **26/26 passed**, exit 0.

### Frontend

- Vitest: **63/63 passed** across 7 files, exit 0.
- TypeScript: passed, exit 0.
- Production build: passed, exit 0; local Archivo and IBM Plex font assets were bundled.
- Existing Playwright smoke: **36/36 passed**, exit 0; no page or console errors.
- Font probe against the candidate Vite server: **23/23 local font requests HTTP 200**, no `/@fs` 403.

### Runtime cancellation

The fake-provider fixture suite covers SIGTERM-ignoring descendants, closed output pipes, leaked descendants, shutdown waiting, cancellation during final tests, bounded unconfirmed termination, concurrent runs, output limits, SSE closure, and unrelated-run isolation. It passed **26/26** with no surviving fixture descendants reported. No paid provider was used for negative lifecycle tests.

### Real browser workflows

- **Codex → Claude:** PASS. Receipt `ed699a77-2a39-408c-a7d3-0bf8539f3fba.json`; 10/10 final host tests; both CLI exits 0; termination `CONFIRMED`; no leaked descendants; changed files `src/inventory.js`, `tests/inventory.test.js`; Playwright page errors `[]`.
- **Claude → Codex:** PASS. Receipt `7ae6b86a-7fd9-4c2f-bb67-d3da1e953f95.json`; correction cycle observed; 19/19 final host tests; all four CLI invocations exited 0; termination `CONFIRMED`; no leaked descendants; changed files `src/expenses.js`, `tests/expenses.test.js`; Playwright page errors `[]`.
- Screenshots and Playwright reports are under `/Users/osariii/Documents/ORCHESTOR_MVP_INTEGRATION/evidence/`.

## Scope and residual limitations

- Scope violations in both real workflows: **none**.
- No official repository push, merge, deployment, or source-workspace mutation occurred.
- Browser cancellation was verified through the deterministic runtime/API fixtures rather than cancelling a paid provider; the UI contract prevents a cancelled run from displaying VERIFIED.
- SI-10/SI-11 remain intentionally skipped because the sandbox self-check is not enabled in this environment.
- `bin/orchestor-demo-project.mjs` retains its pre-existing direct Git bootstrap, outside SI-09's `src/` and `server/` scope; it is not used by disposable live-project creation.

## Exact startup command

From a clean terminal:

```sh
cd /Users/osariii/Documents/ORCHESTOR_MVP_INTEGRATION/orchestor && ORCHESTOR_DATA_DIR=/Users/osariii/Documents/ORCHESTOR_MVP_INTEGRATION/orchestor/.data npm --prefix frontend start
```

Open `http://127.0.0.1:4317/workspace`. This builds the candidate frontend and starts the candidate API/static server only.
