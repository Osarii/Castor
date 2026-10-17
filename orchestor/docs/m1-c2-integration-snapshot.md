# M1-C.2 Offline Integration Snapshot

Status: `READY FOR DIRECTOR REVIEW` — fake Lima transport only; production Lima and all provider execution remain disabled.

## Immutable Antigravity source inventory

Read-only source files and SHA-256 recorded before integration:

- `infra/lima/runner-transport.mjs`: `63e223bd86f177216d7d5b22fe44baa1b9b58c37f0eda35c0b5d2895965cd69b`
- `infra/lima/runner-controller.mjs`: `8d1c95fe248dc3e81a4ffe7b4caa3e7f30900f3ab43c85f4dc817c1f15ff9b47`
- `infra/lima/trusted-runner-adapter.mjs`: `79af622dab691ab8dcc6b1ce08c8313e48350d5f3b128c8b20b4fb4a11f4a0b1`
- `infra/lima/guest-supervisor.sh`: `b8bc97546e5a17123f7de8cfc4e61321653737cfb87be4d785058d06e2e6c71f`

No Antigravity file was modified or merged.

## Contract reconciliation

`LimaCanaryAdapter` calls Antigravity's host-controller lifecycle shape through an injected `TESTED_WITH_FAKE_LIMA` controller. Scheduler identity and durable journal remain owned by `TrustedRunnerDispatcher` and `DagScheduler`; this layer has no scheduler state or persistence.

Antigravity's configurable `benignCommand` (`node -e`) is not accepted. The only execution payload is immutable `ORCHESTOR_CANARY_V1` (`echo ORCHESTOR_CANARY_V1`). A receipt is bound to session, task, attempt, plan/base SHA, scope, and an attempt-bound runner ID. Independent verification recomputes fixture evidence and never accepts an exit code as trusted verification. Cleanup failure stays recovery-required through the existing dispatcher.

The expected receipt has exactly the established receipt fields: `execution_id` and `attempt_id` equal `<task>:<attempt>`; the approved `session_id`, `plan_sha`, `base_sha`, `task_id`, and `authorized_scopes`; `runner_id` `lima-canary:<session>:<task>:<attempt>`; `status` `COMPLETED`; transport `TESTED_WITH_FAKE_LIMA`; fixture-bound evidence; and only then `verification` `{ status: VERIFIED_TRUSTED, mechanism: INDEPENDENT_VERIFIER }`.

## One live benign canary, after Director approval

1. Verify the four source hashes above and use a controller configured for one newly generated instance identity: `orchestor-<session>-<task>-<attempt>-<nonce>`.
2. Build the approved Plan v2 with the fixed `ORCHESTOR_CANARY_V1` task and approve the exact plan/base SHA and task scope.
3. Run exactly `echo ORCHESTOR_CANARY_V1`; expect a receipt bound to that task/attempt/plan/base/scope and independent verification `VERIFIED_TRUSTED`.
4. Record the final durable journal with `cleanup_status: CONFIRMED`; independently query Lima to prove that exact instance is absent, while unrelated VMs remain untouched.
5. On timeout, cancellation uncertainty, wrong/stale receipt, verification failure, or cleanup failure: retain/quarantine the instance as applicable, mark `RECOVERY_REQUIRED`/`BLOCKED_RECOVERY`, do not release dependents, and recover only through explicit operator review. Never retry an ambiguous attempt.
