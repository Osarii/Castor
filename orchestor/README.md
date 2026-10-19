# ORCHESTOR engine — M0.5-B1

This generic local CLI validates and persists approved disposable plans, provisions one isolated task worktree, and stops at `AWAITING_INFERENCE_APPROVAL`. It has no provider adapter and cannot invoke a model.

State uses Node 22's built-in `node:sqlite` with WAL enabled. Node currently labels that module experimental; its API compatibility is checked by `orchestor doctor` and the test suite. A future release must reassess the API before upgrading Node.

All mutating commands require an explicit `--state` path and a disposable repository boundary. No command performs a remote Git operation, merge, cleanup, or retry.

## B5-A offline Director path

`POST /api/sessions/:id/generative-drafts` accepts only the explicitly authorized `offline_fixture` mode. It binds the objective, specification SHA-256, provider/model selection, planning budget, attempt ID, and selected disposable project's Git SHA (when present); it then validates the fixture response with the existing Plan v2 and DAG contracts and saves a private draft. Provider invocations remain zero. Any other mode returns `ORCH_M05B5_INFERENCE_DISABLED`.

On this macOS host, `verifyRuntimeIsolation()` returns `ISOLATION_UNAVAILABLE`: no host-enforced isolation proof exists for filesystem, sibling-worktree, credential, network, child-process, cancellation, and cleanup boundaries. Consequently B5-A does not start Codex or Claude. B5-B requires a separately demonstrated launcher with those canary proofs before a real authorized inference can be enabled.

## Local MVP quick-start (Mission Control, verified multi-agent flow)

Mission mode runs real providers: Claude Supervisor → ORCHESTOR → Codex + Antigravity → Claude Auditor. ORCHESTOR fixes the S0 (agents, files, limits) from a manifest and runs acceptance itself (`node --test` in its test sandbox). The verified reference run is `7674515b-b9fc-4f53-821c-b8bafe867d28` (`evidence/7674515b-….json`).

1. **Project branch.** In the disposable project repository `.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo`, check out `mvp-integration-002` (candidate `50c963c` of that run; `main` stays at `57e9176`). The working tree must be clean, because a manifest binds the mission to that exact base. To rebuild the branch from `09b8df4`:
   ```sh
   git switch -c mvp-integration-002 09b8df4ee08dcca81b1eafd9e34093bb1ee184e4
   GIT_COMMITTER_NAME="ORCHESTOR Engine" GIT_COMMITTER_EMAIL=engine@orchestor.invalid \
     git am --committer-date-is-author-date ../../../../../evidence-mvp-real/candidates/7674515b/candidate-50c963c.patch
   git rev-parse HEAD   # must print 50c963c25ec5381450249b9d6bf0508ced925810
   ```
   Check the patch first against `candidates/7674515b/candidate.json`, which records its SHA-256.
2. **Manifest.** `evidence-mvp-real/E2E_MANIFEST_004.json` is pinned to that base. It is prepared only: run it only with a Director GO.
3. **Build the UI** (needed after a fresh checkout, since `frontend/dist` is not tracked): `npm --prefix frontend run build`.
4. **Start the API** from this directory. Choose your own operator code (format `ABCD-EFGH`, at least 4 distinct characters). It is set only for this process: it is not exported, not stored, and the server never prints it.
   ```sh
   printf 'Operator code (ABCD-EFGH): '; read -rs code; echo   # works in zsh and bash; nothing is echoed
   ORCHESTOR_OPERATOR_CODE="$code" ORCHESTOR_API_PORT=4327 ORCHESTOR_DATA_DIR="$PWD/.data" \
   ORCHESTOR_MISSION_ENABLED=1 ORCHESTOR_MISSION_IMPLEMENTERS=codex,antigravity \
   ORCHESTOR_MISSION_CODEX_HOME="$HOME/Library/Application Support/ORCHESTOR/mvp-real-001/codex-home" \
   ORCHESTOR_MISSION_MANIFEST="$PWD/../evidence-mvp-real/E2E_MANIFEST_004.json" \
   node bin/orchestor-api.mjs; unset code
   ```
   Codex uses only the isolated, already authenticated `CODEX_HOME` above.
5. **Mission Control.** Open `http://127.0.0.1:4327/workspace` and open the chat. Set *Modo de ejecución* to *Misión*. Check the *Misión S0* panel (objective, project, agent → files, limits, preflight `READY`), then press **Iniciar misión S0**. When asked, type your operator code: the mission starts once pairing succeeds. The live Mission Control panel shows the real runtime events, receipts and result.

**Antigravity keychain access.** Antigravity authenticates only through its existing keychain session. `ORCHESTOR_AGY_KEYCHAIN_CLI=1` lets it read that session from inside its sandbox, which also lets processes in agy's tree query other keychain items that trust `/usr/bin/security`.
- Add it to the start command above (never export it) only for a specifically authorized Antigravity run.
- Restart the API without it afterwards.
- Without it, preflight still shows `READY`, but the Antigravity invocation fails closed ("Please sign in").

Runs live in the API process: after a restart the live view is gone, but `evidence/<run_id>.json` keeps the full record.
