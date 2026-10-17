# M1-C.1b — Durable Execution Journal and Recovery

## Gap analysis

`M0SimulationWorkflow` already persists a sealed, atomically-renamed scheduler snapshot. `DagScheduler` already converts `DISPATCHED`, `RUNNING`, and `VERIFYING` tasks to `BLOCKED_RECOVERY` after restart. The M1-C.1 trusted-runner seam previously kept its attempt cache only in memory and did not persist receipt binding, cleanup evidence, or the exact runner lifecycle.

This change extends the existing scheduler snapshot. It adds no database, production dispatcher, provider call, VM action, or Lima dependency.

## Contract

The trusted dispatcher writes a bounded journal record through the scheduler checkpoint at these phases:

```text
AUTHORIZED → PREPARING → DISPATCHING → RUNNING → RESULT_RECEIVED → VERIFYING → COMPLETED
```

Each record persists the session, workflow/plan identity, plan SHA, approved base SHA, task and attempt IDs, optional configured runner identity, approved write scopes, phase timestamp, terminal outcome, verification state, cleanup state, and recovery classification. Receipt evidence is optional text capped at 4 KiB; credentials, environment variables, and unbounded output are never journaled.

On restore, every nonterminal journal phase is `BLOCKED_RECOVERY`; the scheduler does not call the dispatcher again. A terminal journal still records verification and cleanup independently, so an exit result cannot create a successful task without trusted verification and confirmed cleanup.

## Receipt boundary

Receipts bind execution and attempt IDs, session, task, plan/base SHA, scopes, optional configured runner identity, status, and a constrained verification claim. A `VERIFIED_TRUSTED` claim requires the supported `INDEPENDENT_VERIFIER` mechanism. A differing terminal receipt observed through runner status is rejected as a conflict. Cancellation racing with an otherwise successful receipt is recovery-required until cancellation containment is evidenced.

The adapter boundary is not cryptographic attestation. It authenticates only as far as the injected trusted adapter implementation does; Lima's eventual protocol must supply its own authenticated transport/attestation before that claim can become stronger.

## Compatibility

The adapter remains transport-neutral and fake-only in this repository. It receives the same identity-only request and may optionally return its observed terminal receipt from `status()`. Antigravity can implement the six existing adapter methods without Lima-specific assumptions in this scheduler layer.

## Validation

Deterministic fake tests cover successful lifecycle/dependency release, malformed and stale receipts, scope/identity mismatch, duplicate identical and conflicting receipts, all restart journal phases, timeout/lost-runner outcomes, cancellation race, cleanup failure, and blocked dependents. No real runner, VM, provider, credential, or production dispatcher is exercised.
