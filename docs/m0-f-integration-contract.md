# M0-F Scheduler Integration Contract

## Audited incompatibilities

The existing `ExecutionCoordinator.start()` provisions a Git worktree and
branch before invoking its injected runner. That is appropriate to its
single-task disposable-worktree contract, but is incompatible with M0-F's
simulation-only rule: M0-F must not perform Git integration or create a
worktree. Its simulated audit also currently reaches
`AWAITING_INTEGRATION_APPROVAL`; M0-F must not represent that as real
verification, audit approval, application, or integration.

`DagScheduler` validates Plan v2 and schedules deterministically, but has no
durable state or session ownership. M0-F supplies those concerns outside the
scheduler through a session-bound, atomic simulation store and injected fake
dispatcher. It does not alter the scheduler's provider-free boundary.

## M0-F boundary

The adapter accepts only a validated Plan v2, registered disposable project
base SHA, and its owning session. It persists scheduler checkpoints before a
fake dispatch is entered. A recovered `DISPATCHED`, `RUNNING`, or `VERIFYING`
task becomes `BLOCKED_RECOVERY`; it is never replayed automatically.

The dispatcher has no provider, shell, filesystem, or Git capability. Its
only successful result is a simulated completion with simulated verification.
The terminal workflow state is `WORKFLOW_SIMULATION_COMPLETED` and never
grants integration authority.

## Security findings

N1 and N2 remain unresolved; this simulation boundary does not enable a real
provider or relax `ISOLATION_UNAVAILABLE`. N7 is closed: `createApi` and the
session route do not accept or forward a dispatcher. Dispatcher doubles remain
available only when constructing the workflow directly in isolated unit tests.
