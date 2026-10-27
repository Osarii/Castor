import { dependencyErrorText, phaseTimeline } from "@/components/m0-observability/phase-timeline"
import { ErrorHumano } from "@/components/ui/error-humano"
import { explicarEvento } from "@/lib/explicar"
import { useEffect, useId, useRef, useState, type ReactNode } from "react"
import { KeyRound, LoaderCircle, Lock, SendHorizontal, ShieldCheck, TriangleAlert } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Empty, Panel, Sha, StatusTag } from "@/components/workspace/panel"
import { M0ObservabilityDashboard } from "@/components/m0-observability"
import { adaptM0Execution } from "@/components/m0-observability/m0-api-adapter"
import type { ApiFailure, BridgeInbox, DirectorDraft, IsolationStatus, M0Execution, M0Workflow, Message, Objective, Overview, PlanTask, ProjectView, Provider, ProviderName, RunEvent, RunMode, SessionEvent, SupervisedWorkflow } from "@/lib/api"
import { cn, shortSha } from "@/lib/utils"

type Available = Extract<ProjectView, { status: "AVAILABLE" }>
const fieldClass =
  "w-full rounded-md border border-ink/25 bg-paper px-3 py-2 text-[0.95rem] text-ink placeholder:text-ink-soft/80 focus-visible:border-cobalt focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-cobalt"

export function ErrorNote({ error }: { error: ApiFailure | null }) {
  if (!error) return null
  return (
    <p role="alert" className="mt-3 flex gap-2 text-sm text-alert">
      <TriangleAlert className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
      <span>
        {error.message} <span className="type-data">({error.code})</span>
      </span>
    </p>
  )
}

export function DirectorPanel({ draft, history, onCreate, onFixture, onImport, busy, error }: { draft: DirectorDraft | null; history: DirectorDraft[]; onCreate: (input: { objective: string; specification: string }) => void; onFixture: (input: { objective: string; specification: string; provider: ProviderName; model: string; budget: { timeout_ms: number; context_bytes: number; output_bytes: number } }) => void; onImport: (plan: object) => void; busy: boolean; error: ApiFailure | null }) {
  const [objective, setObjective] = useState("")
  const [specification, setSpecification] = useState("")
  const [importText, setImportText] = useState("")
  const [provider, setProvider] = useState<ProviderName>("codex")
  const [model, setModel] = useState("offline-fixture-model")
  const exportPlan = () => {
    if (!draft?.plan) return
    const url = URL.createObjectURL(new Blob([JSON.stringify(draft.plan, null, 2)], { type: "application/json" }))
    const link = document.createElement("a"); link.href = url; link.download = `orchestor-plan-${draft.plan_sha}.json`; link.click(); URL.revokeObjectURL(url)
  }
  return (
    <Panel title="Director / Preparar plan" action={<StatusTag status={draft?.status ?? "NEEDS_INPUT"} />}>
      <p className="text-sm text-ink-soft">Planificación estructurada y fixture local verificable. La inferencia IA real no está habilitada: <span className="type-data">ISOLATION_UNAVAILABLE</span>.</p>
      <form className="mt-3 flex flex-col gap-2" onSubmit={(e) => { e.preventDefault(); onCreate({ objective, specification }) }}>
        <label className="text-sm text-ink-soft">Objetivo<input className={fieldClass} value={objective} onChange={(e) => setObjective(e.target.value)} maxLength={1200} required /></label>
        <label className="text-sm text-ink-soft">Especificación Markdown<textarea className={cn(fieldClass, "mt-1 min-h-40 resize-y font-mono text-xs")} value={specification} onChange={(e) => setSpecification(e.target.value)} maxLength={96 * 1024} placeholder={'## Tareas\n### interfaz\n- Owner: frontend\n- Write scope: src/ui/**\n- Acceptance: La pantalla cumple el criterio.\n- Provider: codex\n- Model: modelo-configurado\n- Timeout ms: 60000\n- Context bytes: 10000\n- Output bytes: 10000\n- Verify: npm test'} /></label>
        <Button type="submit" disabled={busy || objective.trim().length < 12}>{busy ? "Validando…" : "Crear borrador estructurado"}</Button>
      </form>
      <div className="mt-3 rounded border border-ink/15 bg-paper p-3">
        <h3 className="text-sm font-semibold">Planificación generativa · fixture local</h3>
        <p className="mt-1 text-xs text-ink-soft">Ejercita la solicitud acotada, el análisis y Plan v2 sin iniciar Codex ni Claude.</p>
        <div className="mt-2 grid gap-2 sm:grid-cols-2"><label className="text-sm text-ink-soft">Proveedor<select className={fieldClass} value={provider} onChange={(e) => setProvider(e.target.value as ProviderName)}><option value="codex">Codex CLI</option><option value="claude">Claude Code</option></select></label><label className="text-sm text-ink-soft">Modelo<input className={fieldClass} value={model} onChange={(e) => setModel(e.target.value)} maxLength={128} /></label></div>
        <p className="mt-2 text-xs text-ink-soft">Presupuesto: 60 s · 12,000 B de contexto · 4,000 B de salida. Requiere autorización explícita para esta prueba local.</p>
        <Button className="mt-2" type="button" variant="outline" disabled={busy || objective.trim().length < 12 || !specification.trim() || !model.trim()} onClick={() => onFixture({ objective, specification, provider, model: model.trim(), budget: { timeout_ms: 60000, context_bytes: 12000, output_bytes: 4000 } })}>Autorizar fixture local y proponer Plan v2</Button>
      </div>
      <details className="mt-3"><summary className="cursor-pointer text-sm text-ink-soft">Importar Plan v2 JSON creado por operador</summary><textarea aria-label="Plan v2 JSON" className={cn(fieldClass, "mt-2 min-h-28 font-mono text-xs")} value={importText} onChange={(e) => setImportText(e.target.value)} /><Button className="mt-2" size="sm" variant="outline" disabled={busy || !importText.trim()} onClick={() => { try { onImport(JSON.parse(importText)) } catch { /* server only accepts parsed JSON */ } }}>Importar y validar</Button></details>
      {draft ? <div className="mt-4 space-y-3" aria-live="polite">
        <p className="text-sm">Revisión {draft.revision} · fuente <span className="type-data">{draft.source_kind === "operator_import" ? "importado por operador" : draft.source_kind === "offline_fixture" ? "fixture local (sin proveedor)" : "Markdown del operador"}</span></p>
        {draft.planning ? <p className="text-xs text-ink-soft">{draft.planning.provider} · {draft.planning.model} · SHA de especificación <span className="type-data break-all">{draft.planning.specification_sha}</span> · llamadas reales: 0</p> : null}
        {draft.plan_sha ? <div className="flex flex-wrap items-center gap-2"><StatusTag status="VERIFIED" /><span className="min-w-0 text-sm">Plan v2 válido · SHA <span className="type-data break-all">{draft.plan_sha}</span></span><Button size="sm" variant="outline" onClick={exportPlan}>Exportar JSON</Button></div> : null}
        {draft.requirements.length ? <div><h3 className="text-sm font-semibold">Requisitos identificados</h3><ul className="mt-1 list-disc pl-5 text-sm">{draft.requirements.map((r, i) => <li key={`${r.section}-${i}`}>{r.text} <span className="text-ink-soft">({r.section})</span></li>)}</ul></div> : null}
        {draft.gaps.length ? <div><h3 className="text-sm font-semibold">Lagunas / validación</h3><ul className="mt-1 list-disc pl-5 text-sm text-alert">{draft.gaps.map((g, i) => <li key={`${g.code}-${i}`}><span className="type-data">{g.code}</span> · {g.message} <span className="text-ink-soft">({g.section})</span></li>)}</ul></div> : null}
        {draft.plan ? <pre className="max-h-56 overflow-auto rounded bg-paper p-3 text-xs">{JSON.stringify(draft.plan, null, 2)}</pre> : null}
      </div> : <Empty>Un objetivo sin especificación queda como NEEDS_INPUT; no se inventa un Plan v2.</Empty>}
      {history.length ? <p className="mt-3 text-xs text-ink-soft">Historial privado: {history.map((d) => `#${d.revision} ${d.status}`).join(" · ")}</p> : null}
      <ErrorNote error={error} />
    </Panel>
  )
}

export function SupervisedPanel({ draft, workflow, busy, error, onPrepare, onHandoff, onReport, onReview, onPreview }: { draft: DirectorDraft | null; workflow: SupervisedWorkflow | null; busy: boolean; error: ApiFailure | null; onPrepare: () => void; onHandoff: (taskId: string) => void; onReport: (taskId: string, report: object) => void; onReview: (taskId: string, state: "VERIFIED_BY_OPERATOR" | "INTEGRATED_LOCAL", commitSha?: string) => void; onPreview: (newTab: boolean) => void }) {
  const [reportText, setReportText] = useState("")
  return <Panel title="Actividad y vista previa" action={<StatusTag status={workflow ? "SUPERVISED" : "NEEDS_INPUT"} />}>
    <p className="text-sm text-ink-soft">MVP supervisado: el progreso se actualiza con los reportes del operador. Las terminales de Claude y Codex no se transmiten en vivo. Sin atestación de sandbox ni inferencia autónoma.</p>
    {!workflow ? <div className="mt-3"><p className="text-sm">Selecciona un proyecto desechable registrado e importa o crea un Plan v2 válido.</p><Button className="mt-2" onClick={onPrepare} disabled={busy || !draft?.plan}>Preparar flujo supervisado</Button></div> : <div className="mt-3 space-y-4">
      <p className="text-xs text-ink-soft">Plan <span className="type-data">{shortSha(workflow.plan_sha)}</span> · base <span className="type-data">{shortSha(workflow.base_sha)}</span> · evidencia del operador, no recibos de proveedor.</p>
      <div className="flex flex-wrap gap-2"><Button size="sm" variant="outline" onClick={() => onPreview(false)}>Abrir vista previa</Button><Button size="sm" variant="outline" onClick={() => onPreview(true)}>Abrir en otra pestaña</Button><Button size="sm" variant="ghost" onClick={() => onPreview(false)}>Actualizar</Button></div>
      <p className="text-xs text-ink-soft">La URL se limita al puerto loopback registrado. Inicia Vite manualmente en la terminal del proyecto; ORCHESTOR no inicia procesos ni puede confirmar que la vista previa esté disponible.</p>
      <ol className="border-l border-ink/20 pl-4 text-sm">{workflow.activity.map((event, index) => <li key={`${event.created_at}-${index}`} className="mb-2"><span className="type-data">{event.kind}</span>{event.task_id ? ` · ${event.task_id}` : ""}{event.changed_file_count !== undefined ? ` · ${event.changed_file_count} archivos` : ""}{event.commit_sha ? ` · ${shortSha(event.commit_sha)}` : ""}<span className="ml-2 text-xs text-ink-soft">{new Date(event.created_at).toLocaleString()}</span></li>)}</ol>
      {workflow.plan.tasks.map(task => { const report = workflow.reports.find(value => value.task_id === task.id); return <div key={task.id} className="rounded border border-ink/15 bg-paper/60 p-3"><div className="flex flex-wrap items-center justify-between gap-2"><span className="type-data">{task.id}</span><Button size="sm" variant="outline" onClick={() => onHandoff(task.id)}>Descargar handoff</Button></div><p className="mt-1 text-xs text-ink-soft">{task.provider.name} · modelo DECLARED_BY_OPERATOR · alcance: {task.write_scope.join(", ")}</p>{report ? <><p className="mt-2 text-sm"><StatusTag status={report.status} /> <span className="ml-1">{report.synthetic ? "DEMO_NOT_A_PROVIDER_RECEIPT" : "DECLARED_BY_OPERATOR"}</span></p><p className="mt-1 text-xs">Archivos: {report.changed_paths.join(", ")} · SHA: {shortSha(report.commit_sha)}</p><details className="mt-1 text-xs"><summary>Resultados y notas declarados</summary><pre className="mt-1 max-h-32 overflow-auto whitespace-pre-wrap">{report.test_output}\n{report.notes}</pre></details><div className="mt-2 flex gap-2"><Button size="sm" variant="outline" onClick={() => onReview(task.id, "VERIFIED_BY_OPERATOR")}>Marcar revisión</Button><Button size="sm" variant="outline" onClick={() => onReview(task.id, "INTEGRATED_LOCAL", report.commit_sha)}>Registrar integración local</Button></div></> : <p className="mt-2 text-xs text-ink-soft">Esperando un informe externo. NOT_VERIFIED_LOCALLY.</p>}</div> })}
      <details><summary className="cursor-pointer text-sm">Importar informe del operador (JSON)</summary><textarea aria-label="Informe supervisado JSON" className={cn(fieldClass, "mt-2 min-h-28 font-mono text-xs")} value={reportText} onChange={event => setReportText(event.target.value)} /><Button className="mt-2" size="sm" variant="outline" disabled={busy || !reportText.trim()} onClick={() => { try { const value = JSON.parse(reportText); if (typeof value.task_id === "string" && value.report) onReport(value.task_id, value.report) } catch { /* API remains authoritative */ } }}>Registrar evidencia</Button></details>
    </div>}
    <ErrorNote error={error} />
  </Panel>
}

export function M0ExecutionPanel({ draft, execution, paired, busy, error, sessionId, projectLabel, onPrepare, onApprove, onStart, onCancel }: { draft: DirectorDraft | null; execution: M0Execution | null; paired: boolean; busy: boolean; error: ApiFailure | null; sessionId: string; projectLabel: string; onPrepare: () => void; onApprove: () => void; onStart: () => void; onCancel: () => void }) {
  const task = draft?.plan?.tasks[0]
  const dashboard = execution ? adaptM0Execution(execution, sessionId, projectLabel) : null
  return <Panel title="Ejecución M0" action={<StatusTag status={execution?.status ?? "NOT_PREPARED"} />}>
    <p className="text-sm font-semibold text-alert">SIMULATED EXECUTION — NO REAL CODEX INVOCATION</p>
    {!task ? <Empty>Primero crea un Plan v2 válido.</Empty> : <div className="mt-3 space-y-3"><p className="text-sm">Tarea <span className="type-data">{task.id}</span> · {task.provider.name} / {task.provider.model}</p><div className="flex flex-wrap gap-2"><Button size="sm" onClick={onPrepare} disabled={busy || Boolean(execution)}>Preparar demo</Button><Button size="sm" variant="outline" onClick={onApprove} disabled={busy || !paired || execution?.status !== "AWAITING_APPROVAL"}>Aprobar plan exacto</Button><Button size="sm" onClick={onStart} disabled={busy || !paired || execution?.status !== "APPROVED"}>Iniciar simulación</Button>{execution?.status === "RUNNING" || execution?.status === "AUDITING" ? <Button size="sm" variant="outline" onClick={onCancel} disabled={busy}>Cancelar</Button> : null}</div>{dashboard ? <M0ObservabilityDashboard execution={dashboard.execution} worker={dashboard.worker} auditor={null} events={dashboard.events} tasks={dashboard.tasks} gates={dashboard.gates} auditReport={null} scopeReport={dashboard.scopeReport} budget={dashboard.budget} errorInfo={dashboard.errorInfo} approvalState={dashboard.approvalState} integrationReadiness={dashboard.integrationReadiness} onApprovePlan={paired && execution?.status === "AWAITING_APPROVAL" ? onApprove : undefined} onCancelExecution={execution?.status === "RUNNING" || execution?.status === "AUDITING" ? onCancel : undefined} interactiveStateSelector={false} /> : null}</div>}
    <ErrorNote error={error} />
  </Panel>
}

export function M0WorkflowPanel({ draft, workflow, paired, busy, error, onPrepare, onApprove, onStart }: { draft: DirectorDraft | null; workflow: M0Workflow | null; paired: boolean; busy: boolean; error: ApiFailure | null; onPrepare: () => void; onApprove: () => void; onStart: () => void }) {
  const tasks = draft?.plan?.tasks ?? []; const state = workflow?.scheduler
  return <Panel title="Flujo automático M0-F" action={<StatusTag status={state?.status ?? "NOT_PREPARED"} />}>
    <p className="text-sm font-semibold text-alert">SIMULATED EXECUTION — NO REAL PROVIDER INVOCATION</p>
    {!tasks.length ? <Empty>Primero crea un Plan v2 válido.</Empty> : <div className="mt-3 space-y-3"><div className="flex flex-wrap gap-2"><Button size="sm" onClick={onPrepare} disabled={busy || Boolean(workflow)}>Preparar flujo</Button><Button size="sm" variant="outline" onClick={onApprove} disabled={busy || !paired || state?.status !== "PLAN_PENDING"}>Aprobar plan exacto</Button><Button size="sm" onClick={onStart} disabled={busy || !paired || state?.status !== "PLAN_APPROVED"}>Iniciar simulación</Button></div><ul className="space-y-1 text-sm">{tasks.map(task => <li key={task.id}><span className="type-data">{task.id}</span> · {task.depends_on.length ? `depende de ${task.depends_on.join(", ")}` : "sin dependencias"} · <StatusTag status={state?.tasks[task.id]?.status ?? "PENDING"} /></li>)}</ul>{state ? <ol className="max-h-40 overflow-auto border-l border-ink/20 pl-3 text-xs">{state.events.map(event => <li key={event.sequence}><span className="type-data">{event.sequence} · {event.kind}</span>{event.task_id ? ` · ${event.task_id}` : ""}</li>)}</ol> : null}</div>}
    <ErrorNote error={error} />
  </Panel>
}

// ── Projects ────────────────────────────────────────────────────────────────
export function ProjectsPanel({ overview, selectedId, onSelect, busy }: { overview: Overview; selectedId: string | null; onSelect: (id: string | null) => void; busy: boolean }) {
  const id = useId()
  return (
    <Panel title="Proyecto">
      {overview.registry_error ? (
        <Empty>
          El registro local de proyectos no es válido (<span className="type-data">{overview.registry_error}</span>). Revisa{" "}
          <code className="type-data">orchestor/.data/projects.json</code>.
        </Empty>
      ) : overview.projects.length === 0 ? (
        <Empty>
          No hay proyectos desechables registrados. Para crear uno de demostración, sin aprobar y sin ejecutar nada, ejecuta en{" "}
          <code className="type-data">orchestor/frontend</code>:
          <code className="type-data mt-2 block rounded bg-paper px-2 py-1.5 text-ink">npm run demo:project</code>
        </Empty>
      ) : (
        <div className="flex flex-col gap-2">
          <label htmlFor={id} className="text-sm text-ink-soft">
            Proyectos desechables registrados
          </label>
          <select id={id} name="project" className={fieldClass} value={selectedId ?? ""} disabled={busy} onChange={(e) => onSelect(e.target.value || null)}>
            <option value="">Sin proyecto</option>
            {overview.projects.map((p) => (
              <option key={p.id} value={p.id} disabled={p.status !== "AVAILABLE"}>
                {p.label}
                {p.status !== "AVAILABLE" ? ` (no disponible: ${p.reason})` : p.approved ? " · plan aprobado" : " · plan sin aprobar"}
              </option>
            ))}
          </select>
          <p className="text-xs text-ink-soft">Solo se abren proyectos del registro local. La sesión no abre otros repositorios.</p>
        </div>
      )}
    </Panel>
  )
}

// ── Agents ──────────────────────────────────────────────────────────────────
function CliDetail({ p }: { p: Provider }) {
  const c = p.cli
  if (c.status === "NOT_CHECKED") return <p className="text-sm text-ink-soft">CLI sin comprobar en esta ejecución del servidor.</p>
  if (c.status === "NOT_FOUND") return <p className="text-sm text-ink-soft">No se encontró <code className="type-data">{p.command}</code> en el PATH del servidor.</p>
  return (
    <dl className="m-0 text-sm">
      {c.status === "DETECTED" ? (
        <div className="flex justify-between gap-3 py-1">
          <dt className="text-ink-soft">Versión</dt>
          <dd className="type-data m-0 truncate">{c.version}</dd>
        </div>
      ) : (
        <div className="flex justify-between gap-3 py-1">
          <dt className="text-ink-soft">Detección</dt>
          <dd className="type-data m-0 text-alert">{c.reason}</dd>
        </div>
      )}
      <div className="flex justify-between gap-3 py-1">
        <dt className="text-ink-soft">Ejecutable</dt>
        <dd className="type-data m-0 truncate" title={c.canonical}>
          {c.canonical.split("/").slice(-2).join("/")}
        </dd>
      </div>
      {c.symlinked ? <p className="m-0 py-1 text-xs text-ink-soft">El PATH apunta a un enlace simbólico; se comprobó su destino canónico.</p> : null}
      {c.status === "DETECTED" ? (
        <div className="flex justify-between gap-3 py-1">
          <dt className="text-ink-soft">SHA-256</dt>
          <dd className="type-data m-0">{shortSha(c.executable_sha256, 16)}</dd>
        </div>
      ) : null}
    </dl>
  )
}

export function AgentsPanel({ providers, onDiscover, pending, error }: { providers: Provider[]; onDiscover: (name: ProviderName) => void; pending: ProviderName | null; error: ApiFailure | null }) {
  return (
    <Panel title="Agentes">
      <ul className="flex flex-col gap-4">
        {providers.map((p) => (
          <li key={p.name} className="rounded-md border border-ink/15 bg-paper/60 p-3">
            <div className="flex items-center justify-between gap-2">
              <h3 className="font-semibold">{p.label}</h3>
              <StatusTag status={p.cli.status} />
            </div>
            <div className="mt-2">
              <CliDetail p={p} />
            </div>
            <p className="mt-2 flex gap-2 text-sm text-gate-ink">
              <Lock className="mt-0.5 size-3.5 shrink-0" aria-hidden="true" />
              {p.inference.status === "BLOCKED" ? (
                <span>
                  Lanzador genérico B2 no disponible: <span className="type-data">{p.inference.code}</span>
                </span>
              ) : (
                <span>Inferencia sujeta a autorización por acción</span>
              )}
            </p>
            <p className="mt-1 text-xs text-ink-soft">Cuenta del proveedor: no verificada por ORCHESTOR.</p>
            <Button
              size="sm"
              variant="outline"
              className="mt-3"
              onClick={() => onDiscover(p.name)}
              disabled={pending !== null}
              aria-label={`Comprobar la CLI de ${p.label} ejecutando solo ${p.command} --version`}
            >
              {pending === p.name ? <LoaderCircle className="animate-spin" aria-hidden="true" /> : null}
              Comprobar CLI
            </Button>
          </li>
        ))}
      </ul>
      <p className="mt-3 text-xs text-ink-soft">
        «Comprobar CLI» ejecuta únicamente <code className="type-data">--version</code> a través del broker del motor. Nunca envía un prompt.
      </p>
      <ErrorNote error={error} />
    </Panel>
  )
}

// ── Operator pairing ────────────────────────────────────────────────────────
export function OperatorPanel({ paired, onPair, busy, error }: { paired: boolean; onPair: (code: string) => void; busy: boolean; error: ApiFailure | null }) {
  const [code, setCode] = useState("")
  const id = useId()
  return (
    <Panel title="Operador">
      {paired ? (
        <p className="flex gap-2 text-sm">
          <ShieldCheck className="mt-0.5 size-4 shrink-0 text-ok" aria-hidden="true" />
          Este navegador está emparejado con el servidor local. Las aprobaciones siguen exigiendo su frase y sus SHA.
        </p>
      ) : (
        <form
          className="flex flex-col gap-2"
          onSubmit={(e) => {
            e.preventDefault()
            onPair(code)
          }}
        >
          <label htmlFor={id} className="text-sm text-ink-soft">
            Código de operador. Lo muestra la terminal donde ejecutaste <code className="type-data">npm run api</code>.
          </label>
          <div className="flex gap-2">
            <input
              id={id}
              name="operator-code"
              className={cn(fieldClass, "type-data uppercase")}
              value={code}
              onChange={(e) => setCode(e.target.value)}
              placeholder="XXXX-XXXX"
              autoComplete="off"
              spellCheck={false}
              maxLength={9}
            />
            <Button type="submit" variant="ink" disabled={busy || code.trim().length < 9}>
              <KeyRound aria-hidden="true" />
              Emparejar
            </Button>
          </div>
          <p className="text-xs text-ink-soft">Necesario solo para aprobar planes, preparar tareas y verificar el estado.</p>
        </form>
      )}
      <ErrorNote error={error} />
    </Panel>
  )
}

// ── Chat ────────────────────────────────────────────────────────────────────
const QUICK = ["estado", "plan", "tareas", "proveedores", "aislamiento"]

export type WorkflowStage =
  | "RUN_CREATED"
  | "PLANNING"
  | "IMPLEMENTING"
  | "TESTING"
  | "AUDITING"
  | "REPAIRING"
  | "VERIFYING"
  | "COMPLETED"
  | "FAILED"
  | "CANCELLED"

export function phasedPlanRejection(events: RunEvent[]): string | null {
  const rejected = events.findLast(e => e.type === "phased_plan_rejected")
  const finished = events.findLast(e => e.type === "run_finished")
  const result = finished?.result as { mode?: string; phases?: unknown[]; mission_reason?: string; error?: string } | undefined
  const phasedRun = result?.mode === "phased" || events.some(e => e.type === "run_started" && e.mode === "phased")
  if (!rejected && !(phasedRun && finished && (!Array.isArray(result?.phases) || result.phases.length === 0))) return null
  const reason = rejected?.reason ?? result?.mission_reason ?? rejected?.error ?? result?.error
  const summary = typeof reason === "string" && reason.trim() ? reason : "motivo no disponible"
  const detail = rejected?.detail as { path?: unknown; cause?: { reason?: unknown } } | undefined
  if (typeof detail?.path === "string" && typeof detail.cause?.reason === "string") {
    const cause = detail.cause.reason === "STATEMENT" ? "STATEMENT (máx. 300 caracteres)" : detail.cause.reason
    return `${summary} · ${detail.path}: ${cause}`
  }
  return summary
}

export function deriveWorkflowStage(events: RunEvent[]): WorkflowStage | null {
  if (!events.length) return null
  const finished = [...events].reverse().find(e => e.type === "run_finished")
  if (finished) {
    if (finished.status === "VERIFIED") return "COMPLETED"
    if (finished.status === "FAILED") return "FAILED"
    if (finished.status === "CANCELLED") return "CANCELLED"
  }
  for (let i = events.length - 1; i >= 0; i--) {
    const e = events[i]
    if (e.type === "tests_started" && e.phase === "final") return "VERIFYING"
    if (e.type === "tests_completed" && e.phase === "final") return "VERIFYING"
    if (e.type === "provider_started" && e.phase === "correction") return "REPAIRING"
    if (e.type === "tests_started" && typeof e.phase === "string" && e.phase.startsWith("correction")) return "REPAIRING"
    if (e.type === "tests_completed" && typeof e.phase === "string" && e.phase.startsWith("correction")) return "REPAIRING"
    if (e.type === "audit_completed") return "AUDITING"
    if (e.type === "provider_started" && e.phase === "audit") return "AUDITING"
    if (e.type === "tests_started" && e.phase === "implementation") return "TESTING"
    if (e.type === "tests_completed" && e.phase === "implementation") return "TESTING"
    if (e.type === "provider_started" && e.phase === "implementation") return "IMPLEMENTING"
    if (e.type === "worktree_created" || e.type === "plan_created") return "PLANNING"
    if (e.type === "run_started") return "RUN_CREATED"
  }
  return "RUN_CREATED"
}

export interface WorkflowEvidence {
  stage: WorkflowStage | null
  implementer: string
  auditor: string
  invocations: number
  testExitCode: number | null
  testSummary: string | null
  testNetwork: "none" | "unix" | null
  auditVerdict: "PASS" | "FAIL" | "REPAIR" | "BLOCK" | null
  findingsCount: number
  blockingCount: number
  advisoryCount: number
  hasSeverity?: boolean
  changedFiles: string[]
  scopeViolations: string[]
  repairCount: number
  finalOutcome: string | null
  model?: string | null
  effort?: string | null
  implementerIncomplete?: boolean
}

export function extractEvidence(events: RunEvent[], currentProvider: ProviderName): WorkflowEvidence {
  const stage = deriveWorkflowStage(events)
  const phased = events.some(e => (e.type === "run_started" && e.mode === "phased") || (e.type === "run_finished" && (e.result as any)?.mode === "phased") || e.type.startsWith("phased_"))
  let implementer = phased ? "por planificar" : currentProvider
  let auditor = currentProvider === "claude" ? "codex" : "claude"
  let invocations = 0
  let testExitCode: number | null = null
  let testSummary: string | null = null
  let testNetwork: "none" | "unix" | null = null
  let auditVerdict: "PASS" | "FAIL" | "REPAIR" | "BLOCK" | null = null
  let findingsCount = 0
  let blockingCount = 0
  let advisoryCount = 0
  let hasSeverity = false
  let changedFiles: string[] = []
  let scopeViolations: string[] = []
  let repairCount = 0
  let finalOutcome: string | null = null
  let startedInvocations = 0
  let model: string | null = null
  let effort: string | null = null
  let implementerIncomplete = false

  for (const e of events) {
    if (!phased && e.type === "run_started" && typeof e.provider === "string") {
      implementer = e.provider as ProviderName
      auditor = implementer === "claude" ? "codex" : "claude"
    }
    if (e.type !== "provider_started" && typeof e.provider_invocations === "number") {
      invocations = Math.max(invocations, e.provider_invocations)
    }
    if (e.type === "provider_started") {
      startedInvocations++
      invocations = Math.max(invocations, startedInvocations, typeof e.invocation === "number" ? e.invocation : 0)
      if (typeof e.model === "string") model = e.model
      if (typeof e.effort === "string") effort = e.effort
    }
    if (e.type === "phased_plan_proposed") {
      const agents = [...new Set(((e as any).phases ?? []).flatMap((phase: any) => phase.assignments?.map((assignment: any) => assignment.agent) ?? []))]
      if (agents.length) implementer = agents.join(", ")
    }
    if (e.type === "provider_started" && (e.phase === "correction" || (typeof e.phase === "string" && e.phase.startsWith("repair-")))) {
      repairCount++
    }
    if ((e.type === "tests_started" || e.type === "tests_completed") && (e.test_network === "none" || e.test_network === "unix")) testNetwork = e.test_network
    if (e.type === "tests_completed") {
      if (typeof e.exit_code === "number") testExitCode = e.exit_code
      if (typeof e.passed === "number" && typeof e.total === "number") {
        testSummary = `${e.passed}/${e.total} pasadas (exit ${e.exit_code})`
      } else if (typeof e.exit_code === "number") {
        testSummary = `exit ${e.exit_code}`
      }
    }
    if (e.type === "audit_completed") {
      if (e.verdict === "PASS" || e.verdict === "FAIL" || e.verdict === "REPAIR" || e.verdict === "BLOCK") {
        auditVerdict = e.verdict
      }
      if (Array.isArray(e.findings)) {
        findingsCount = e.findings.length
        blockingCount = e.findings.filter((f: any) => f && f.severity === "blocking").length
        advisoryCount = e.findings.filter((f: any) => f && f.severity === "advisory").length
        hasSeverity = e.findings.some((f: any) => f && typeof f.severity === "string")
      } else {
        findingsCount = 0
        blockingCount = 0
        advisoryCount = 0
        hasSeverity = false
      }
      if ((e as any).engine_reason === "IMPLEMENTER_INCOMPLETE") implementerIncomplete = true
      if (Array.isArray(e.scope_violations)) scopeViolations = e.scope_violations as string[]
    }
    if (e.type === "run_finished") {
      finalOutcome = String(e.status)
      const res = e.result as Record<string, unknown> | undefined
      if (res) {
        if (typeof res.implementer === "string" && (!phased || res.implementer !== "phased")) implementer = res.implementer
        if (phased && Array.isArray(res.implementers) && res.implementers.length) implementer = res.implementers.join(", ")
        if (typeof res.auditor === "string") auditor = res.auditor
        if (typeof res.provider_invocations === "number") invocations = Math.max(invocations, res.provider_invocations)
        if (typeof res.planning_invocations === "number" && typeof res.phase_invocations === "number") invocations = Math.max(invocations, res.planning_invocations + res.phase_invocations)
        if (Array.isArray(res.changed_files)) changedFiles = res.changed_files as string[]
        if (Array.isArray(res.scope_violations)) scopeViolations = res.scope_violations as string[]
        if (Array.isArray(res.corrections)) repairCount = Math.max(repairCount, res.corrections.length)
        if (typeof res.audit_passed === "boolean" && auditVerdict === null) auditVerdict = res.audit_passed ? "PASS" : "FAIL"
        if (auditVerdict === null && typeof (res as any)?.audit?.verdict === "string") {
          const v = (res as any).audit.verdict
          if (v === "PASS" || v === "FAIL" || v === "REPAIR" || v === "BLOCK") auditVerdict = v
        }
        if (typeof res.model === "string") model = res.model
        if (typeof res.effort === "string") effort = res.effort
        const tests = res.tests as { final?: { exit_code?: number; passed?: number; total?: number } } | undefined
        if (tests?.final) {
          if (typeof tests.final.exit_code === "number") testExitCode = tests.final.exit_code
          if (typeof tests.final.passed === "number" && typeof tests.final.total === "number") {
            testSummary = `${tests.final.passed}/${tests.final.total} pasadas (exit ${tests.final.exit_code})`
          }
        }
      }
    }
  }

  return {
    stage,
    implementer,
    auditor,
    invocations,
    testExitCode,
    testSummary,
    testNetwork,
    auditVerdict,
    findingsCount,
    blockingCount,
    advisoryCount,
    hasSeverity,
    changedFiles,
    scopeViolations,
    repairCount,
    finalOutcome,
    model,
    effort,
    implementerIncomplete,
  }
}

export function ChatPanel({ messages, objectives, onSend, sending, error, runEvents = [], onCancel, provider = "codex", onProviderChange, mode = "single", dock, runStartedCount = 0 }: { messages: Message[]; objectives: Objective[]; onSend: (text: string) => Promise<boolean>; sending: boolean; error: ApiFailure | null; runEvents?: RunEvent[]; onCancel?: () => void; provider?: ProviderName; onProviderChange?: (provider: ProviderName) => void; mode?: RunMode; dock?: ReactNode; runStartedCount?: number }) {
  const [draft, setDraft] = useState("")
  const logRef = useRef<HTMLOListElement>(null)
  const isSubmittingRef = useRef(false)
  const inputId = useId()
  const lastStartedCount = useRef(runStartedCount)

  useEffect(() => {
    if (runStartedCount !== lastStartedCount.current) setDraft("")
    lastStartedCount.current = runStartedCount
  }, [runStartedCount])

  useEffect(() => {
    const log = logRef.current
    if (log) log.scrollTop = log.scrollHeight
  }, [messages.length])

  const submit = async (text: string) => {
    const value = text.trim()
    if (!value || sending || isSubmittingRef.current) return
    isSubmittingRef.current = true
    setDraft("")
    try {
      const ok = await onSend(value)
      if (!ok) {
        setDraft(value)
      }
    } finally {
      isSubmittingRef.current = false
    }
  }

  const evidence = extractEvidence(runEvents, provider)
  const endedWithoutTests = (evidence.finalOutcome === "FAILED" || evidence.finalOutcome === "CANCELLED" || evidence.finalOutcome === "BLOCKED") && !runEvents.some(e => e.type === "tests_started" || e.type === "tests_completed")
  const endedWithoutAudit = (evidence.finalOutcome === "FAILED" || evidence.finalOutcome === "CANCELLED" || evidence.finalOutcome === "BLOCKED") && !runEvents.some(e => e.type === "audit_completed" || (e.type === "provider_started" && ((e as any).role === "auditor" || e.phase === "audit")))

  let auditStatusText = "Pendiente"
  let auditColorClass = "text-ink"

  if (evidence.auditVerdict === "PASS") {
    auditStatusText = "Aprobada"
    auditColorClass = "text-ok"
  } else if (evidence.auditVerdict === "FAIL") {
    auditStatusText = "No aprobada"
    auditColorClass = "text-alert"
  } else if (evidence.auditVerdict === "BLOCK") {
    auditStatusText = "Bloqueada"
    auditColorClass = "text-alert"
  } else if (evidence.auditVerdict === "REPAIR") {
    const isTerminalFailure = evidence.finalOutcome === "FAILED" || evidence.finalOutcome === "CANCELLED" || evidence.finalOutcome === "BLOCKED"
    if (isTerminalFailure) {
      auditStatusText = "No aprobada (reparaciones agotadas)"
      auditColorClass = "text-alert"
    } else {
      auditStatusText = "Reparación pedida"
      auditColorClass = "text-ink"
    }
  } else {
    auditStatusText = endedWithoutAudit ? "no se ejecutó" : "Pendiente"
    auditColorClass = "text-ink"
  }

  let findingsSuffix = ""
  if (evidence.findingsCount > 0) {
    if (evidence.hasSeverity || evidence.blockingCount > 0 || evidence.advisoryCount > 0) {
      findingsSuffix = ` (${evidence.blockingCount} bloqueantes, ${evidence.advisoryCount} de estilo)`
    } else {
      findingsSuffix = ` (${evidence.findingsCount} hallazgos)`
    }
  }
  const isPhased = mode === "phased" || runEvents.some(e => (e.type === "plan_created" && (Boolean((e as any).phased_plan_sha256) || Boolean((e as any).plan?.phases) || Array.isArray((e as any).phases))) || e.type.startsWith("phase_") || e.type.startsWith("phased_"))
  const phasedTimeline = isPhased ? phaseTimeline(runEvents) : null
  const rejectionReason = isPhased ? phasedPlanRejection(runEvents) : null
  const finishedResult = evidence.finalOutcome === "FAILED" ? runEvents.findLast(e => e.type === "run_finished")?.result as { mission_reason?: string; error?: string } | undefined : undefined
  const failureReason = rejectionReason ?? finishedResult?.mission_reason ?? finishedResult?.error
  const runningPhase = phasedTimeline?.phases.find(p => p.status === "running")
  const runningPhaseIndex = runningPhase ? phasedTimeline!.phases.indexOf(runningPhase) + 1 : 0
  const phasedRunningBadge = runningPhase
    ? `Fase ${runningPhaseIndex}/${phasedTimeline!.phases.length} · ${runningPhase.title}`
    : null

  return (
    <Panel
      title="Chat con ORCHESTOR"
      className="castor-frame rounded-xl border-transparent shadow-[0_30px_80px_-44px_rgba(25,28,36,0.5)]"
      action={objectives.length ? <span className="type-data rounded-full border border-ink/15 bg-paper px-2.5 py-0.5 text-[0.75rem] text-ink-soft">{objectives.length} objetivo(s) guardado(s)</span> : null}
    >
      <ol ref={logRef} aria-live="polite" aria-label="Historial del chat" className="relative m-0 flex max-h-[26rem] min-h-[14rem] list-none flex-col gap-4 overflow-y-auto p-0 pr-1 lg:max-h-[min(36rem,62dvh)]">
        {messages.length === 0 ? (
          <li className="my-auto">
            <Empty>
              Escribe una tarea de programación para ejecutarla en el proyecto desechable seleccionado.
            </Empty>
          </li>
        ) : (
          messages.map((m) => (
            <li key={m.seq} className={cn("flex max-w-[88%] flex-col gap-1", m.role === "user" ? "items-end self-end" : "items-start self-start")}>
              <span aria-hidden="true" className={cn("castor-eyebrow px-1 text-[0.62rem]", m.role === "user" ? "text-ink-soft" : "text-cobalt")}>
                {m.role === "user" ? "Tú" : "ORCHESTOR"}
              </span>
              <div className={cn("rounded-2xl px-4 py-2.5", m.role === "user" ? "rounded-br-md bg-ink text-paper" : "rounded-bl-md border border-ink/12 bg-paper")}>
                <span className="sr-only">{m.role === "user" ? "Tú: " : "ORCHESTOR: "}</span>
                <p className="m-0 text-[0.95rem] whitespace-pre-wrap break-words [overflow-wrap:anywhere]">{m.text}</p>
              </div>
            </li>
          ))
        )}
      </ol>

      {runEvents.length ? (
        <section aria-label="Evidencia y progreso del flujo" className="mt-4 overflow-hidden rounded-xl border border-ink/12 bg-paper text-xs">
          <div className="flex flex-wrap items-center justify-between gap-2 border-b border-ink/10 bg-sheet/70 px-3.5 py-2.5">
            <div className="flex items-center gap-2">
              <span className="castor-eyebrow text-[0.66rem] text-ink-soft">Fase:</span>
              <span
                data-stage={rejectionReason ? "FAILED" : phasedRunningBadge ? "RUNNING" : evidence.stage}
                className={cn(
                  "type-data rounded-full px-2.5 py-0.5 text-[0.72rem] font-medium",
                  rejectionReason ? "bg-alert/15 text-alert" :
                  phasedRunningBadge ? "bg-cobalt text-primary-foreground animate-pulse" :
                  evidence.stage === "COMPLETED" ? "bg-ok/15 text-ok" :
                  evidence.stage === "FAILED" ? "bg-alert/15 text-alert" :
                  evidence.stage === "CANCELLED" ? "bg-ink/12 text-ink-soft" :
                  "bg-cobalt text-primary-foreground animate-pulse"
                )}
              >
                {rejectionReason ? "FAILED" : phasedRunningBadge ?? evidence.stage}
              </span>
              {failureReason ? <ErrorHumano codigo={failureReason} compact /> : null}
              {evidence.finalOutcome ? (
                <span
                  className={cn(
                    "rounded px-1.5 py-0.5 font-semibold text-[0.7rem]",
                    evidence.finalOutcome === "VERIFIED" ? "text-ok" :
                    evidence.finalOutcome === "FAILED" ? "text-alert" : "text-ink-soft"
                  )}
                >
                  {evidence.finalOutcome === "VERIFIED" ? "✓ VERIFICADO" : evidence.finalOutcome}
                </span>
              ) : null}
            </div>
            <div className="text-ink-soft">
              Invocaciones CLI: <span className="type-data font-semibold text-ink">{evidence.invocations}</span>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-px bg-ink/8 text-ink-soft sm:grid-cols-4">
            <div className="bg-paper px-3.5 py-2.5">
              <span className="castor-eyebrow block text-[0.62rem]">Implementador</span>
              <span className="mt-0.5 block font-semibold text-ink">{evidence.implementer}</span>
            </div>
            <div className="bg-paper px-3.5 py-2.5">
              <span className="castor-eyebrow block text-[0.62rem]">Auditor</span>
              <span className="mt-0.5 block font-semibold text-ink">{evidence.auditor}</span>
            </div>
            <div className="bg-paper px-3.5 py-2.5">
              <span className="castor-eyebrow block text-[0.62rem]">Pruebas</span>
              <span className={cn("mt-0.5 block font-semibold", evidence.testExitCode === 0 ? "text-ok" : evidence.testExitCode !== null ? "text-alert" : "text-ink")}>
                {evidence.testSummary ?? (endedWithoutTests ? "no se ejecutó" : "Pendiente")}
              </span>
              {evidence.testNetwork && <span className="mt-0.5 block text-xs">pruebas: {evidence.testNetwork === "unix" ? "solo sockets locales" : "sin red"}</span>}
            </div>
            <div className="bg-paper px-3.5 py-2.5">
              <span className="castor-eyebrow block text-[0.62rem]">Auditoría</span>
              <span className={cn("mt-0.5 block font-semibold", auditColorClass)}>
                {`${auditStatusText}${findingsSuffix}`}
              </span>
            </div>
          </div>

          {evidence.implementerIncomplete ? (
            <div className="border-t border-ink/10 bg-gate/10 px-3.5 py-2 font-medium text-gate-ink flex items-center justify-between">
              <span>El implementador terminó sin escribir sus archivos; se reparará sin gastar una auditoría</span>
              <span className="font-mono text-[10px] text-ink-soft">IMPLEMENTER_INCOMPLETE</span>
            </div>
          ) : null}

          {evidence.repairCount > 0 ? (
            <div className="border-t border-ink/10 px-3.5 py-2 text-ink-soft">
              <span>Iteraciones de corrección: <span className="type-data font-semibold text-ink">{evidence.repairCount}</span></span>
            </div>
          ) : null}

          <div className="border-t border-ink/10 px-3.5 py-2">
            <div className="flex flex-wrap items-baseline gap-1.5">
              <span className="font-semibold text-ink-soft">Cambios Git aprobados:</span>
              {evidence.changedFiles.length > 0 ? (
                <span className="font-mono font-semibold text-ok">{evidence.changedFiles.join(", ")}</span>
              ) : (
                <span className="italic text-ink-soft">ninguno confirmado</span>
              )}
            </div>
            {evidence.scopeViolations.length > 0 ? (
              <div className="mt-1 text-alert">
                <span className="font-semibold">Archivos fuera de alcance detectados:</span>{" "}
                <span className="font-mono">{evidence.scopeViolations.join(", ")}</span>
              </div>
            ) : null}
          </div>

          {/* Human Event Feed */}
          <div aria-label="Eventos de la ejecución" className="mx-2 mb-2 flex flex-col gap-1.5 rounded-lg border border-white/10 bg-sheet/40 p-2.5 text-xs">
            <span className="text-[11px] font-semibold text-ink-soft">Actividad reciente</span>
            {(() => {
              const humanEvents = runEvents
                .map((ev, i) => ({ ev, exp: explicarEvento(ev), idx: i }))
                .filter(item => item.exp !== null)

              // Deduplicate repeated scheduler_state
              const deduped: typeof humanEvents = []
              for (const item of humanEvents) {
                if (item.ev.type === "scheduler_state" && deduped.length > 0 && deduped[deduped.length - 1].ev.type === "scheduler_state") {
                  continue
                }
                deduped.push(item)
              }

              return deduped.slice(-12).map(({ ev, exp, idx }) => {
                const finalMsg = typeof (ev as any).final_message === "string" ? (ev as any).final_message : null
                const agent = String((ev as any).agent ?? (ev as any).provider ?? "Codex")
                const agentLabel = agent.charAt(0).toUpperCase() + agent.slice(1)
                const toneClass = exp!.gravedad === "error" ? "text-alert" : exp!.gravedad === "aviso" ? "text-gate-ink" : exp!.gravedad === "exito" ? "text-ok" : "text-ink-soft"

                return (
                  <div key={"human-" + (ev.id ?? idx) + "-" + ev.type} className="flex flex-col gap-0.5 border-b border-white/[.04] pb-1 last:border-b-0">
                    <div className="flex items-center gap-2">
                      <span aria-hidden="true" className={cn("text-sm leading-none", toneClass)}>•</span>
                      <span className={cn("font-medium leading-snug", toneClass)}>{exp!.texto}</span>
                    </div>
                    {finalMsg ? (
                      <details className="ml-4 text-[11px] text-ink-soft cursor-pointer">
                        <summary className="hover:text-ink text-river">Mensaje final de {agentLabel}</summary>
                        <pre className="mt-1 max-h-36 overflow-y-auto whitespace-pre-wrap rounded bg-paper/60 p-2 font-mono text-[10px] text-ink">{finalMsg.slice(0, 1500)}</pre>
                      </details>
                    ) : null}
                  </div>
                )
              })
            })()}
          </div>

          {/* Technical Console (Collapsible) */}
          <details className="mx-2 mb-2 text-[11px] text-ink-soft">
            <summary className="cursor-pointer py-1 text-ink-soft hover:text-ink select-none">Registro técnico</summary>
            <div role="status" aria-live="polite" className="castor-console mt-1 max-h-40 overflow-y-auto rounded-lg p-2.5 font-mono text-[0.75rem] leading-relaxed">
            {runEvents.slice(-24).map((event, idx) => {
              let lineContent = ""
              const isPhasedPlan = event.type === "plan_created" && (Boolean((event as any).phased_plan_sha256) || Boolean((event as any).plan?.phases) || Array.isArray((event as any).phases))

              if (event.type === "phased_plan_proposed") {
                const phases = Array.isArray((event as any).phases) ? (event as any).phases : []
                const planned = phases.reduce((count: number, phase: any) => count + (Number(phase.limits?.max_provider_invocations) || 0), 1)
                const sha = String((event as any).plan_sha256 ?? "")
                lineContent = `plan propuesto · ${phases.length} fases · ${planned} invocaciones previstas · plan ${sha.slice(0, 8)}`
              } else if (event.type === "dependencies_installed") {
                lineContent = `dependencias instaladas (${String((event as any).package_count ?? 0)} paquetes, lockfile ${String((event as any).lockfile_sha256 ?? "").slice(0, 8)})`
              } else if (event.type === "phased_plan_rejected") {
                lineContent = `plan rechazado · ${rejectionReason ?? "motivo no disponible"}`
              } else if (isPhasedPlan) {
                const count = (event as any).plan?.phases?.length ?? (Array.isArray((event as any).phases) ? (event as any).phases.flat().length : (phasedTimeline?.phases.length ?? 0))
                const sha = String((event as any).phased_plan_sha256 ?? (event as any).plan_sha256 ?? (event as any).plan?.sha256 ?? "")
                const shortSha = sha.length >= 8 ? `${sha.slice(0, 4)}…${sha.slice(-4)}` : sha
                lineContent = `plan por fases · ${count} fases${shortSha ? ` · plan ${shortSha}` : ""}`
              } else if (event.type === "phase_started") {
                const pId = (event as any).phase_id ?? (event as any).phase
                let phaseNum: string | number = ""
                if (phasedTimeline && pId) {
                  const idx = phasedTimeline.phases.findIndex(p => p.id === pId)
                  if (idx >= 0) phaseNum = idx + 1
                }
                if (!phaseNum && typeof pId === "string") {
                  const match = pId.match(/\d+/)
                  phaseNum = match ? match[0] : pId
                }
                const title = (event as any).title ?? (pId ? phasedTimeline?.phases.find(p => p.id === pId)?.title : "") ?? (typeof pId === "string" ? pId : "")
                const numPart = phaseNum ? `fase ${phaseNum}` : "fase"
                const titlePart = title ? ` · ${title}` : ""
                lineContent = `${numPart}${titlePart} · inicio`
              } else if (event.type === "phase_completed") {
                const pId = (event as any).phase_id ?? (event as any).phase
                let phaseNum: string | number = ""
                if (phasedTimeline && pId) {
                  const idx = phasedTimeline.phases.findIndex(p => p.id === pId)
                  if (idx >= 0) phaseNum = idx + 1
                }
                if (!phaseNum && typeof pId === "string") {
                  const match = pId.match(/\d+/)
                  phaseNum = match ? match[0] : pId
                }
                const title = (event as any).title ?? (pId ? phasedTimeline?.phases.find(p => p.id === pId)?.title : "") ?? (typeof pId === "string" ? pId : "")
                const numPart = phaseNum ? `fase ${phaseNum}` : "fase"
                const titlePart = title ? ` · ${title}` : ""
                const statusText = (event as any).status === "VERIFIED"
                  ? "VERIFIED"
                  : `FAILED${(event as any).reason ? ` · ${dependencyErrorText(String((event as any).reason))}` : ""}`
                lineContent = `${numPart}${titlePart} · ${statusText}`
              } else {
                const result = event.result as Record<string, unknown> | undefined
                const tests = result?.tests as { final?: { exit_code?: number; output?: string } } | undefined
                const details = event.type === "plan_created"
                  ? ((event as any).repository_root || (event as any).allowed_paths
                      ? `${(event as any).repository_root ? ` · ${(event as any).repository_root}` : ""}${(event as any).allowed_paths ? ` · alcance ${JSON.stringify((event as any).allowed_paths)}` : ""}`
                      : "")
                  : event.type === "worktree_created" ? ((event as any).worktree_path ? ` · worktree ${String((event as any).worktree_path)}` : "")
                  : event.type === "tests_completed" ? `${(event as any).command ? ` · ${(event as any).command}` : ""}${typeof (event as any).exit_code === "number" ? ` exit ${(event as any).exit_code}` : ""}${typeof (event as any).output === "string" && (event as any).output ? ` · ${(event as any).output.slice(-350)}` : ""}`
                  : event.type === "audit_completed" ? ((event as any).findings ? ` · hallazgos ${JSON.stringify((event as any).findings)}` : "")
                  : event.type === "provider_failed" ? ` · ${String((event as any).error ?? "fallo sin detalle")}`
                  : event.type === "run_finished" ? `${(event as any).status ? ` · ${(event as any).status}` : ""}${result?.mission_reason ? ` · ${dependencyErrorText(String(result.mission_reason))}` : ""}${result?.changed_files ? ` · archivos ${JSON.stringify(result.changed_files)}` : ""}${tests?.final ? ` · pruebas ${tests.final.exit_code === 0 ? "PASS" : "FAIL"}` : ""}${result?.audit_passed !== undefined ? ` · auditoría ${result.audit_passed ? "PASS" : "FAIL"}` : ""}${typeof tests?.final?.output === "string" && tests.final.output ? ` · ${tests.final.output.slice(-350)}` : ""}`
                  : typeof event.text === "string" && event.text ? ` · ${event.text}` : ""
                const provider = typeof event.provider === "string" && event.provider ? ` · ${event.provider}` : ""
                const phase = typeof event.phase === "string" && event.phase ? ` · ${event.phase}` : ""
                const verdict = typeof event.verdict === "string" && event.verdict ? ` · ${event.verdict}` : ""
                lineContent = `${event.type ?? ""}${provider}${phase}${verdict}${details}`
              }

              return (
                <p key={`${event.id ?? idx}-${event.type}`} className="m-0 py-0.5 break-words text-white/80">
                  <span aria-hidden="true" className="mr-1.5 text-river">›</span>
                  {lineContent}
                </p>
              )
            })}
            {rejectionReason && !runEvents.some(e => e.type === "phased_plan_rejected") ? <p className="m-0 py-0.5 break-words text-white/80"><span aria-hidden="true" className="mr-1.5 text-river">›</span>plan rechazado · {rejectionReason}</p> : null}
            </div>
          </details>
        </section>
      ) : null}

      {/* Optional slot just above the composer (the orders screen docks the mission trace here). */}
      {dock ? <div className="mt-4">{dock}</div> : null}
      <div className="mt-5 flex flex-wrap items-center gap-1.5" aria-label="Comandos rápidos">
        {QUICK.map((q) => (
          <Button key={q} size="sm" variant="ghost" className="type-data h-7 border border-ink/15 bg-paper px-2.5 text-ink-soft hover:border-ink/35 hover:text-ink" onClick={() => submit(q)} disabled={sending}>
            {q}
          </Button>
        ))}
      </div>
      {/* Composer: the message and the provider choice read as one order card. */}
      <div className="mt-3 rounded-xl border border-ink/20 bg-paper transition-[border-color,box-shadow] has-[textarea:focus-visible]:border-cobalt has-[textarea:focus-visible]:shadow-[0_0_0_3px_color-mix(in_oklab,var(--color-cobalt)_22%,transparent)]">
        <form
          className="flex flex-col gap-2"
          onSubmit={(e) => {
            e.preventDefault()
            submit(draft)
          }}
        >
          <label htmlFor={inputId} className="sr-only">
            Mensaje para ORCHESTOR
          </label>
          <div className="flex items-end gap-2 p-2">
            <textarea
              id={inputId}
              rows={2}
              maxLength={2000}
              className="block min-h-[3.25rem] w-full resize-y border-0 bg-transparent px-2.5 py-2 text-[0.98rem] text-ink placeholder:text-ink-soft/80 focus-visible:outline-hidden disabled:cursor-not-allowed disabled:opacity-60"
              name="message"
              autoComplete="off"
              placeholder="Por ejemplo: Construye JCVH…"
              value={draft}
              disabled={sending}
              onChange={(e) => setDraft(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter" && !e.shiftKey && !e.nativeEvent.isComposing) {
                  e.preventDefault()
                  submit(draft)
                }
              }}
            />
            <Button type="submit" size="icon" className="size-10" aria-label="Enviar mensaje" disabled={sending || !draft.trim()}>
              {sending ? <LoaderCircle className="animate-spin" aria-hidden="true" /> : <SendHorizontal aria-hidden="true" />}
            </Button>
          </div>
          {mode === "phased" ? <p className={`m-0 px-4 text-xs ${draft.trim().length > 1200 ? "text-alert" : "text-ink-soft"}`}>{draft.trim().length}/1200 caracteres{draft.trim().length > 1200 ? " · El objetivo supera el máximo de 1200 caracteres" : ""}</p> : null}
        </form>
        <div className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 border-t border-ink/10 px-3.5 py-2.5">
          {mode === "single" ? <label className="flex flex-wrap items-center gap-x-2.5 gap-y-1 text-sm text-ink-soft">Proveedor (modo de un proveedor)
            <select aria-label="Proveedor (modo de un proveedor)" className="castor-select rounded-md border border-ink/20 bg-sheet py-1.5 pl-2.5 text-sm text-ink transition-colors hover:border-ink/40 focus-visible:border-cobalt focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-cobalt disabled:cursor-not-allowed disabled:opacity-60" value={provider} onChange={event => onProviderChange?.(event.target.value as ProviderName)} disabled={sending}>
              <option value="codex">Codex CLI</option>
              <option value="claude">Claude Code</option>
            </select>
          </label> : <p className="m-0 text-sm text-ink-soft">{mode === "gravity-codex" ? "Flujo: Gravity planifica y audita · Codex implementa" : "Flujo: Claude supervisa y audita · Codex y Gravity implementan"}</p>}
          <span className="type-data text-[0.7rem] text-ink-soft">Enter envía · Mayús+Enter, nueva línea</span>
        </div>
      </div>
      {sending ? <Button className="mt-3 hover:border-alert hover:text-alert" size="sm" variant="outline" onClick={onCancel}>Cancelar ejecución</Button> : null}
      <ErrorNote error={error} />
    </Panel>
  )
}

// ── Task detail (acceptance + verification commands = the plan's tests) ────
export function TaskDetail({ task, project }: { task: PlanTask; project: Available }) {
  const attempt = project.attempts[task.id]
  return (
    <div className="mt-4 rounded-md border border-ink/15 bg-paper/60 p-4">
      <div className="flex flex-wrap items-center gap-2">
        <h3 className="type-data text-[0.95rem]">{task.id}</h3>
        <StatusTag status={project.tasks[task.id]?.status ?? "DESCONOCIDO"} />
      </div>
      <dl className="mt-3 grid gap-x-6 gap-y-3 text-sm sm:grid-cols-2">
        <div>
          <dt className="text-ink-soft">Responsable</dt>
          <dd className="m-0">
            {task.owner} · {task.provider.name === "claude" ? "Claude Code" : "Codex CLI"} <span className="type-data">({task.provider.model})</span>
          </dd>
        </div>
        <div>
          <dt className="text-ink-soft">Alcance de escritura</dt>
          <dd className="type-data m-0">{task.write_scope.join(", ")}</dd>
        </div>
        <div>
          <dt className="text-ink-soft">Depende de</dt>
          <dd className="m-0">{task.depends_on.length ? task.depends_on.join(", ") : "Nada: primera ola"}</dd>
        </div>
        <div>
          <dt className="text-ink-soft">Worktree</dt>
          <dd className="type-data m-0">{project.tasks[task.id]?.worktree ?? "sin preparar"}</dd>
        </div>
        <div className="sm:col-span-2">
          <dt className="text-ink-soft">Criterios de aceptación</dt>
          <dd className="m-0">
            <ul className="list-disc pl-5">
              {task.acceptance_criteria.map((c) => (
                <li key={c}>{c}</li>
              ))}
            </ul>
          </dd>
        </div>
        <div className="sm:col-span-2">
          <dt className="text-ink-soft">Pruebas</dt>
          <dd className="m-0">
            {attempt?.audit_status ? (
              <>
                Auditoría del intento <span className="type-data">{attempt.attempt_id}</span>: <StatusTag status={attempt.audit_status} />
              </>
            ) : (
              "Sin ejecutar: las verificaciones corren en la auditoría de una propuesta del flujo genérico B2, y no hay propuestas disponibles porque su lanzador está bloqueado."
            )}
          </dd>
        </div>
      </dl>
    </div>
  )
}

// ── Approvals ───────────────────────────────────────────────────────────────
export function ApprovalsPanel({
  project,
  isolation,
  paired,
  busy,
  error,
  onApprove,
  onNext,
  onVerify,
  lastResult,
}: {
  project: Available | null
  isolation: IsolationStatus
  paired: boolean
  busy: "approve" | "next" | "verify" | null
  error: ApiFailure | null
  onApprove: (token: string) => void
  onNext: () => void
  onVerify: () => void
  lastResult: string | null
}) {
  const [token, setToken] = useState("")
  const tokenId = useId()
  if (!project)
    return (
      <Panel title="Aprobaciones humanas">
        <Empty>Selecciona un proyecto para ver qué decisiones esperan tu aprobación.</Empty>
      </Panel>
    )
  const awaiting = Object.entries(project.tasks).filter(([, t]) => t.status === "AWAITING_INFERENCE_APPROVAL")
  const audited = Object.entries(project.attempts).filter(([, a]) => a.status === "AUDITED" && !a.approved)
  return (
    <Panel title="Aprobaciones humanas">
      <div className="flex flex-col gap-5">
        <div>
          <h3 className="font-semibold">Plan</h3>
          {project.approved_at ? (
            <p className="mt-1 flex gap-2 text-sm">
              <ShieldCheck className="mt-0.5 size-4 shrink-0 text-ok" aria-hidden="true" />
              Aprobado el {new Date(project.approved_at).toLocaleString("es")}. Recibo en la auditoría.
            </p>
          ) : (
            <form
              className="mt-2 flex flex-col gap-2"
              onSubmit={(e) => {
                e.preventDefault()
                onApprove(token)
              }}
            >
              <dl className="m-0 rounded-md bg-paper px-3 py-1">
                <Sha label="SHA del plan" value={project.plan_hash} />
                <Sha label="Commit base" value={project.base_sha} />
              </dl>
              <label htmlFor={tokenId} className="text-sm text-ink-soft">
                Escribe <span className="type-data text-ink">I_APPROVE_ORCHESTOR_PLAN</span> para aprobar exactamente este plan sobre este commit.
              </label>
              <input id={tokenId} name="approval-phrase" className={cn(fieldClass, "type-data")} value={token} onChange={(e) => setToken(e.target.value)} autoComplete="off" spellCheck={false} />
              <Button type="submit" variant="gate" disabled={!paired || busy !== null || !token}>
                {busy === "approve" ? <LoaderCircle className="animate-spin" aria-hidden="true" /> : null}
                Aprobar plan
              </Button>
              {!paired ? <p className="text-xs text-ink-soft">Empareja este navegador en el panel Operador para habilitarlo.</p> : null}
            </form>
          )}
        </div>

        <div>
          <h3 className="font-semibold">Siguiente tarea</h3>
          <p className="mt-1 text-sm text-ink-soft">
            Prepara un worktree desechable para la próxima tarea lista y se detiene en <span className="type-data">AWAITING_INFERENCE_APPROVAL</span>. No invoca
            ningún proveedor.
          </p>
          <div className="mt-2 flex flex-wrap gap-2">
            <Button size="sm" variant="ink" onClick={onNext} disabled={!paired || busy !== null || !project.approved_at}>
              {busy === "next" ? <LoaderCircle className="animate-spin" aria-hidden="true" /> : null}
              Preparar siguiente tarea
            </Button>
            <Button size="sm" variant="outline" onClick={onVerify} disabled={!paired || busy !== null}>
              {busy === "verify" ? <LoaderCircle className="animate-spin" aria-hidden="true" /> : null}
              Verificar y recuperar
            </Button>
          </div>
          {lastResult ? (
            <p role="status" className="type-data mt-2 rounded bg-paper px-2 py-1.5 text-[0.78rem]">
              {lastResult}
            </p>
          ) : null}
        </div>

        <div>
          <h3 className="font-semibold">Inferencia</h3>
          {awaiting.length === 0 ? (
            <p className="mt-1 text-sm text-ink-soft">Ninguna tarea espera autorización de inferencia.</p>
          ) : (
            <ul className="mt-2 flex flex-col gap-2">
              {awaiting.map(([id]) => (
                <li key={id} className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-gate/60 bg-gate/8 px-3 py-2 text-sm">
                  <span className="type-data">{id}</span>
                  <Button size="sm" variant="outline" disabled aria-disabled="true" title={isolation.evidence} className="h-auto max-w-full py-1.5 text-left whitespace-normal">
                    <Lock aria-hidden="true" />
                    Autorizar inferencia: {isolation.code}
                  </Button>
                </li>
              ))}
            </ul>
          )}
        </div>

        <div>
          <h3 className="font-semibold">Propuestas auditadas</h3>
          {audited.length === 0 ? (
            <p className="mt-1 text-sm text-ink-soft">Sin propuestas auditadas pendientes. Sin inferencia no hay propuestas que revisar.</p>
          ) : (
            <ul className="mt-2 text-sm">
              {audited.map(([id, a]) => (
                <li key={id}>
                  <span className="type-data">{id}</span> · intento <span className="type-data">{a.attempt_id}</span>: la aprobación por propuesta se hace con la CLI del motor.
                </li>
              ))}
            </ul>
          )}
        </div>
      </div>
      <ErrorNote error={error} />
    </Panel>
  )
}

// ── Audit ───────────────────────────────────────────────────────────────────
export function AuditPanel({ project, isolation }: { project: Available | null; isolation: IsolationStatus }) {
  return (
    <Panel title="Auditoría">
      <dl className="m-0 divide-y divide-ink/10 text-sm">
        <div className="flex items-baseline justify-between gap-3 py-1.5">
          <dt className="text-ink-soft">Aislamiento del lanzador genérico B2</dt>
          <dd className="m-0">
            <StatusTag status={isolation.code} />
          </dd>
        </div>
        <p className="py-1.5 text-xs text-ink-soft">{isolation.evidence}</p>
        {project ? (
          <>
            <div className="flex items-baseline justify-between gap-3 py-1.5">
              <dt className="text-ink-soft">Integridad de recibos</dt>
              <dd className="m-0">
                <StatusTag status={project.integrity} />
              </dd>
            </div>
            <Sha label="SHA del plan" value={project.plan_hash} />
            <Sha label="Commit base" value={project.base_sha} />
            <Sha label="SHA actual (motor)" value={project.current_sha} />
            <Sha label={`HEAD de ${project.repo.name}`} value={project.repo.head} title={project.repo.path} />
            <div className="flex items-baseline justify-between gap-3 py-1.5">
              <dt className="text-ink-soft">HEAD coincide</dt>
              <dd className={cn("m-0", project.head_matches ? "text-ok" : "text-alert")}>{project.head_matches ? "Sí" : "No: las aprobaciones quedarían obsoletas"}</dd>
            </div>
          </>
        ) : null}
      </dl>
      {project ? (
        <>
          <h3 className="mt-4 font-semibold">Recibos ({project.receipts.length})</h3>
          <ol className="mt-2 flex max-h-64 flex-col gap-1.5 overflow-y-auto text-sm">
            {[...project.receipts].reverse().map((r) => (
              <li key={r.hash} className="rounded border border-ink/10 bg-paper/70 px-2.5 py-1.5">
                <div className="flex flex-wrap items-baseline justify-between gap-2">
                  <span className="type-data text-[0.78rem]">{r.kind}</span>
                  <time className="text-xs text-ink-soft" dateTime={r.at}>
                    {new Date(r.at).toLocaleString("es")}
                  </time>
                </div>
                <span className="type-data text-[0.72rem] text-ink-soft">
                  {r.task_id ? `${r.task_id} · ` : ""}
                  {shortSha(r.hash, 20)}
                </span>
              </li>
            ))}
          </ol>
        </>
      ) : null}
    </Panel>
  )
}

export function BridgeInboxPanel({ state, selectedProjectId, busy, error, onSelect, onPrepare }: { state: { status: "ready"; data: BridgeInbox } | { status: "error"; error: ApiFailure }; selectedProjectId: string | null; busy: boolean; error: ApiFailure | null; onSelect: (requestId: string) => void; onPrepare: (input: { request_id: string; project_id: string; specification: string }) => void }) {
  const [selected, setSelected] = useState<Extract<BridgeInbox["receipts"][number], { kind: "TASK_PROPOSAL" }> | null>(null)
  const [specification, setSpecification] = useState("")
  if (state.status === "error") return <Panel title="Bridge Inbox"><p className="text-sm text-ink-soft">No se pudo leer la bandeja. Usa «Recargar» para reintentar.</p><ErrorNote error={state.error} /></Panel>
  const { connection, receipts } = state.data
  return (
    <Panel title="Bridge Inbox" action={<StatusTag status={connection} />}>
      <p className="text-sm text-ink-soft">Observación de solicitudes recibidas desde GitHub. No crea, aprueba ni ejecuta tareas.</p>
      {receipts.length === 0 ? <Empty>No hay recibos del puente observados todavía.</Empty> : <ol className="mt-3 flex max-h-72 flex-col gap-2 overflow-y-auto text-sm">
        {receipts.map((receipt) => <li key={receipt.request_id} className="rounded border border-ink/10 bg-paper/70 p-2.5">
          <div className="flex flex-wrap items-baseline justify-between gap-2"><span className="type-data">{receipt.request_id}</span><time className="text-xs text-ink-soft" dateTime={receipt.processed_at}>{new Date(receipt.processed_at).toLocaleString("es")}</time></div>
          <p className="mt-1"><span className="type-data">{receipt.kind}</span> · <StatusTag status={receipt.status} /></p>
          {receipt.kind === "TASK_PROPOSAL" ? <>
            <p className="mt-1 text-xs font-semibold text-alert">PROPUESTA RECIBIDA — NO APROBADA — NO EJECUTADA</p>
            <p className="mt-1 text-xs text-ink-soft">Proyecto indicado: <span className="type-data">{receipt.project}</span> · propietario solicitado: <span className="type-data">{receipt.requested_owner}</span></p>
            <p className="mt-1 whitespace-pre-wrap text-xs text-ink-soft">Objetivo: {receipt.objective}</p>
            <Button size="sm" variant="outline" className="mt-2" disabled={busy} onClick={() => { setSelected(receipt); onSelect(receipt.request_id) }}>Preparar tarea para revisión</Button>
          </> : <p className="mt-1 text-xs text-ink-soft">Solicitud recibida; no se ejecutó ninguna tarea.</p>}
          <p className="mt-1 text-xs text-ink-soft">Issue <a className="underline" href={`https://github.com/Osarii/orchestor-control/issues/${receipt.issue}`} target="_blank" rel="noreferrer">#{receipt.issue}</a> · agentes invocados: {receipt.agent_invocations}</p>
        </li>)}
      </ol>}
      {selected ? <div className="mt-3 rounded border border-ink/15 bg-paper p-3"><h3 className="text-sm font-semibold">Revisión de promoción</h3><p className="mt-1 text-xs text-ink-soft">Solicitud {selected.request_id} · Issue #{selected.issue} · proyecto declarado {selected.project} · responsable sugerido {selected.requested_owner}. No aprueba ni ejecuta nada.</p><p className="mt-1 text-xs text-ink-soft">Proyecto registrado seleccionado: <span className="type-data">{selectedProjectId ?? "ninguno"}</span>. Commit base: se obtiene exclusivamente al confirmar desde el registro local.</p><label className="mt-2 block text-sm text-ink-soft">Especificación aprobada por operador<textarea aria-label="Especificación para promoción" className={cn(fieldClass, "mt-1 min-h-28 font-mono text-xs")} value={specification} onChange={event => setSpecification(event.target.value)} maxLength={96 * 1024} placeholder="Pega el Markdown compatible con Plan v2; si falta información se guardará NEEDS_INPUT." /></label><p className="mt-1 text-xs text-ink-soft">Riesgos: la propuesta externa no aporta permisos, rutas, comandos ni aprobación. Los campos incompletos quedan como NEEDS_INPUT.</p><Button className="mt-2" disabled={busy || !selectedProjectId} onClick={() => selectedProjectId && onPrepare({ request_id: selected.request_id, project_id: selectedProjectId, specification })}>Confirmar preparación del borrador</Button><ErrorNote error={error} /></div> : null}
    </Panel>
  )
}

// ── Session events ──────────────────────────────────────────────────────────
const EVENT_LABEL: Record<string, string> = {
  SESSION_CREATED: "Sesión creada",
  SESSION_RECOVERED: "Sesión recuperada",
  PROJECT_SELECTED: "Proyecto seleccionado",
  OBJECTIVE_RECORDED: "Objetivo guardado",
  PROVIDER_DISCOVERY: "CLI comprobada",
  ENGINE_PLAN_APPROVAL: "Aprobación de plan",
  ENGINE_NEXT_TASK: "Preparar siguiente tarea",
  ENGINE_VERIFY: "Verificación",
}

export function EventsPanel({ events }: { events: SessionEvent[] }) {
  return (
    <Panel title="Eventos de la sesión">
      {events.length === 0 ? (
        <Empty>Aún no hay eventos.</Empty>
      ) : (
        <ol className="flex max-h-72 flex-col gap-1.5 overflow-y-auto text-sm">
          {events.map((e) => {
            const outcome = typeof e.payload.outcome === "string" ? e.payload.outcome : null
            const code = typeof e.payload.code === "string" ? e.payload.code : null
            return (
              <li key={e.seq} className="flex flex-wrap items-baseline justify-between gap-x-3 border-b border-ink/10 pb-1.5">
                <span>
                  {EVENT_LABEL[e.kind] ?? e.kind}
                  {outcome ? <span className={cn("ml-2 text-xs", outcome === "OK" ? "text-ok" : "text-alert")}>{outcome === "OK" ? "aceptada" : `rechazada ${code ?? ""}`}</span> : null}
                </span>
                <time className="text-xs text-ink-soft" dateTime={e.created_at}>
                  {new Date(e.created_at).toLocaleTimeString("es")}
                </time>
              </li>
            )
          })}
        </ol>
      )}
    </Panel>
  )
}
