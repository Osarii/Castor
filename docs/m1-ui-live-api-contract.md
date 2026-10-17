# M1 UI live-API contract

**Audit status:** read-only analysis, 2026-10-15. Sources inspected: consolidation backend at `399378b2a1abb2a553636c460d6b43a395494a6c`, Claude UI worktree at the same base, and the Antigravity worktree. No source or test was changed.

## Decision

Mission Control cannot truthfully be switched from fixtures to a **live execution dashboard** today. The only API payload structurally compatible with the Claude UI's workflow graph is the M0 workflow API, and it is explicitly a simulation (`mode: "SIMULATED"`, `provider_invocations: 0`). It may replace fixtures only when the UI carries a persistent **SIMULATED DATA** label.

The existing B2 project API exposes real persisted engine state and SHA-bound plan approval, but does not expose a unified workflow snapshot, task-event stream, execution-attempt history, runner telemetry, cancellation state, or recovery actions. Do not combine its project state with simulated task data and call the result live.

## Security and transport contract

All routes are same-origin loopback routes. Every API response is JSON, `Cache-Control: no-store`; failures have the shape:

```json
{ "error": { "code": "MACHINE_CODE", "message": "Public Spanish message" } }
```

`GET /api/bootstrap` issues/retains an HttpOnly, `SameSite=Strict`, `/api`-scoped `orch_cid` cookie and returns `{ csrf, paired, operator_actions }`. All authenticated reads require that cookie. All mutations additionally require:

- allowed `Origin`, same host, and no cross-site fetch;
- `Content-Type: application/json`;
- `X-Orchestor-CSRF` equal to the bootstrap token;
- a JSON object body (normally <=16 KiB; draft routes have a bounded larger limit).

Sensitive actions additionally require browser-local pairing via `POST /api/pair`: M0 approval/start/cancel, project plan approval, project `next`, and project `verify`. Pairing is not a durable server-wide credential. The current `frontend/src/lib/api.ts` already implements same-origin credentials, bootstrap, CSRF headers, an abort timeout, and one bootstrap retry after `CSRF_REJECTED`/`CLIENT_REQUIRED`; extend that client rather than creating another API layer.

Common failures are `401 CLIENT_REQUIRED`, `403 ORIGIN_REQUIRED|CSRF_REJECTED|PAIRING_REQUIRED`, `404` for missing or non-owned session, `409` for stale/refused state, `422` for invalid workflow/project input, and `500 ORCH_M05B3_UNEXPECTED` for unexpected server errors. The server also emits `421 HOST_REJECTED`, `415 JSON_REQUIRED`, `413 BODY_TOO_LARGE`, `408 BODY_TIMEOUT`, and `405 METHOD_NOT_ALLOWED` where applicable.

## Verified route inventory

Availability below means present in `feature/m0-consolidation` at the audited SHA. `cookie` means client cookie required; `csrf` means the mutation requirements above; `paired` means operator pairing too.

| Capability | Method and exact path | Auth / request | Success response and error behavior | Availability |
|---|---|---|---|---|
| Bootstrap | `GET /api/bootstrap` | none; establishes cookie | `{csrf, paired, operator_actions}`; host/origin guard still applies | Implemented |
| Health / disconnected detection | `GET /api/health` | none | `{status:"OK", engine_checkpoint, provider_invocations:0}` | Implemented |
| Project inventory | `GET /api/overview` | cookie | `{isolation, providers, projects, registry_error, sessions}`; project summaries only | Implemented |
| One project state | `GET /api/projects/:projectId` | cookie | `{project}` from B2 state: plan, hashes, approval, task states, attempts, DAG waves, receipts, repo availability | Implemented |
| Select project for a session | `PUT /api/sessions/:id/project` | cookie + csrf; `{project_id: string \| null}` | `{session, project}`; unknown project 404 | Implemented |
| Session open/recover | `POST /api/sessions/open` | cookie + csrf; `{}` | `201 CREATED` or `200 RECOVERED`, `{outcome, session, grants:[], provider_invocations:0}` | Implemented |
| Session detail / activity | `GET /api/sessions/:id` | cookie | `{session, messages, objectives, events, project}`; last 200 session events, timestamps included | Implemented |
| Draft list/detail | `GET /api/sessions/:id/drafts`; `GET /api/sessions/:id/drafts/:draftId` | cookie | `{drafts}` or `{draft}`; plan lives in a VALID draft | Implemented |
| Create/import plan | `POST /api/sessions/:id/drafts`; `POST /api/sessions/:id/drafts/import` | cookie + csrf; `{objective,specification}` or `{plan}` | `201 {draft, provider_invocations:0}`; validates Plan v2 | Implemented |
| SHA-bound B2 plan approval | `POST /api/projects/:projectId/approve-plan` | cookie + csrf + paired; `{plan_sha,base_sha,token,session_id?}` | `{receipt, project, provider_invocations:0}`; engine refusal maps to 409 or 422. Exact `plan_sha`, `base_sha`, and authorization token are required. | Implemented |
| B2 scheduling / verification step | `POST /api/projects/:projectId/next`; `POST /api/projects/:projectId/verify` | cookie + csrf + paired; `{session_id?}` | `{result, project, provider_invocations:0}`; state is only refreshed in returned project | Implemented |
| M0 workflow snapshot | `GET /api/sessions/:id/m0/workflow?draft_id=:draftId` | cookie | `{workflow: M0WorkflowSnapshot \| null, provider_invocations:0}`. Snapshot is sealed/persisted but **always simulated**. Corrupt state is 409. | Implemented, simulated only |
| M0 prepare/approve/start | `POST /api/sessions/:id/m0/workflow/prepare`; `/approve`; `/start` | cookie + csrf + paired; `{draft_id}`; approval also `{plan_sha,base_sha}` | `201/200 {workflow, provider_invocations:0}`. Approval rejects stale SHA/base; start completes simulation synchronously. | Implemented, simulated only |
| Single M0 execution / cancellation | `GET /api/sessions/:id/m0/events?draft_id=:draftId&task_id=:taskId`; `POST /m0/prepare`, `/approve`, `/start`, `/cancel` | cookie for GET; mutations csrf + paired. Bodies use `draft_id`, `task_id`, and approval hashes where applicable. | Execution state has event timestamps and `cancel` exists, but this route is not the dashboard workflow and is simulated in `m0-demo`. | Implemented, simulated only |
| Supervised workflow/read handoff | `GET /api/sessions/:id/supervised`; `GET /api/sessions/:id/supervised/handoffs/:taskId`; `POST /api/sessions/:id/supervised` | cookie for GET; create csrf with `{draft_id}` | Returns/stores a plan-bound, operator-supervised record. It does not run a provider. | Implemented, not a scheduler snapshot |
| External execution report/review | `POST /api/sessions/:id/supervised/reports/:taskId`; `POST /api/sessions/:id/supervised/review/:taskId` | cookie + csrf; report `{report}`, review `{state:"VERIFIED_BY_OPERATOR"\|"INTEGRATED_LOCAL",commit_sha}` | Stores validated operator-supplied evidence; report is explicitly not a provider receipt. Review returns workflow. | Implemented, manual evidence only |
| Event stream | — | — | No SSE, WebSocket, long-poll, or event cursor route found. | **NOT IMPLEMENTED** |
| Unified live workflow snapshot | — | — | No route joins B2 task state, attempts, events, verification, runner, recovery, and cancellations into the UI contract. | **NOT IMPLEMENTED** |
| Per-task approval / recovery action | — | — | Scheduler has an internal `approveTask`, but no HTTP route. No retry/recover endpoint exists. | **NOT IMPLEMENTED** |
| Live runner cancellation | — | — | M0 cancel is simulated; no route cancels an actual provider run. | **NOT IMPLEMENTED** |

`project` is the authoritative real-engine read model where available: `plan {schema, objective, tasks}`, `plan_hash`, `base_sha`, `current_sha`, `approved_at`, task records, `attempts`, `waves`, `dag_error`, receipts, repo/head availability. Its exact state subshapes are owned by B2 and must be runtime-validated before rendering.

The compatible M0 snapshot is exact and narrow:

```ts
{
  schema: "orchestor.m0-simulation/v1",
  revision: number,
  mode: "SIMULATED",
  session_id: string,
  plan_sha: string,
  base_sha: string,
  scheduler: {
    status: "PLAN_PENDING" | "PLAN_APPROVED" | "BLOCKED" | "WORKFLOW_SIMULATION_COMPLETED",
    tasks: Record<string, { status, attempts, execution_id }>,
    events: Array<{ sequence, kind, task_id, execution_id, payload }>
  }
}
```

Events are capped at 128 and have sequence numbers, not timestamps. Valid task states include `PENDING`, `READY`, `DISPATCHED`, `RUNNING`, `VERIFYING`, `COMPLETED`, `BLOCKED`, `ESCALATED`, `BLOCKED_RECOVERY`, and `AWAITING_APPROVAL`. M0 verification is `SIMULATED_NOT_RUN`; a completed simulated task is not verification evidence.

## Claude UI to API mapping

| UI area | Existing data it can use | Required transform / limitation |
|---|---|---|
| `WorkflowGraph` | M0 `workflow.scheduler`, plan from `draft.plan` | Direct only for **SIMULATED DATA**. Build plan + snapshot atomically from the same VALID draft and require snapshot `plan_sha === draft.plan_sha`. B2 `project.plan` plus its task map needs an adapter and has no events. |
| `TaskList` | M0 task records + `plan.tasks[].depends_on` | Direct simulated mapping. B2 dependencies come from plan, but semantics of B2 task states must be explicitly mapped; do not reuse M0 labels such as “Running, simulated.” |
| `Inspector` | plan objective, hashes, task scope/criteria/check commands, M0 events | M0 has no changed files, real check output, audit, or timestamps. B2 receipts/attempts can enrich a new real inspector only after schema validation. `Claude Auditor` remains **NOT IMPLEMENTED**. |
| `ApprovalSheet` | B2 project `plan_hash`, `base_sha`; B2 approve route | For a real plan, submit the values just rendered, never fixture IDs/hashes. Needs paired state and explicit authorization token input/confirmation. M0 approval is a separate simulated action. |
| Activity timeline | M0 `scheduler.events` | Direct simulated mapping with sequence metadata. Session events are a separate, timestamped audit log and should not be merged as scheduler events. No live push stream exists. |
| Agents overview | plan task owners plus task status | Owners are assignments, not provider presence/telemetry. “Verification” must say unavailable/not evidenced; “Claude Auditor” must remain NOT IMPLEMENTED. |
| Attention indicators | M0 `PLAN_PENDING`, task blocked states/events | Direct simulated mapping. For B2 only show states whose documented meaning is validated; unknown state => “status unavailable,” not an inferred decision. |

Fixture-only UI mechanics to remove/replace during wiring: scenario selector, `SAMPLE_PLAN`, `SCENARIOS`, `SAMPLE_META`, simulated ribbon copy derived from fixtures, and “show sample workflow” retry behavior. Preserve URL selection/layout state and the current accessibility behavior.

## Status-integrity rules

1. Display **LIVE DATA** only when every rendered execution/status/evidence field came from an engine-backed, validated B2 payload. The current backend cannot satisfy the whole dashboard under this rule.
2. Display **SIMULATED DATA** whenever the M0 API is the source; retain `mode: SIMULATED`, state that no provider/Git/check ran, and never show its completion as verified.
3. Display **NOT IMPLEMENTED** for live event stream, per-task approval, recovery/retry, actual runner cancellation, runner availability, cleanup reporting, independent Claude audit, and unsupported verification evidence.
4. “Missing verification” means no verification result/evidence exists; M0 `SIMULATED_NOT_RUN` is not success. “Unavailable runner” is unavailable/unknown unless a future backend field says otherwise. “Cleanup failure” is unavailable: current UI-compatible route has no cleanup field. “Recovery required” may be rendered only from M0 `BLOCKED_RECOVERY` / event reason and must say simulated. “Disconnected backend” means bootstrap/read failure or timeout; do not use a stale fixture as fallback.

## Minimal client data layer

Add a small Mission Control adapter beside the existing `frontend/src/lib/api.ts` client, not a second transport layer:

1. Bootstrap through existing `api` before protected reads; expose `paired` for control gating.
2. Resolve/retain a real session ID through `openSession`, select a registered project, and load its session/drafts. Select one VALID draft deliberately; never infer it from fixtures.
3. For the initial safe integration, load `GET .../m0/workflow?draft_id=` and its selected draft in parallel, parse both at the boundary, verify session/plan/base SHA relationships, and return `{source:"SIMULATED", plan, snapshot}`. If no workflow exists, render an empty state labelled simulated-capability available, not a fake workflow.
4. Use explicit `loading`, `error`, `empty`, and `ready` state. Convert `ApiFailure` codes to action-safe messages; preserve the existing CSRF rebootstrap behavior.
5. Poll only while this simulated workflow screen is visible: 2–5 seconds is sufficient; refresh on focus and after a successful mutation. There is no event stream to subscribe to. Abort an in-flight request on unmount and prevent late-response overwrite using the snapshot revision/request sequence.
6. Keep the adapter strict: unknown `mode`, state, event kind, schema, missing task, or hash mismatch becomes a contract error and does not render as live/simulated success.

## Operator actions safe today

| Action | Enablement decision | Contract |
|---|---|---|
| Inspect plan/task | Enable | Read the selected, validated payload. Mark source accurately. |
| Refresh | Enable | Re-read the current source; do not invent stream state. |
| Simulated plan review/approval | Enable only in simulated mode | Paired + csrf `POST /sessions/:id/m0/workflow/approve` with current `draft_id`, returned `workflow.plan_sha`, and returned `workflow.base_sha`; reject/reload on 409. |
| Real B2 plan approval | Enable in a clearly separate B2 plan panel | Paired + csrf `POST /projects/:projectId/approve-plan`, using current project `plan_hash`/`base_sha` and the operator authorization token. Do not expose this as M0 scheduler approval. |
| Start simulated workflow | Enable only after successful simulated approval | Paired + csrf `POST .../m0/workflow/start` with the current `draft_id`; report it as simulation. |
| B2 next/verify | Defer from Mission Control until its real task-state semantics are specified | Routes exist but no UI-safe unified snapshot exists. |
| Cancellation | Disabled / NOT IMPLEMENTED for live UI | A simulated single-task endpoint exists only; it must not imply live cancellation. |
| Recovery/retry/per-task approval | Disabled / NOT IMPLEMENTED | No HTTP route. |

## Implementation sequence for Claude

1. Merge/reuse the existing API client conventions; add typed payload parsers for draft + M0 snapshot and a source discriminator (`SIMULATED`, later `LIVE`).
2. Replace fixture selection with session/project/draft resolution and a simulated workflow query. Preserve the current graph/list components by passing the validated adapter model.
3. Wire refresh lifecycle, focus refresh, bounded polling, cancellation of stale requests, loading/empty/disconnected/contract-error states, and the permanent source badge.
4. Wire only simulated prepare/review/approve/start controls, guarded by bootstrap pairing and exact current hashes. Separately, if needed, add a B2 plan-approval panel rather than changing its meaning.
5. Keep all unsupported controls visibly disabled with the reason. Do not add SSE, a provider runner, synthetic execution data, or a Claude Auditor.
6. After a future backend delivers a versioned live snapshot plus event/cancel/recovery contract, add a `LIVE` adapter branch and enable matching controls only then.

## Integration-test strategy

- API/client tests: bootstrap cookie + CSRF retry, non-owned session returns 404, paired/unpaired action gating, stale plan/base SHA 409, and no fixture identifier reaches a mutation.
- Adapter tests: accepts only `schema: orchestor.m0-simulation/v1` and `mode: SIMULATED`; rejects unknown state/event, missing plan task, and draft/snapshot hash mismatch.
- UI tests: loading, empty, disconnected, contract-error, source badge, disabled unsupported actions, and simulated approval sends returned hashes/draft ID.
- Browser integration: prepare → approval → start → refresh renders `WORKFLOW_SIMULATION_COMPLETED` and `SIMULATED_NOT_RUN`; verify no provider invocation/Git execution claim appears. Test server restart/uncertain state renders simulated recovery required and still exposes no recovery button.
- Future live contract tests must run against a real runner fixture and assert event ordering, cancellation, verification evidence, cleanup outcome, and recovery behavior. Do not substitute M0 simulation for those tests.

## Repository evidence

Consolidation worktree: branch `feature/m0-consolidation`, HEAD `399378b2a1abb2a553636c460d6b43a395494a6c`. It was already dirty before this audit (modified frontend/server/src/test files and multiple untracked M0/M1 documents and implementation files). This deliverable adds only this document.

Claude UI worktree: branch `feature/m1-claude-ui`, HEAD `399378b2a1abb2a553636c460d6b43a395494a6c`, pre-existing changes include `frontend/vite.config.ts` and M1 preview/design material. Antigravity worktree: branch `feature/m0-automation-ux`, same HEAD, with pre-existing M1 runner/observability material. Both were read-only.

Effective model reported to this agent: **GPT-5**, not the requested GPT-6. The runtime does not expose an adjustable effort setting to the agent; this audit was performed under the requested high-rigor read-only scope.
