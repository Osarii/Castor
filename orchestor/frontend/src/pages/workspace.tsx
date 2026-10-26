import { ErrorHumano } from "@/components/ui/error-humano"
import { explicar } from "@/lib/explicar"
import { lazy, Suspense, useCallback, useEffect, useState } from "react"
import { Link, useLocation, useParams, useSearchParams } from "react-router"
import { ArrowLeft, Lock, RefreshCw } from "lucide-react"
import { BrandLockup } from "@/components/landing/site-nav"
import { Button, buttonVariants } from "@/components/ui/button"
import { Empty, Panel, StatusTag } from "@/components/workspace/panel"
import { AgentsPanel, ApprovalsPanel, AuditPanel, BridgeInboxPanel, ChatPanel, DirectorPanel, ErrorNote, EventsPanel, M0ExecutionPanel, M0WorkflowPanel, OperatorPanel, ProjectsPanel, SupervisedPanel, TaskDetail } from "@/components/workspace/panels"
import { api, ApiFailure, bootstrap, type BridgeInbox, type DirectorDraft, type M0Execution, type M0Workflow, type Overview, type ProjectView, type ProviderName, type SessionDetail, type SupervisedWorkflow } from "@/lib/api"
import { asFailure, useOpenSession } from "@/lib/hooks"
import { shortSha } from "@/lib/utils"

const DagView = lazy(() => import("@/components/workspace/dag-view"))
type Available = Extract<ProjectView, { status: "AVAILABLE" }>
type BridgeState = { status: "ready"; data: BridgeInbox } | { status: "error"; error: ApiFailure }
type Loaded = { detail: SessionDetail; overview: Overview; paired: boolean; drafts: DirectorDraft[]; supervised: SupervisedWorkflow | null; bridge: BridgeState }

function draftWaves(draft: DirectorDraft) {
  const remaining = new Map((draft.plan?.tasks ?? []).map((task) => [task.id, task]))
  const done = new Set<string>(); const waves: string[][] = []
  while (remaining.size) {
    const wave = [...remaining.values()].filter((task) => task.depends_on.every((id) => done.has(id)))
    if (!wave.length) return []
    waves.push(wave.map((task) => task.id)); wave.forEach((task) => { remaining.delete(task.id); done.add(task.id) })
  }
  return waves
}

function useWorkspace(sessionId: string) {
  const [state, setState] = useState<{ status: "loading" } | { status: "ready"; data: Loaded } | { status: "error"; error: ApiFailure }>({ status: "loading" })
  const load = useCallback(async () => {
    try {
      const [detail, overview, boot, draftList, supervised, bridge] = await Promise.all([api.session(sessionId), api.overview(), bootstrap(), api.drafts(sessionId), api.supervised(sessionId).catch(() => ({ workflow: null })), api.bridgeInbox().then((data) => ({ status: "ready" as const, data })).catch((error) => ({ status: "error" as const, error: asFailure(error) }))])
      setState({ status: "ready", data: { detail, overview, paired: boot.paired, drafts: draftList.drafts, supervised: supervised.workflow, bridge } })
    } catch (error) {
      setState({ status: "error", error: asFailure(error) })
    }
  }, [sessionId])
  useEffect(() => {
    setState({ status: "loading" })
    load()
  }, [load])
  const patch = useCallback((fn: (d: Loaded) => Loaded) => setState((s) => (s.status === "ready" ? { status: "ready", data: fn(s.data) } : s)), [])
  return { state, load, patch }
}

function SessionMissing({ error }: { error: ApiFailure }) {
  const { state, open } = useOpenSession()
  const missing = error.code === "SESSION_NOT_FOUND"
  const exp = error.code ? explicar(error.code, { detalle: error.message }) : null
  return (
    <main id="contenido" className="mx-auto flex min-h-dvh max-w-xl flex-col justify-center gap-5 px-4">
      <h1 className="type-title text-4xl">{missing ? "Esta sesión no existe" : (exp?.titulo ?? "Mission Control no está disponible")}</h1>
      <div className="text-ink-soft space-y-2">
        {missing ? (
          <p>El identificador no corresponde a ninguna sesión de este navegador. Puedes recuperar tu sesión más reciente o crear una.</p>
        ) : error.kind === "unreachable" ? (
          <p>El servidor local no responde. Inícialo con npm run api en orchestor/frontend y vuelve a intentarlo.</p>
        ) : exp ? (
          <>
            <p className="font-semibold text-ink">{exp.titulo}</p>
            <p>{exp.detalle}</p>
            {exp.queHacer ? <p className="text-cobalt font-medium">Qué hacer: {exp.queHacer}</p> : null}
            <details className="text-xs text-ink-soft cursor-pointer">
              <summary className="hover:text-ink">Detalles técnicos</summary>
              <span className="font-mono text-[11px] ml-1">{error.message} ({error.code})</span>
            </details>
          </>
        ) : (
          <p>{error.message} ({error.code})</p>
        )}
      </div>
      <div className="flex flex-wrap gap-3">
        <Button onClick={open} disabled={state.status === "opening"}>
          {state.status === "opening" ? "Abriendo sesión…" : "Abrir sesión de orquestación"}
        </Button>
        <Link to="/" className={buttonVariants({ variant: "outline" })}>
          Volver a la portada
        </Link>
      </div>
      {state.status === "error" ? <ErrorNote error={state.error} /> : null}
    </main>
  )
}

export default function WorkspacePage() {
  const { sessionId = "" } = useParams()
  const location = useLocation()
  const outcome = (location.state as { outcome?: "CREATED" | "RECOVERED" } | null)?.outcome
  const { state, load, patch } = useWorkspace(sessionId)
  // The selected task lives in the URL (?tarea=) so it can be linked and survives reloads.
  const [searchParams, setSearchParams] = useSearchParams()
  const selectedTask = searchParams.get("tarea")
  const setSelectedTask = useCallback(
    (id: string | null) =>
      setSearchParams(
        (params) => {
          const next = new URLSearchParams(params)
          if (id) next.set("tarea", id)
          else next.delete("tarea")
          return next
        },
        { replace: true, state: location.state },
      ),
    [setSearchParams, location.state],
  )
  const [busy, setBusy] = useState<{ project?: boolean; chat?: boolean; pair?: boolean; director?: boolean; promotion?: boolean; discover?: ProviderName | null; engine?: "approve" | "next" | "verify" | null }>({})
  const [errors, setErrors] = useState<Partial<Record<"project" | "chat" | "pair" | "director" | "promotion" | "discover" | "engine", ApiFailure | null>>>({})
  const [lastResult, setLastResult] = useState<string | null>(null)
  const [supervisedBusy, setSupervisedBusy] = useState(false)
  const [supervisedError, setSupervisedError] = useState<ApiFailure | null>(null)
  const [m0, setM0] = useState<M0Execution | null>(null)
  const [m0Busy, setM0Busy] = useState(false)
  const [m0Error, setM0Error] = useState<ApiFailure | null>(null)
  const [m0Workflow, setM0Workflow] = useState<M0Workflow | null>(null)
  useEffect(() => {
    if (state.status !== "ready" || state.data.detail.project?.status !== "AVAILABLE") return setM0(null)
    const draft = state.data.drafts[0]; const task = draft?.plan?.tasks[0]
    if (!draft || !task) return setM0(null)
    let live = true
    const refresh = () => api.m0Events(sessionId, draft.id, task.id).then(({ execution }) => { if (live) setM0(execution) }).catch(() => undefined)
    refresh(); const timer = window.setInterval(refresh, 1000)
    return () => { live = false; window.clearInterval(timer) }
  }, [sessionId, state])
  useEffect(() => {
    if (state.status !== "ready" || state.data.detail.project?.status !== "AVAILABLE" || !state.data.drafts[0]) return setM0Workflow(null)
    let live = true; const draft = state.data.drafts[0]
    const refresh = () => api.m0Workflow(sessionId, draft.id).then(({ workflow }) => { if (live) setM0Workflow(workflow) }).catch(() => undefined)
    refresh(); const timer = window.setInterval(refresh, 1000); return () => { live = false; window.clearInterval(timer) }
  }, [sessionId, state])

  const run = useCallback(
    async <T,>(slot: "project" | "chat" | "pair" | "director" | "promotion" | "discover" | "engine", busyValue: unknown, work: () => Promise<T>): Promise<T | null> => {
      setBusy((b) => ({ ...b, [slot]: busyValue }))
      setErrors((e) => ({ ...e, [slot]: null }))
      try {
        return await work()
      } catch (error) {
        setErrors((e) => ({ ...e, [slot]: asFailure(error) }))
        return null
      } finally {
        setBusy((b) => ({ ...b, [slot]: slot === "discover" || slot === "engine" ? null : false }))
      }
    },
    [],
  )
  const refreshDetail = useCallback(async () => {
    try {
      const detail = await api.session(sessionId)
      patch((d) => ({ ...d, detail }))
    } catch {
      /* the panel that triggered the refresh already shows its own result */
    }
  }, [patch, sessionId])

  if (state.status === "loading")
    return (
      <p role="status" className="p-8 text-ink-soft">
        Cargando la sesión…
      </p>
    )
  if (state.status === "error") return <SessionMissing error={state.error} />

  const { detail, overview, paired } = state.data
  const drafts = state.data.drafts
  const currentDraft = drafts[0] ?? null
  const project = detail.project
  const available: Available | null = project && project.status === "AVAILABLE" ? project : null
  const task = available && selectedTask ? available.plan.tasks.find((t) => t.id === selectedTask) ?? null : null

  const selectProject = (projectId: string | null) =>
    run("project", true, async () => {
      const result = await api.selectProject(sessionId, projectId)
      setSelectedTask(null)
      setLastResult(null)
      patch((d) => ({ ...d, detail: { ...d.detail, session: result.session, project: result.project } }))
      await refreshDetail()
    })
  const send = async (text: string) => {
    const result = await run("chat", true, () => api.send(sessionId, text))
    if (!result) return false
    patch((d) => ({
      ...d,
      detail: {
        ...d.detail,
        messages: [...d.detail.messages, ...result.messages],
        objectives: result.objective ? [...d.detail.objectives, result.objective] : d.detail.objectives,
      },
    }))
    return true
  }

  const discover = (name: ProviderName) =>
    run("discover", name, async () => {
      const result = await api.discover(name, sessionId)
      patch((d) => ({ ...d, overview: { ...d.overview, providers: result.providers } }))
      await refreshDetail()
    })
  const pair = (code: string) =>
    run("pair", true, async () => {
      await api.pair(code)
      patch((d) => ({ ...d, paired: true }))
    })
  const createDraft = (input: { objective: string; specification: string }) =>
    run("director", true, async () => {
      const result = await api.createDraft(sessionId, input)
      patch((d) => ({ ...d, drafts: [result.draft, ...d.drafts] }))
      await refreshDetail()
    })
  const importDraft = (plan: object) =>
    run("director", true, async () => {
      const result = await api.importDraft(sessionId, plan)
      patch((d) => ({ ...d, drafts: [result.draft, ...d.drafts] }))
      await refreshDetail()
    })
  const createFixtureDraft = (input: { objective: string; specification: string; provider: ProviderName; model: string; budget: { timeout_ms: number; context_bytes: number; output_bytes: number } }) =>
    run("director", true, async () => {
      const result = await api.createFixtureDraft(sessionId, input)
      patch((d) => ({ ...d, drafts: [result.draft, ...d.drafts] }))
      await refreshDetail()
    })
  const selectTaskProposal = (requestId: string) => run("promotion", true, () => api.selectTaskProposal(sessionId, requestId))
  const prepareTaskPromotion = (input: { request_id: string; project_id: string; specification: string }) => run("promotion", true, async () => {
    const result = await api.prepareTaskPromotion(sessionId, input)
    patch((d) => ({ ...d, drafts: [result.draft, ...d.drafts.filter((draft) => draft.id !== result.draft.id)] }))
    await refreshDetail()
  })
  const engine = (kind: "approve" | "next" | "verify", token = "") =>
    available &&
    run("engine", kind, async () => {
      try {
        const result =
          kind === "approve"
            ? await api.approvePlan(available.id, { plan_sha: available.plan_hash, base_sha: available.base_sha, token, session_id: sessionId })
            : kind === "next"
              ? await api.next(available.id, sessionId)
              : await api.verify(available.id, sessionId)
        patch((d) => ({ ...d, detail: { ...d.detail, project: result.project } }))
        const summary =
          "receipt" in result
            ? `${result.receipt.kind} · ${shortSha(result.receipt.hash, 16)}`
            : `${String(result.result.status ?? result.result.schema ?? "OK")}${result.result.task_id ? ` · ${String(result.result.task_id)}` : ""} · provider_invocations ${String(result.result.provider_invocations ?? 0)}`
        setLastResult(summary)
      } finally {
        await refreshDetail()
      }
    })
  const supervised = async (work: () => Promise<SupervisedWorkflow>) => { setSupervisedBusy(true); setSupervisedError(null); try { const workflow = await work(); patch(value => ({ ...value, supervised: workflow })); await refreshDetail() } catch (error) { setSupervisedError(asFailure(error)) } finally { setSupervisedBusy(false) } }
  const handoff = async (taskId: string) => { try { const { handoff: value } = await api.handoff(sessionId, taskId); const url = URL.createObjectURL(new Blob([value.markdown], { type: "text/markdown" })); const link = document.createElement("a"); link.href = url; link.download = `${taskId}-operator-handoff.md`; link.click(); URL.revokeObjectURL(url); await api.supervised(sessionId).then(value => patch(data => ({ ...data, supervised: value.workflow }))) } catch (error) { setSupervisedError(asFailure(error)) } }
  const preview = async (newTab: boolean) => { try { const value = await api.supervisedPreview(sessionId); if (!value.url) throw new ApiFailure("http", "PREVIEW_NOT_REGISTERED", "No hay una URL de vista previa registrada para este proyecto."); if (newTab) window.open(value.url, "_blank", "noopener,noreferrer"); else window.location.assign(value.url) } catch (error) { setSupervisedError(asFailure(error)) } }
  const m0Action = async (action: (draft: DirectorDraft, taskId: string, execution: M0Execution | null) => Promise<{ execution: M0Execution }>) => { if (!currentDraft?.plan?.tasks[0]) return; setM0Busy(true); setM0Error(null); try { setM0((await action(currentDraft, currentDraft.plan.tasks[0].id, m0)).execution) } catch (error) { setM0Error(asFailure(error)) } finally { setM0Busy(false) } }
  const m0WorkflowAction = async (action: (draft: DirectorDraft) => Promise<{ workflow: M0Workflow }>) => { if (!currentDraft?.plan) return; setM0Busy(true); setM0Error(null); try { setM0Workflow((await action(currentDraft)).workflow) } catch (error) { setM0Error(asFailure(error)) } finally { setM0Busy(false) } }

  return (
    <div className="min-h-dvh">
      <a href="#contenido" className="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-4 focus:z-50 focus:rounded focus:bg-ink focus:px-3 focus:py-2 focus:text-paper">
        Saltar al contenido
      </a>
      <header className="sticky top-0 z-30 border-b border-ink/15 bg-paper/92 backdrop-blur-sm">
        <div className="mx-auto flex max-w-[96rem] flex-wrap items-center justify-between gap-x-6 gap-y-2 px-4 py-3 sm:px-6">
          <div className="flex flex-wrap items-center gap-x-5 gap-y-1">
            <Link to="/" className="rounded-sm" aria-label="OSARII ORCHESTOR, volver a la portada">
              <BrandLockup />
            </Link>
            <span className="text-sm text-ink-soft">
              Mission Control · sesión <span translate="no" className="type-data text-ink">{detail.session.id.slice(0, 8)}</span>
              {outcome ? <> · {outcome === "CREATED" ? "creada ahora" : "recuperada"}</> : null}
            </span>
          </div>
          <div className="flex flex-wrap items-center gap-3 text-sm">
            <span className="flex items-center gap-1.5">
              <Lock className="size-3.5 text-gate-ink" aria-hidden="true" />
              <span className="text-ink-soft">Inferencia</span> <StatusTag status={overview.isolation.code} />
            </span>
            <span className="text-ink-soft">Permisos concedidos: ninguno</span>
            <Button size="sm" variant="ghost" onClick={load} aria-label="Recargar el estado del motor">
              <RefreshCw aria-hidden="true" /> Recargar
            </Button>
            <Link to="/" className={buttonVariants({ variant: "outline", size: "sm" })}>
              <ArrowLeft aria-hidden="true" /> Portada
            </Link>
          </div>
        </div>
      </header>

      <main id="contenido" className="mx-auto grid max-w-[96rem] gap-4 px-4 py-5 sm:px-6 xl:grid-cols-[19rem_minmax(0,1fr)_25rem]">
        <h1 className="sr-only">Mission Control de ORCHESTOR</h1>
        <div className="flex flex-col gap-4">
          <ProjectsPanel overview={overview} selectedId={detail.session.project_id} onSelect={selectProject} busy={Boolean(busy.project)} />
          {errors.project ? <ErrorNote error={errors.project} /> : null}
          <AgentsPanel providers={overview.providers} onDiscover={discover} pending={busy.discover ?? null} error={errors.discover ?? null} />
          <OperatorPanel paired={paired} onPair={pair} busy={Boolean(busy.pair)} error={errors.pair ?? null} />
        </div>

        <div className="flex min-w-0 flex-col gap-4">
          <DirectorPanel draft={currentDraft} history={drafts} onCreate={createDraft} onFixture={createFixtureDraft} onImport={importDraft} busy={Boolean(busy.director)} error={errors.director ?? null} />
          <M0ExecutionPanel draft={currentDraft} execution={m0} paired={paired} busy={m0Busy} error={m0Error} sessionId={sessionId} projectLabel={project?.label ?? "NOT_AVAILABLE"} onPrepare={() => m0Action((draft, taskId) => api.m0Prepare(sessionId, draft.id, taskId))} onApprove={() => m0Action((draft, taskId, execution) => api.m0Approve(sessionId, draft.id, taskId, execution?.plan_sha ?? "", execution?.base_sha ?? ""))} onStart={() => m0Action((draft, taskId) => api.m0Start(sessionId, draft.id, taskId))} onCancel={() => m0Action((draft, taskId) => api.m0Cancel(sessionId, draft.id, taskId))} />
          <M0WorkflowPanel draft={currentDraft} workflow={m0Workflow} paired={paired} busy={m0Busy} error={m0Error} onPrepare={() => m0WorkflowAction(draft => api.m0WorkflowPrepare(sessionId, draft.id))} onApprove={() => m0WorkflowAction(draft => api.m0WorkflowApprove(sessionId, draft.id, m0Workflow?.plan_sha ?? "", m0Workflow?.base_sha ?? ""))} onStart={() => m0WorkflowAction(draft => api.m0WorkflowStart(sessionId, draft.id))} />
          <SupervisedPanel draft={currentDraft} workflow={state.data.supervised} busy={supervisedBusy} error={supervisedError} onPrepare={() => currentDraft && supervised(() => api.prepareSupervised(sessionId, currentDraft.id).then(({ workflow }) => workflow))} onHandoff={handoff} onReport={(taskId, report) => supervised(() => api.reportSupervised(sessionId, taskId, report).then(({ workflow }) => workflow))} onReview={(taskId, reviewState, commitSha) => supervised(() => api.reviewSupervised(sessionId, taskId, reviewState, commitSha).then(({ workflow }) => workflow))} onPreview={preview} />
          {currentDraft?.plan ? (
            <Panel title="DAG del borrador estructurado" action={<StatusTag status={currentDraft.status} />}>
              <Suspense fallback={<div className="h-[22rem] rounded-md border border-ink/15 bg-paper" role="status" aria-label="Cargando grafo" />}>
                <DagView tasks={currentDraft.plan.tasks} waves={draftWaves(currentDraft)} statuses={Object.fromEntries(currentDraft.plan.tasks.map((t) => [t.id, { status: "PENDING" }]))} selected={null} onSelect={() => undefined} />
              </Suspense>
            </Panel>
          ) : null}
          <Panel title="Plan y grafo de tareas" action={available ? <StatusTag status={available.approved_at ? "APPROVED" : "PENDING"} /> : null}>
            {!project ? (
              <Empty>Esta sesión no tiene proyecto. Elige un proyecto registrado para ver su plan, su DAG y sus recibos.</Empty>
            ) : project.status === "UNAVAILABLE" ? (
              <div className="py-2">
                <ErrorHumano codigo={project.reason ?? "PROJECT_UNAVAILABLE"} />
              </div>
            ) : (
              <>
                <p className="measure text-[0.95rem]">{project.plan.objective}</p>
                <p className="mt-1 text-sm text-ink-soft">
                  {project.plan.tasks.length} tareas en {project.waves?.length ?? 0} olas · plan <span className="type-data">{shortSha(project.plan_hash)}</span> · revisión {project.revision}
                </p>
                <div className="mt-4">
                  {project.waves ? (
                    <Suspense fallback={<div className="h-[22rem] rounded-md border border-ink/15 bg-paper" role="status" aria-label="Cargando grafo" />}>
                      <DagView tasks={project.plan.tasks} waves={project.waves} statuses={project.tasks} selected={selectedTask} onSelect={setSelectedTask} />
                    </Suspense>
                  ) : (
                    <Empty>
                      El motor rechazó el DAG: <span className="type-data">{project.dag_error}</span>
                    </Empty>
                  )}
                </div>
                {task ? <TaskDetail task={task} project={project} /> : <p className="mt-3 text-sm text-ink-soft">Selecciona una tarea del grafo para ver su alcance, criterios y pruebas.</p>}
              </>
            )}
          </Panel>
          <ChatPanel messages={detail.messages} objectives={detail.objectives} onSend={send} sending={Boolean(busy.chat)} error={errors.chat ?? null} />
        </div>

        <div className="flex flex-col gap-4">
          <ApprovalsPanel
            project={available}
            isolation={overview.isolation}
            paired={paired}
            busy={busy.engine ?? null}
            error={errors.engine ?? null}
            onApprove={(token) => engine("approve", token)}
            onNext={() => engine("next")}
            onVerify={() => engine("verify")}
            lastResult={lastResult}
          />
          <BridgeInboxPanel state={state.data.bridge} selectedProjectId={detail.session.project_id} busy={Boolean(busy.promotion)} error={errors.promotion ?? null} onSelect={selectTaskProposal} onPrepare={prepareTaskPromotion} />
          <AuditPanel project={available} isolation={overview.isolation} />
          <EventsPanel events={detail.events} />
        </div>
      </main>
    </div>
  )
}
