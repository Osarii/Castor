# M0-D Automated Scheduler Contract

`DagScheduler` schedules a validated, approved `orchestor.plan/v2` in deterministic plan order. It does not launch a process, call a provider, write state, grant approval, or integrate Git changes.

## API

```js
const scheduler = new DagScheduler({
  plan,
  dispatcher: { dispatch: async request => result },
  requiresApproval: task => boolean, // optional; defaults to false
  retries: 0,                         // optional; disabled by default
  state                               // optional prior snapshot
});

scheduler.approvePlan({ status: 'APPROVED', plan_sha });
await scheduler.run();
// If policy requires it:
scheduler.approveTask(taskId, { status: 'APPROVED', plan_sha, task_id: taskId });
await scheduler.run();
```

The dispatcher is the sole execution boundary. It receives `{ task, execution_id, attempt, approval }` and must return `{ execution_id?, status: 'COMPLETED', verification: { ok: true } }` to complete a task. `UNAUTHORIZED` blocks immediately; any other non-completed result is escalated after the configured bounded retry count. A verification result other than `ok: true` blocks immediately.

M0-C should adapt `ExecutionCoordinator` behind this interface. The adapter must persist `scheduler.snapshot()` after every call and translate coordinator outcomes to the result above. It must never treat coordinator preparation, authorization, or an ambiguous restart as successful completion.

## Lifecycle and recovery

```mermaid
stateDiagram-v2
  PLAN_APPROVED --> TASK_READY
  TASK_READY --> TASK_DISPATCHED
  TASK_DISPATCHED --> TASK_RUNNING
  TASK_RUNNING --> TASK_VERIFYING
  TASK_VERIFYING --> TASK_COMPLETED: verification ok
  TASK_COMPLETED --> NEXT_TASK_READY
  NEXT_TASK_READY --> TASK_READY
  TASK_VERIFYING --> BLOCKED: verification failed
  TASK_READY --> AWAITING_APPROVAL: human approval required
  TASK_DISPATCHED --> BLOCKED_RECOVERY: restart or uncertainty
```

On restoration, `DISPATCHED`, `RUNNING`, and `VERIFYING` become `BLOCKED_RECOVERY`; they are never retried automatically. A completed dependency is the only condition that makes a dependent task ready. Independent tasks remain eligible in their Plan v2 array order.

## Events

Every event includes `task_id` and scheduler-created `execution_id`: `TASK_READY`, `TASK_DISPATCHED`, `TASK_STARTED`, `TASK_VERIFYING`, `TASK_COMPLETED`, `NEXT_TASK_READY`, `TASK_BLOCKED`, `VERIFICATION_FAILED`, and `WORKFLOW_COMPLETED`. The workflow event identifies the final Plan v2 task execution. Events contain scheduler state only—never invented provider evidence.

## Security boundary

This module validates Plan v2 and its DAG using the existing contracts. It has no provider, shell, filesystem, Git, MCP, or authorization implementation. An M0-C adapter remains responsible for existing isolation checks and for durable, authenticated evidence.
