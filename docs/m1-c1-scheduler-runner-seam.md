# M1-C.1 Scheduler–Runner Seam

Status: `READY FOR INTEGRATION REVIEW` — fake transport only; not provider-ready.

`TrustedRunnerDispatcher` is an explicit adapter between `DagScheduler` and a future trusted Linux runner. It does not start a VM, process a command, invoke a provider, perform Git operations, or alter the production dispatcher selection. The existing API still constructs only the simulation workflow and never accepts a dispatcher from a request.

## Interface

The injected adapter must implement `preflight(request)`, `execute(request)`, `status(request)`, `cancel({ execution_id })`, `cleanup(request)`, and `classifyRecovery({ execution_id })`. The generated request contains only session, plan/base SHA, execution ID, task/provider metadata, and validated write scope. It has no executable-command field.

Before `preflight`, the dispatcher validates the exact Plan v2 task plus operator authorization binding: `session_id`, `plan_sha`, `base_sha`, `task_id`, and `write_scope`. Scheduler dependency eligibility remains the scheduler's responsibility. A mismatch prevents runner contact.

## Status and evidence

Runner states map to existing scheduler states without adding a public scheduler machine: allocation/starting → `DISPATCHED`; running → `RUNNING`; verification pending/completed → `VERIFYING`; failed/timed out → `ESCALATED`; cancelled → `BLOCKED`; recovery required → `BLOCKED_RECOVERY`. The scheduler now explicitly preserves the last two outcomes rather than misclassifying cancellation as authorization failure or ambiguous recovery as a retryable failure.

Only a receipt with `status: COMPLETED` and `verification.status: VERIFIED_TRUSTED` completes a scheduler task. `NOT_EXECUTED`, `SIMULATED`, `PENDING`, `FAILED`, and `INCONCLUSIVE` never become a verification pass. A zero exit code is not represented as verification evidence. The deterministic test transport is labelled `FAKE_TEST_ONLY` and does not demonstrate provider or VM execution.

## Recovery and remaining dependency

Results are idempotent per scheduler-issued execution ID within the adapter process. Cleanup failure, malformed receipt, unavailable runner, and ambiguous recovery all fail closed. The scheduler's existing durable recovery converts uncertain `DISPATCHED`, `RUNNING`, and `VERIFYING` work to `BLOCKED_RECOVERY`; it does not replay it.

Durable runner-attempt storage, authenticated receipts, Linux runner attestation, and live cancellation containment remain pending the final Antigravity M1-B contract and validation. This seam intentionally does not import its incomplete runner implementation.
