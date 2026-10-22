// Typed client for the loopback ORCHESTOR API. All mutations carry the CSRF
// header bound to this browser's client cookie; nothing here talks to a model.

export type IsolationStatus = { status: "VERIFIED" | "UNAVAILABLE"; code: string; evidence: string }
export type CliState =
  | { status: "NOT_CHECKED" }
  | { status: "NOT_FOUND"; checked_at: string }
  | { status: "DETECTED"; checked_at: string; path_entry: string; canonical: string; symlinked: boolean; version: string; executable_sha256: string }
  | { status: "DISCOVERY_FAILED"; checked_at: string; path_entry: string; canonical: string; symlinked: boolean; reason: string }
export type ProviderName = "claude" | "codex"
/** single: one implementer; mission: Claude-led; gravity-codex: Gravity plans/audits and Codex implements. */
export type RunMode = "single" | "mission" | "gravity-codex" | "phased"
/** The S0 of the active mission manifest, as fixed by ORCHESTOR (read-only for the UI). */
export type MissionS0 = {
  assignments: { id: string; agent: string; write_scope: string[] }[]
  project_id: string | null
  base_commit: string | null
  manifest_sha256: string | null
  objective: string | null
  limits: { max_provider_invocations: number; max_repairs: number; timeout_per_invocation_ms: number }
  test_command: string
  test_script: string
}
/** operator_auth: DISABLED_LOCAL only when this API process runs with ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1 on loopback. */
export type MissionReadiness = { enabled: boolean; implementers: string[]; codex_home_isolated: boolean; single_enabled: boolean; single_codex_home_isolated: boolean; implementer_containment: { codex: "PROFILE_CANARY" | "UNAVAILABLE"; claude: "PROFILE_CANARY" | "UNAVAILABLE" }; implementer_network: { codex: "HTTPS_443_DNS"; claude: "DEFAULT" }; engine_generic_isolation: IsolationStatus; agy_keychain_cli: boolean; operator_auth?: "PAIRING_CODE" | "DISABLED_LOCAL"; max_repairs: number; preflight: string; gravity_codex_preflight?: string; phased_enabled?: boolean; phased_planner_enabled?: boolean; s0: MissionS0 | null; provider_invocations: 0; claude_model?: string | null; claude_effort?: string | null; codex_model?: string | null; codex_effort?: string | null }
export type Provider = {
  name: ProviderName
  label: string
  command: string
  cli: CliState
  account_auth: "NOT_VERIFIED"
  inference: { status: "BLOCKED"; code: string; evidence: string } | { status: "REQUIRES_AUTHORIZATION" }
}
export type ProjectSummary = { id: string; label: string; status: "AVAILABLE" | "UNAVAILABLE"; approved?: boolean; task_count?: number; integrity?: string; reason?: string }
export type Overview = {
  isolation: IsolationStatus
  providers: Provider[]
  projects: ProjectSummary[]
  registry_error: string | null
  sessions: { count: number; latest_id: string | null }
}
export type BridgeReceipt =
  | { request_id: string; kind: "PING"; status: "RECEIVED_NO_EXECUTION"; issue: number; repository: "Osarii/orchestor-control"; processed_at: string; agent_invocations: 0 }
  | { request_id: string; kind: "TASK_PROPOSAL"; project: "jcvh"; objective: string; requested_owner: "codex"; status: "RECEIVED_PENDING_OPERATOR_REVIEW"; issue: number; repository: "Osarii/orchestor-control"; processed_at: string; agent_invocations: 0 }
export type BridgeInbox = { connection: "OBSERVED" | "NO_RECEIPTS" | "UNAVAILABLE"; receipts: BridgeReceipt[] }
export type Session = { id: string; created_at: string; last_opened_at: string; project_id: string | null; status: "OPEN" | "CLOSED"; grants: [] }
export type Message = { seq: number; role: "user" | "orchestor"; text: string; created_at: string }
export type Objective = { seq: number; text: string; status: string; created_at: string }
export type SessionEvent = { seq: number; kind: string; payload: Record<string, unknown>; created_at: string }
export type PlanTask = { id: string; owner: string; depends_on: string[]; write_scope: string[]; acceptance_criteria: string[]; verification_commands?: string[][]; provider: { name: ProviderName; model: string; budget?: { timeout_ms: number; context_bytes: number; output_bytes: number } } }
export type Receipt = { kind: string; at: string; hash: string; task_id: string | null; attempt_id: string | null; plan_hash: string | null; base_sha: string | null; commit_sha: string | null }
export type ProjectView =
  | { id: string; label: string; disposable: true; status: "UNAVAILABLE"; reason: string }
  | {
      id: string
      label: string
      disposable: true
      status: "AVAILABLE"
      integrity: string
      repo: { name: string; path: string; head: string | null }
      plan: { schema: string; objective: string; tasks: PlanTask[] }
      plan_hash: string
      base_sha: string
      current_sha: string
      head_matches: boolean
      approved_at: string | null
      revision: number
      tasks: Record<string, { status: string; branch: string | null; worktree: string | null }>
      attempts: Record<string, { attempt_id: string; status: string; audit_status: string | null; approved: boolean }>
      waves: string[][] | null
      dag_error: string | null
      receipts: Receipt[]
    }
export type SessionDetail = { session: Session; messages: Message[]; objectives: Objective[]; events: SessionEvent[]; project: ProjectView | null }
export type DirectorDraft = {
  id: string; revision: number; source_kind: "operator_markdown" | "operator_import" | "offline_fixture" | "bridge_task_promotion"; objective: string; specification: string
  status: "VALID" | "NEEDS_INPUT"; requirements: { text: string; section: string }[]; gaps: { code: string; message: string; section: string }[]
  plan: { schema: "orchestor.plan/v2"; objective: string; disposable_only: true; tasks: PlanTask[] } | null; plan_sha: string | null; source_sha: string; receipt_hash: string | null; project_id: string | null; base_sha: string | null; planning?: { mode: "OFFLINE_FIXTURE"; provider: ProviderName; model: string; attempt_id: string; specification_sha: string; git_sha: string | null; budget: { timeout_ms: number; context_bytes: number; output_bytes: number }; provider_invocations: 0 }; created_at: string; requested_by: string; confirmed_by: string | null
}
export type SupervisedReport = { id: string; task_id: string; status: "EXTERNAL_RUN_REPORTED"; evidence: string; provider: ProviderName; model: string; base_sha: string; commit_sha: string; changed_paths: string[]; test_output: string; notes: string; synthetic: boolean; report_sha: string; created_at: string }
export type SupervisedActivity = { task_id: string | null; kind: string; created_at: string; provider?: ProviderName; model?: string; changed_file_count?: number; commit_sha?: string; handoff_sha?: string; synthetic?: boolean; evidence?: string }
export type SupervisedWorkflow = { id: string; schema: "orchestor.supervised/v1"; project_id: string; objective: string; plan: { tasks: PlanTask[] }; plan_sha: string; specification_sha: string; base_sha: string; created_at: string; reports: SupervisedReport[]; activity: SupervisedActivity[] }
export type SupervisedHandoff = { handoff_sha: string; markdown: string; task: PlanTask; workflow_id: string; project_id: string; base_sha: string }
export type M0Event = { seq: number; at: string; kind: string; status: string; payload: Record<string, unknown> }
export type M0Execution = { mode: "SIMULATED"; status: string; plan_sha: string; base_sha: string; task_id: string; plan: { tasks: PlanTask[] }; authorization: { used_at: string | null } | null; events: M0Event[]; worktree: { path: string; branch: string; base_sha: string } | null }
export type M0Workflow = { schema: "orchestor.m0-simulation/v1"; revision: number; mode: "SIMULATED"; session_id: string; plan_sha: string; base_sha: string; scheduler: { status: string; events: { sequence: number; kind: string; task_id: string | null; payload: Record<string, unknown> }[]; tasks: Record<string, { status: string; attempts: number; execution_id: string | null }> } }

export class ApiFailure extends Error {
  constructor(
    public kind: "unreachable" | "http",
    public code: string,
    message: string,
    public status = 0,
  ) {
    super(message)
  }
}

const TIMEOUT_MS = 8_000
let boot: Promise<{ csrf: string; paired: boolean }> | null = null

async function raw<T>(path: string, init: RequestInit = {}): Promise<T> {
  const controller = new AbortController()
  const timer = setTimeout(() => controller.abort(), TIMEOUT_MS)
  let res: Response
  try {
    res = await fetch(path, { ...init, credentials: "same-origin", signal: controller.signal })
  } catch {
    throw new ApiFailure("unreachable", "API_UNREACHABLE", "No se pudo contactar con el servidor local de ORCHESTOR.")
  } finally {
    clearTimeout(timer)
  }
  let body: unknown = null
  try {
    body = await res.json()
  } catch {
    // Vite answers 502/504 with HTML when the API process is down.
    if (!res.ok) throw new ApiFailure("unreachable", "API_UNREACHABLE", "El servidor local de ORCHESTOR no responde.", res.status)
  }
  if (!res.ok) {
    const error = (body as { error?: { code?: string; message?: string } } | null)?.error
    if (res.status >= 502 && !error) throw new ApiFailure("unreachable", "API_UNREACHABLE", "El servidor local de ORCHESTOR no responde.", res.status)
    throw new ApiFailure("http", error?.code ?? `HTTP_${res.status}`, error?.message ?? "La solicitud fue rechazada.", res.status)
  }
  return body as T
}

export function bootstrap(force = false) {
  if (!boot || force) {
    boot = raw<{ csrf: string; paired: boolean }>("/api/bootstrap")
    boot.catch(() => (boot = null))
  }
  return boot
}

async function mutate<T>(method: "POST" | "PUT", path: string, body: object = {}): Promise<T> {
  const send = async (force: boolean) => {
    const { csrf } = await bootstrap(force)
    return raw<T>(path, { method, headers: { "Content-Type": "application/json", "X-Orchestor-CSRF": csrf }, body: JSON.stringify(body) })
  }
  try {
    return await send(false)
  } catch (error) {
    // A restarted API rotates its secret: re-bootstrap once, then retry.
    if (error instanceof ApiFailure && (error.code === "CSRF_REJECTED" || error.code === "CLIENT_REQUIRED")) return send(true)
    throw error
  }
}
async function read<T>(path: string): Promise<T> {
  await bootstrap()
  try {
    return await raw<T>(path)
  } catch (error) {
    if (error instanceof ApiFailure && error.code === "CLIENT_REQUIRED") {
      await bootstrap(true)
      return raw<T>(path)
    }
    throw error
  }
}

export type RunEvent = { id: number; type: string; [key: string]: unknown }
export type LiveProject = { id: string; label: string; status: string; repo_root?: string; head?: string; reason?: string }

export const api = {
  health: () => raw<{ status: "OK"; engine_checkpoint: string; provider_invocations: number }>("/api/health"),
  overview: () => read<Overview>("/api/overview"),
  bridgeInbox: () => read<BridgeInbox>("/api/bridge/receipts"),
  openSession: () => mutate<{ outcome: "CREATED" | "RECOVERED"; session: Session; grants: []; provider_invocations: 0 }>("POST", "/api/sessions/open"),
  session: (id: string) => read<SessionDetail>(`/api/sessions/${encodeURIComponent(id)}`),
  selectProject: (id: string, projectId: string | null) => mutate<{ session: Session; project: ProjectView | null }>("PUT", `/api/sessions/${encodeURIComponent(id)}/project`, { project_id: projectId }),
  send: (id: string, text: string) => mutate<{ messages: Message[]; objective: Objective | null }>("POST", `/api/sessions/${encodeURIComponent(id)}/messages`, { text }),
  liveProjects: () => read<{ projects: LiveProject[] }>("/api/live-projects"),
  createLiveProject: (name: string) => mutate<{ project: LiveProject }>("POST", "/api/live-projects", { name }),
  startRun: (id: string, text: string, provider: ProviderName, projectId: string, mode: RunMode = "single") => mutate<{ run_id: string; status: string }>("POST", `/api/sessions/${encodeURIComponent(id)}/runs`, mode !== "single" ? { text, project_id: projectId, mode } : { text, project_id: projectId, provider }),
  missionReadiness: () => read<MissionReadiness>("/api/mission/readiness"),
  cancelRun: (id: string) => mutate<{ status: string }>("POST", `/api/runs/${encodeURIComponent(id)}/cancel`),
  streamRun: (id: string, onEvent: (event: RunEvent) => void) => new Promise<RunEvent>((resolve, reject) => {
    const source = new EventSource(`/api/runs/${encodeURIComponent(id)}/events`)
    let finished = false
    source.onmessage = message => {
      try {
        const event = JSON.parse(message.data) as RunEvent
        onEvent(event)
        if (event.type === "run_finished") {
          finished = true
          source.close()
          resolve(event)
        }
      } catch {
        // ignore parse error on malformed message
      }
    }
    source.onerror = () => {
      if (finished) return
      if (source.readyState === EventSource.CLOSED) {
        source.close()
        reject(new ApiFailure("unreachable", "RUN_STREAM_FAILED", "Se perdió el progreso en vivo de la ejecución."))
      }
    }
  }),
  drafts: (id: string) => read<{ drafts: DirectorDraft[] }>(`/api/sessions/${encodeURIComponent(id)}/drafts`),
  createDraft: (id: string, input: { objective: string; specification: string }) => mutate<{ draft: DirectorDraft }>("POST", `/api/sessions/${encodeURIComponent(id)}/drafts`, input),
  createFixtureDraft: (id: string, input: { objective: string; specification: string; provider: ProviderName; model: string; budget: { timeout_ms: number; context_bytes: number; output_bytes: number } }) => mutate<{ draft: DirectorDraft }>("POST", `/api/sessions/${encodeURIComponent(id)}/generative-drafts`, { ...input, mode: "offline_fixture", authorization: "I_AUTHORIZE_ORCHESTOR_OFFLINE_PLANNING_FIXTURE" }),
  importDraft: (id: string, plan: object) => mutate<{ draft: DirectorDraft }>("POST", `/api/sessions/${encodeURIComponent(id)}/drafts/import`, { plan }),
  selectTaskProposal: (id: string, requestId: string) => mutate<{ receipt: BridgeReceipt; receipt_hash: string; provider_invocations: 0 }>("POST", `/api/sessions/${encodeURIComponent(id)}/task-promotions/select`, { request_id: requestId }),
  prepareTaskPromotion: (id: string, input: { request_id: string; project_id: string; specification: string }) => mutate<{ draft: DirectorDraft; provider_invocations: 0 }>("POST", `/api/sessions/${encodeURIComponent(id)}/task-promotions/prepare`, input),
  supervised: (id: string) => read<{ workflow: SupervisedWorkflow | null }>(`/api/sessions/${encodeURIComponent(id)}/supervised`),
  prepareSupervised: (id: string, draftId: string) => mutate<{ workflow: SupervisedWorkflow }>("POST", `/api/sessions/${encodeURIComponent(id)}/supervised`, { draft_id: draftId }),
  handoff: (id: string, taskId: string) => read<{ handoff: SupervisedHandoff }>(`/api/sessions/${encodeURIComponent(id)}/supervised/handoffs/${encodeURIComponent(taskId)}`),
  reportSupervised: (id: string, taskId: string, report: object) => mutate<{ workflow: SupervisedWorkflow }>("POST", `/api/sessions/${encodeURIComponent(id)}/supervised/reports/${encodeURIComponent(taskId)}`, { report }),
  reviewSupervised: (id: string, taskId: string, state: "VERIFIED_BY_OPERATOR" | "INTEGRATED_LOCAL", commitSha?: string) => mutate<{ workflow: SupervisedWorkflow }>("POST", `/api/sessions/${encodeURIComponent(id)}/supervised/review/${encodeURIComponent(taskId)}`, { state, commit_sha: commitSha }),
  supervisedPreview: (id: string) => read<{ status: "NOT_REGISTERED" | "OPERATOR_MUST_START_SERVER"; url: string | null }>(`/api/sessions/${encodeURIComponent(id)}/supervised/preview`),
  m0Events: (id: string, draftId: string, taskId: string) => read<{ execution: M0Execution | null; events: M0Event[]; provider_invocations: 0 }>(`/api/sessions/${encodeURIComponent(id)}/m0/events?draft_id=${encodeURIComponent(draftId)}&task_id=${encodeURIComponent(taskId)}`),
  m0Prepare: (id: string, draftId: string, taskId: string) => mutate<{ execution: M0Execution; provider_invocations: 0 }>("POST", `/api/sessions/${encodeURIComponent(id)}/m0/prepare`, { draft_id: draftId, task_id: taskId }),
  m0Approve: (id: string, draftId: string, taskId: string, planSha: string, baseSha: string) => mutate<{ execution: M0Execution; provider_invocations: 0 }>("POST", `/api/sessions/${encodeURIComponent(id)}/m0/approve`, { draft_id: draftId, task_id: taskId, plan_sha: planSha, base_sha: baseSha }),
  m0Start: (id: string, draftId: string, taskId: string) => mutate<{ execution: M0Execution; provider_invocations: 0 }>("POST", `/api/sessions/${encodeURIComponent(id)}/m0/start`, { draft_id: draftId, task_id: taskId }),
  m0Cancel: (id: string, draftId: string, taskId: string) => mutate<{ execution: M0Execution; provider_invocations: 0 }>("POST", `/api/sessions/${encodeURIComponent(id)}/m0/cancel`, { draft_id: draftId, task_id: taskId }),
  m0Workflow: (id: string, draftId: string) => read<{ workflow: M0Workflow | null; provider_invocations: 0 }>(`/api/sessions/${encodeURIComponent(id)}/m0/workflow?draft_id=${encodeURIComponent(draftId)}`),
  m0WorkflowPrepare: (id: string, draftId: string) => mutate<{ workflow: M0Workflow; provider_invocations: 0 }>("POST", `/api/sessions/${encodeURIComponent(id)}/m0/workflow/prepare`, { draft_id: draftId }),
  m0WorkflowApprove: (id: string, draftId: string, planSha: string, baseSha: string) => mutate<{ workflow: M0Workflow; provider_invocations: 0 }>("POST", `/api/sessions/${encodeURIComponent(id)}/m0/workflow/approve`, { draft_id: draftId, plan_sha: planSha, base_sha: baseSha }),
  m0WorkflowStart: (id: string, draftId: string) => mutate<{ workflow: M0Workflow; provider_invocations: 0 }>("POST", `/api/sessions/${encodeURIComponent(id)}/m0/workflow/start`, { draft_id: draftId }),
  discover: (name: ProviderName, sessionId?: string) => mutate<{ providers: Provider[] }>("POST", `/api/providers/${name}/discover`, sessionId ? { session_id: sessionId } : {}),
  pair: (code: string) => mutate<{ paired: true }>("POST", "/api/pair", { code }),
  approvePlan: (projectId: string, input: { plan_sha: string; base_sha: string; token: string; session_id: string }) =>
    mutate<{ receipt: Receipt; project: ProjectView }>("POST", `/api/projects/${encodeURIComponent(projectId)}/approve-plan`, input),
  next: (projectId: string, sessionId: string) => mutate<{ result: Record<string, unknown>; project: ProjectView }>("POST", `/api/projects/${encodeURIComponent(projectId)}/next`, { session_id: sessionId }),
  verify: (projectId: string, sessionId: string) => mutate<{ result: Record<string, unknown>; project: ProjectView }>("POST", `/api/projects/${encodeURIComponent(projectId)}/verify`, { session_id: sessionId }),
}

export function resetApiClientForTests() {
  boot = null
}
