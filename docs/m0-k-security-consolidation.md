# M0-K security consolidation

## Integrated foundation

M0-K imports the M0-S3A `safe-git` and `scope-audit` foundation into the engine path only. The provider bridge and proposal validation now use a Git identity captured before provider execution, reject Git metadata changes, and inventory the worktree directly instead of trusting Git ignore or index state.

`durable-file.mjs` is deliberately not imported in this phase. No production caller used it in the audited source, and adopting it requires a coordinator lifecycle migration rather than a safe standalone addition.

## Coordinator follow-up (not implemented in M0-K)

`src/execution-coordinator.mjs` remains a separate, legacy simulated-workflow path. Before it can share authority with the engine or run real work, it must:

1. Replace its direct `execFileSync('git', ['-C', ...])` calls with `safe-git` bound to the identity captured at provisioning. The M0-S3A static invariant currently reports lines 6 and 15.
2. Replace `changed()` and `inScope()` with `auditWorktreeScope()` and reject a non-clean report, including ignored files, index-hidden changes, unsafe file types, deletions, nested Git metadata, and protected or sensitive paths.
3. Require `isolation.wrap`, create a fresh verification worktree from the validated patch, and invoke every verification command through that wrapper. It must never verify in the provider's live worktree.
4. Keep the coordinator simulation-only until it delegates to the single hardened engine launcher; an injected production runner must not be accepted by an M0 route.
5. Replace JSON overwrite-on-save and constructor recovery writes with a read-only constructor plus durable CAS/lock persistence. Persist authorization consumption before provisioning, retain recovery evidence, and keep a process-wide live-run registry so cancellation reaches the original abort signal.
6. Revalidate the persisted plan and recompute `plan_sha` on every load. Bind attempts, audits, and integration decisions to durable engine evidence; the current unkeyed self-consistent JSON seal is not authentication.

## Remaining M0-F risks

- **N1:** `DagScheduler.dispatch` may mark a task `COMPLETED` from a dispatcher return value. Real-mode completion must instead be derived from verified engine receipts after integration.
- **N2 / F6:** `m0-simulation-workflow` uses an unkeyed SHA-256 integrity value. It detects accidental corruption only; real-mode evidence needs authenticated, replay-verified state.

These items block real-provider execution. `verifyRuntimeIsolation()` remains fail-closed and is not modified by M0-K.
