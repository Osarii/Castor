# ORCHESTOR engine — M0.5-B1

This generic local CLI validates and persists approved disposable plans, provisions one isolated task worktree, and stops at `AWAITING_INFERENCE_APPROVAL`. It has no provider adapter and cannot invoke a model.

State uses Node 22's built-in `node:sqlite` with WAL enabled. Node currently labels that module experimental; its API compatibility is checked by `orchestor doctor` and the test suite. A future release must reassess the API before upgrading Node.

All mutating commands require an explicit `--state` path and a disposable repository boundary. No command performs a remote Git operation, merge, cleanup, or retry.

## B5-A offline Director path

`POST /api/sessions/:id/generative-drafts` accepts only the explicitly authorized `offline_fixture` mode. It binds the objective, specification SHA-256, provider/model selection, planning budget, attempt ID, and selected disposable project's Git SHA (when present); it then validates the fixture response with the existing Plan v2 and DAG contracts and saves a private draft. Provider invocations remain zero. Any other mode returns `ORCH_M05B5_INFERENCE_DISABLED`.

On this macOS host, `verifyRuntimeIsolation()` returns `ISOLATION_UNAVAILABLE`: no host-enforced isolation proof exists for filesystem, sibling-worktree, credential, network, child-process, cancellation, and cleanup boundaries. Consequently B5-A does not start Codex or Claude. B5-B requires a separately demonstrated launcher with those canary proofs before a real authorized inference can be enabled.
