export function deriveDefaultPhaseId(timeline: { phases: Array<{ id: string; status: string }> } | null, activeRun: boolean): string | null {
  if (!timeline || timeline.phases.length === 0) return null
  if (activeRun) {
    const running = timeline.phases.find(p => p.status === "running")
    if (running) return running.id
    return timeline.phases[0].id
  }
  // Execution inactive or finished: primera fase failed o blocked; si no hay, la última verificada.
  const failedOrBlocked = timeline.phases.find(p => p.status === "failed" || p.status === "blocked")
  if (failedOrBlocked) return failedOrBlocked.id
  const verified = timeline.phases.filter(p => p.status === "verified")
  if (verified.length > 0) return verified[verified.length - 1].id
  return timeline.phases[0].id
}

import { lazy, Suspense, useCallback, useEffect, useMemo, useRef, useState, type FormEvent, type ReactNode } from "react"
import { Link, useParams } from "react-router"
import { ChevronDown, KeyRound, LoaderCircle, Menu, TriangleAlert, X } from "lucide-react"
import { BrandLockup } from "@/components/landing/site-nav"
import { CastorTile } from "@/components/brand/castor-emblem"
import { AgentMark } from "@/components/brand/agent-icons"
import { AddIcon, ArrowLeftIcon, ClockIcon, DashboardIcon, FolderIcon, LayersIcon, MessageIcon, PanelLeftCloseIcon, PanelRightIcon, ShieldCheckIcon, TestTubeIcon } from "@/components/icons/huge"
import { ChatPanel, phasedPlanRejection } from "@/components/workspace/panels"
import { MissionS0Panel, OperatorAuthNotice } from "@/components/workspace/mission-s0-panel"
import { Button, buttonVariants } from "@/components/ui/button"
import { StatusBadge, type BadgeTone } from "@/components/ui/status-badge"
import { AgentTrace } from "@/components/ui/agent-trace"
import { ApiFailure, api, type LiveProject, type MissionReadiness, type ProviderName, type RunEvent, type RunMode, type SessionDetail } from "@/lib/api"
import { adaptLiveRun, isMissionRun, type LiveRunView } from "@/components/m0-observability/live-run-adapter"
import { buildMissionTrace } from "@/components/m0-observability/mission-trace"
import { dependencyErrorText, phaseTimeline, type PhaseStatus } from "@/components/m0-observability/phase-timeline"
import { asFailure } from "@/lib/hooks"
import { cn } from "@/lib/utils"

// The detailed Mission Control views are heavy and only shown on demand: load them when opened.
const M0ObservabilityDashboard = lazy(() => import("@/components/m0-observability").then(m => ({ default: m.M0ObservabilityDashboard })))
const RunInsightsPanel = lazy(() => import("@/components/workspace/run-insights-panel").then(m => ({ default: m.RunInsightsPanel })))

const FIELD = "castor-select block w-full rounded-lg border border-white/10 bg-paper py-2 pl-3 text-sm text-ink transition-colors hover:border-white/25 focus-visible:border-river focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-river disabled:cursor-not-allowed disabled:opacity-60"
const ICON_BTN = "grid size-9 shrink-0 place-items-center rounded-lg text-ink-soft transition-colors hover:bg-white/[.06] hover:text-ink focus-visible:outline-2 focus-visible:outline-river"

type LoadState = { status: "loading" } | { status: "ready"; detail: SessionDetail } | { status: "error"; error: ApiFailure }

const readPref = (key: string, fallback: boolean) => { try { const v = localStorage.getItem(key); return v === null ? fallback : v === "1" } catch { return fallback } }
const writePref = (key: string, value: boolean) => { try { localStorage.setItem(key, value ? "1" : "0") } catch {} }
const wide = (query: string) => typeof window !== "undefined" && typeof window.matchMedia === "function" && window.matchMedia(query).matches

/** Ticks once a second while `active`, so an in-flight trace keeps growing. */
function useNow(active: boolean) {
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    if (!active) return
    setNow(Date.now())
    const id = window.setInterval(() => setNow(Date.now()), 1000)
    return () => window.clearInterval(id)
  }, [active])
  return now
}

function agentTone(state: string): { tone: BadgeTone; label: string } {
  switch (state) {
    case "RUNNING": return { tone: "run", label: "trabaja" }
    case "COMPLETED": case "PASS": return { tone: "ok", label: "hecho" }
    case "FAILED": case "BLOCK": case "INTERRUPTED": return { tone: "alert", label: state === "BLOCK" ? "bloqueado" : state === "FAILED" ? "falló" : "interrumpido" }
    case "PENDING": return { tone: "idle", label: "en cola" }
    case "CANCELED": return { tone: "idle", label: "cancelado" }
    default: return { tone: "gate", label: state.toLowerCase() }
  }
}

function runTone(active: boolean, finalStatus: string | null): { tone: BadgeTone; label: string } {
  if (active) return { tone: "run", label: "en curso" }
  if (finalStatus === "VERIFIED") return { tone: "ok", label: "verificada" }
  if (finalStatus === "CANCELLED") return { tone: "idle", label: "cancelada" }
  if (finalStatus) return { tone: "alert", label: finalStatus === "BLOCKED" ? "bloqueada" : "fallida" }
  return { tone: "idle", label: "en espera" }
}

const formatElapsed = (ms: number) => { const s = Math.round(ms / 1000); return s < 60 ? `${s} s` : `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}` }

const RailHeading = ({ children }: { children: ReactNode }) => <h2 className="m-0 mb-2 text-xs font-medium text-ink-soft">{children}</h2>

export function derivePhasedPlannedAgents(evts: RunEvent[], configuredImplementers: string[] = []) {
  let supervisorState: string = "PENDING"
  let implementerState: string = "PENDING"
  let auditorState: string = "PENDING"

  let planCreated = false
  let supervisorRan = false
  let implementerRan = false
  let auditorRan = false
  const implementerStates = new Map<string, string>()

  const hasStarted = evts.some(e => e.type === "run_started")
  if (hasStarted) supervisorState = "RUNNING"

  for (const e of evts) {
    if (e.type === "plan_created") {
      planCreated = true
      supervisorState = "COMPLETED"
    } else if (e.type === "phase_started") {
      if (implementerState === "COMPLETED") {
        implementerState = "PENDING"
      }
      if (auditorState === "COMPLETED") {
        auditorState = "PENDING"
      }
    } else if (e.type === "provider_started") {
      const isAuditor = (e as any).role === "auditor" || (e as any).phase === "audit" || (typeof (e as any).phase === "string" && (e as any).phase.startsWith("audit"))
      const isSupervisor = (e as any).role === "supervisor"
      if (isAuditor) {
        auditorRan = true
        auditorState = "RUNNING"
      } else if (isSupervisor) {
        supervisorRan = true
        supervisorState = "RUNNING"
      } else {
        implementerRan = true
        implementerState = "RUNNING"
        implementerStates.set(String((e as any).agent ?? e.provider), "RUNNING")
      }
    } else if (e.type === "provider_completed") {
      const isAuditor = (e as any).role === "auditor" || (e as any).phase === "audit" || (typeof (e as any).phase === "string" && (e as any).phase.startsWith("audit"))
      const isSupervisor = (e as any).role === "supervisor"
      if (isAuditor) {
        auditorState = "COMPLETED"
      } else if (isSupervisor) {
        supervisorState = "COMPLETED"
      } else {
        implementerState = "COMPLETED"
        implementerStates.set(String((e as any).agent ?? e.provider), "COMPLETED")
      }
    } else if (e.type === "provider_failed") {
      const isAuditor = (e as any).role === "auditor" || (e as any).phase === "audit" || (typeof (e as any).phase === "string" && (e as any).phase.startsWith("audit"))
      const isSupervisor = (e as any).role === "supervisor"
      if (isAuditor) {
        auditorState = "FAILED"
      } else if (isSupervisor) {
        supervisorState = "FAILED"
      } else {
        implementerState = "FAILED"
        implementerStates.set(String((e as any).agent ?? e.provider), "FAILED")
      }
    } else if (e.type === "audit_completed") {
      if ((e as any).verdict === "PASS") {
        auditorState = "COMPLETED"
      } else {
        auditorState = "FAILED"
      }
    } else if (e.type === "phase_completed") {
      if ((e as any).status === "VERIFIED") {
        if (implementerRan) implementerState = "COMPLETED"
        if (auditorRan) auditorState = "COMPLETED"
      }
    } else if (e.type === "run_finished") {
      if ((e as any).status === "VERIFIED") {
        if (implementerRan) implementerState = "COMPLETED"
        if (auditorRan) auditorState = "COMPLETED"
      }
    }
  }

  // El supervisor queda como "hecho" cuando se creó el plan
  if (planCreated && supervisorState !== "FAILED") {
    supervisorState = "COMPLETED"
  }

  const finished = evts.some(e => e.type === "run_finished")
  const proposed = evts.findLast(e => e.type === "phased_plan_proposed") as any
  const named: string[] = (proposed?.phases?.flatMap((phase: any) => phase.assignments?.map((assignment: any) => assignment.agent) ?? []) ?? configuredImplementers)
    .filter((agent: unknown): agent is string => typeof agent === "string" && agent.length > 0)
  const implementers = [...new Set(named)]
  const toBadge = (st: string, ran: boolean) => {
    if (finished && !ran) return { tone: "idle" as BadgeTone, label: "no se ejecutó" }
    if (st === "PENDING") return { tone: "idle" as BadgeTone, label: "en espera" }
    return agentTone(st)
  }

  return [
    { key: "claude-supervisor", agent: "claude", role: "supervisa", detail: "Claude Code", ...toBadge(supervisorState, supervisorRan) },
    ...(implementers.length ? implementers : ["por planificar"]).map(agent => ({ key: `${agent}-implementer`, agent, role: "implementa", detail: agent === "codex" ? "Codex CLI" : agent, ...toBadge(implementerStates.get(agent) ?? (implementers.length > 1 ? "PENDING" : implementerState), implementerStates.has(agent) || (implementers.length <= 1 && implementerRan)) })),
    { key: "claude-auditor", agent: "claude", role: "audita", detail: "Claude Code", ...toBadge(auditorState, auditorRan) },
  ]
}

export function formatTokensK(tokens: number): string {
  if (typeof tokens !== "number" || !Number.isFinite(tokens) || tokens < 0) {
    return "no informado"
  }
  const k = tokens / 1000
  return `${k.toLocaleString("es-ES", { minimumFractionDigits: 0, maximumFractionDigits: 1 })}k`
}

export function formatModelEffort(model?: string | null, effort?: string | null): string {
  const m = model?.trim() ? model.trim() : "por defecto"
  const e = effort?.trim() ? effort.trim() : "por defecto"
  return `${m} / ${e}`
}

export interface AgentMetrics {
  config: Record<string, { model: string | null; effort: string | null }>
  tokens: Record<string, { total_tokens: number; input_tokens: number; output_tokens: number; cache_read_tokens: number; hasUsage: boolean }>
  invocations: Record<string, number>
  totalReportedTokens: number | null
  unreportedAgents: string[]
}

export function parseAgentMetrics(events: RunEvent[]): AgentMetrics {
  const config: Record<string, { model: string | null; effort: string | null }> = {}
  const tokens: Record<string, { total_tokens: number; input_tokens: number; output_tokens: number; cache_read_tokens: number; hasUsage: boolean }> = {}
  const invocations: Record<string, number> = {}

  for (const e of events) {
    if (e.type === "provider_started") {
      const agentKey = String((e as any).agent ?? (e as any).provider ?? "").toLowerCase()
      if (agentKey) {
        invocations[agentKey] = (invocations[agentKey] ?? 0) + 1
        const model = typeof (e as any).model === "string" && (e as any).model.trim() ? (e as any).model.trim() : null
        const effort = typeof (e as any).effort === "string" && (e as any).effort.trim() ? (e as any).effort.trim() : null
        if (model !== null || effort !== null) {
          config[agentKey] = { model, effort }
        }
      }
    }

    if (e.type === "provider_state" && (e as any).final === true) {
      const agentKey = String((e as any).agent ?? (e as any).provider ?? "").toLowerCase()
      const rawUsage = (e as any).usage
      if (agentKey && rawUsage && typeof rawUsage === "object") {
        const total = rawUsage.total_tokens
        if (typeof total === "number" && Number.isFinite(total) && total >= 0) {
          if (!tokens[agentKey]) {
            tokens[agentKey] = { total_tokens: 0, input_tokens: 0, output_tokens: 0, cache_read_tokens: 0, hasUsage: true }
          }
          tokens[agentKey].total_tokens += total
          tokens[agentKey].hasUsage = true

          if (typeof rawUsage.input_tokens === "number" && Number.isFinite(rawUsage.input_tokens) && rawUsage.input_tokens >= 0) {
            tokens[agentKey].input_tokens += rawUsage.input_tokens
          }
          if (typeof rawUsage.output_tokens === "number" && Number.isFinite(rawUsage.output_tokens) && rawUsage.output_tokens >= 0) {
            tokens[agentKey].output_tokens += rawUsage.output_tokens
          }
          if (typeof rawUsage.cache_read_tokens === "number" && Number.isFinite(rawUsage.cache_read_tokens) && rawUsage.cache_read_tokens >= 0) {
            tokens[agentKey].cache_read_tokens += rawUsage.cache_read_tokens
          }
        }
      }
    }
  }

  let totalReportedTokens: number | null = null
  for (const u of Object.values(tokens)) {
    if (u.hasUsage) {
      totalReportedTokens = (totalReportedTokens ?? 0) + u.total_tokens
    }
  }

  const unreportedAgents = Object.entries(invocations)
    .filter(([key, count]) => count > 0 && !tokens[key]?.hasUsage)
    .map(([key]) => key.charAt(0).toUpperCase() + key.slice(1))

  return { config, tokens, invocations, totalReportedTokens, unreportedAgents }
}

export default function ChatWorkspacePage() {
  const { sessionId = "" } = useParams()
  const [state, setState] = useState<LoadState>({ status: "loading" })
  const [provider, setProviderState] = useState<ProviderName>(() => {
    if (typeof window === "undefined") return "codex"
    const saved = sessionStorage.getItem(`orchestor_provider_${sessionId}`)
    return saved === "claude" || saved === "codex" ? saved : "codex"
  })
  const [projects, setProjects] = useState<LiveProject[]>([])
  const [projectId, setProjectId] = useState("")
  const [projectName, setProjectName] = useState("My task project")
  const [events, setEvents] = useState<RunEvent[]>([])
  const [error, setError] = useState<ApiFailure | null>(null)
  const [busy, setBusy] = useState(false)
  const [activeRun, setActiveRun] = useState<string | null>(null)
  const [runId, setRunId] = useState<string | null>(null)
  const [mode, setModeState] = useState<RunMode | null>(() => {
    if (typeof window === "undefined") return "single"
    try { const saved = sessionStorage.getItem(`orchestor_mode_${sessionId}`); return saved === "mission" || saved === "gravity-codex" || saved === "phased" ? saved : "single" } catch { return "single" }
  })
  const [readiness, setReadiness] = useState<MissionReadiness | null>(null)
  const [readinessFailed, setReadinessFailed] = useState(false)
  const [runStartedCount, setRunStartedCount] = useState(0)
  const availableModes: RunMode[] = readiness ? [
    ...(readiness.single_enabled === true ? ["single" as const] : []),
    ...(readiness.enabled === true ? ["mission" as const] : []),
    ...(readiness.gravity_codex_preflight === "READY" ? ["gravity-codex" as const] : []),
    ...(readiness.phased_enabled === true || readiness.phased_planner_enabled === true ? ["phased" as const] : []),
  ] : []
  const streamingRef = useRef(false)

  const setMode = (value: RunMode) => {
    setModeState(value)
    try { sessionStorage.setItem(`orchestor_mode_${sessionId}`, value) } catch {}
  }

  const setProvider = (p: ProviderName) => {
    setProviderState(p)
    try { sessionStorage.setItem(`orchestor_provider_${sessionId}`, p) } catch {}
  }

  const handleSelectProject = (id: string) => {
    setProjectId(id)
    try { sessionStorage.setItem(`orchestor_project_${sessionId}`, id) } catch {}
  }

  const attachRunStream = useCallback(async (runId: string) => {
    if (streamingRef.current) return
    streamingRef.current = true
    setActiveRun(runId)
    setRunId(runId)
    setBusy(true)
    setError(null)
    try {
      await api.streamRun(runId, event => {
        setEvents(current => {
          if (event.id && current.some(e => e.id === event.id)) return current
          return [...current, event]
        })
      })
      try { sessionStorage.removeItem(`orchestor_active_run_${sessionId}`) } catch {}
      // Reload session details after run completes
      const [detail, result] = await Promise.all([api.session(sessionId), api.liveProjects()])
      setState({ status: "ready", detail })
      setProjects(result.projects)
    } catch (value) {
      setError(asFailure(value))
      try {
        const [detail, result] = await Promise.all([api.session(sessionId), api.liveProjects()])
        setState({ status: "ready", detail })
        setProjects(result.projects)
      } catch {}
    } finally {
      streamingRef.current = false
      setActiveRun(null)
      setBusy(false)
    }
  }, [sessionId])

  const load = useCallback(async () => {
    try {
      const [detail, result] = await Promise.all([api.session(sessionId), api.liveProjects()])
      setState({ status: "ready", detail })
      setProjects(result.projects)

      const savedProjectId = typeof window !== "undefined" ? sessionStorage.getItem(`orchestor_project_${sessionId}`) : null
      setProjectId(current => {
        if (savedProjectId && result.projects.some(p => p.id === savedProjectId && p.status === "AVAILABLE")) {
          return savedProjectId
        }
        if (current && result.projects.some(p => p.id === current && p.status === "AVAILABLE")) {
          return current
        }
        return result.projects.find(p => p.status === "AVAILABLE")?.id ?? ""
      })

      // Check if there was an active run before reload
      const savedRunId = typeof window !== "undefined" ? sessionStorage.getItem(`orchestor_active_run_${sessionId}`) : null
      if (savedRunId && !streamingRef.current) {
        void attachRunStream(savedRunId)
      }
    } catch (value) {
      setState({ status: "error", error: asFailure(value) })
    }
  }, [sessionId, attachRunStream])

  useEffect(() => {
    setState({ status: "loading" })
    void load()
  }, [load])

  useEffect(() => {
    api.missionReadiness().then(setReadiness, () => setReadinessFailed(true))
  }, [])

  useEffect(() => {
    if (!readiness || (mode && availableModes.includes(mode))) return
    const next = availableModes[0] ?? null
    setModeState(next)
    try { if (next) sessionStorage.setItem(`orchestor_mode_${sessionId}`, next); else sessionStorage.removeItem(`orchestor_mode_${sessionId}`) } catch {}
  }, [readiness, mode, sessionId])

  const send = (text: string) => launch(text, projectId, mode)

  /** Starts the S0 mission exactly as fixed by the server manifest: its objective on its project. */
  const startMission = async () => {
    const s0 = readiness?.s0
    if (!s0?.objective || !s0.project_id) return false
    handleSelectProject(s0.project_id)
    return launch(s0.objective, s0.project_id, "mission")
  }

  const launch = async (text: string, targetProject: string, runMode: RunMode | null = mode) => {
    if (!runMode || !availableModes.includes(runMode)) {
      setError(new ApiFailure("http", "RUN_MODE_UNAVAILABLE", "No hay un modo de ejecución disponible para esta orden."))
      return false
    }
    if (/^(ayuda|help|\?|estado|status|plan|tareas|tasks|proveedores|providers|agentes|aislamiento|isolation|siguiente|next)$/i.test(text.trim())) {
      try {
        const result = await api.send(sessionId, text)
        setState(current => current.status === "ready" ? { status: "ready", detail: { ...current.detail, messages: [...current.detail.messages, ...result.messages], objectives: result.objective ? [...current.detail.objectives, result.objective] : current.detail.objectives } } : current)
        return true
      } catch (value) {
        setError(asFailure(value))
        return false
      }
    }
    if (!targetProject) {
      setError(new ApiFailure("http", "PROJECT_REQUIRED", "Selecciona o crea un proyecto desechable antes de ejecutar."))
      return false
    }

    setBusy(true)
    setEvents([])
    setError(null)

    try {
      const { run_id } = await api.startRun(sessionId, text, provider, targetProject, runMode)
      setPendingRun(null)
      setRunStartedCount(count => count + 1)
      try { sessionStorage.setItem(`orchestor_active_run_${sessionId}`, run_id) } catch {}

      // Optimistically add user message immediately to chat history
      setState(current => current.status === "ready" ? {
        ...current,
        detail: {
          ...current.detail,
          messages: [
            ...current.detail.messages,
            { seq: current.detail.messages.length + 1, role: "user", text, created_at: new Date().toISOString() }
          ]
        }
      } : current)

      await attachRunStream(run_id)
      return true
    } catch (value) {
      const fail = asFailure(value)
      // A mission starts real providers: the server requires the operator code first.
      if (fail.code === "PAIRING_REQUIRED") {
        setPairingNeeded(true)
        setPendingRun({ text, targetProject, mode: runMode })
        setError(new ApiFailure("http", "PAIRING_REQUIRED", "Este modo invoca proveedores reales: introduce el código de operador para iniciar."))
      } else setError(fail)
      await load()
      return false
    } finally {
      setBusy(false)
    }
  }

  const [pairingCode, setPairingCode] = useState("")
  const [pairingNeeded, setPairingNeeded] = useState(false)
  const [pendingRun, setPendingRun] = useState<{ text: string; targetProject: string; mode: RunMode } | null>(null)
  const cancelPairing = () => { setPairingNeeded(false); setPendingRun(null); setPairingCode(""); setError(null) }

  const cancel = async () => {
    if (!activeRun) return
    try {
      await api.cancelRun(activeRun)
      setPairingNeeded(false)
    } catch (value) {
      const fail = asFailure(value)
      if (fail.code === "PAIRING_REQUIRED" || fail.code === "OPERATOR_REQUIRED") {
        setPairingNeeded(true)
        setError(new ApiFailure("http", "PAIRING_REQUIRED", "Para cancelar la ejecución se requiere el código de operador."))
      } else {
        setError(fail)
      }
    }
  }

  const handlePairAndCancel = async (e: FormEvent) => {
    e.preventDefault()
    if (!pairingCode.trim()) return
    try {
      await api.pair(pairingCode.trim().toUpperCase())
      setPairingNeeded(false)
      setPairingCode("")
      setError(null)
      if (activeRun) await api.cancelRun(activeRun)
      // The mission that asked for the code starts once, now that this browser is paired.
      else if (pendingRun) await launch(pendingRun.text, pendingRun.targetProject, pendingRun.mode)
    } catch (value) {
      setError(asFailure(value))
    }
  }

  const projectLabel = projects.find(project => project.id === projectId)?.label ?? "NOT_AVAILABLE"
  const live: LiveRunView | null = useMemo(() => runId && isMissionRun(events) ? adaptLiveRun(events, { runId, sessionId, projectLabel, operatorCodeRequired: readiness?.operator_auth !== "DISABLED_LOCAL" }) : null, [events, runId, sessionId, projectLabel, readiness?.operator_auth])

  const createProject = async (event: FormEvent) => {
    event.preventDefault()
    try {
      const { project } = await api.createLiveProject(projectName)
      setProjects(current => [...current, project])
      handleSelectProject(project.id)
      setError(null)
    } catch (value) {
      setError(asFailure(value))
    }
  }

  // ── Layout state (presentation only) ──────────────────────────────────
  const [collapsed, setCollapsedState] = useState(() => readPref("castor_sidebar_collapsed", false))
  const [navOpen, setNavOpen] = useState(false)
  const [railOpen, setRailOpenState] = useState(() => wide("(min-width: 1280px)") && readPref("castor_rail_open", true))
  const [dockOpen, setDockOpenState] = useState<boolean>(() => {
    if (typeof window === "undefined") return true
    try {
      const saved = sessionStorage.getItem(`orchestor_dock_${sessionId}`)
      if (saved !== null) return saved === "true"
    } catch {}
    return true
  })
  const setDockOpen = useCallback((value: boolean | ((prev: boolean) => boolean)) => {
    setDockOpenState(prev => {
      const next = typeof value === "function" ? value(prev) : value
      try { sessionStorage.setItem(`orchestor_dock_${sessionId}`, String(next)) } catch {}
      return next
    })
  }, [sessionId])
  const [detailOpen, setDetailOpen] = useState(false)
  const setCollapsed = (value: boolean) => { setCollapsedState(value); writePref("castor_sidebar_collapsed", value) }
  const setRailOpen = (value: boolean) => { setRailOpenState(value); if (wide("(min-width: 1280px)")) writePref("castor_rail_open", value) }
  const now = useNow(Boolean(activeRun))
  const trace = useMemo(() => events.length ? buildMissionTrace(events, now) : null, [events, now])
  const finalStatus = live?.finalStatus ?? (typeof events.findLast(e => e.type === "run_finished")?.status === "string" ? String(events.findLast(e => e.type === "run_finished")!.status) : null)
  const planRejection = mode === "phased" || events.some(e => e.type === "phased_plan_rejected") ? phasedPlanRejection(events) : null
  const failedResult = finalStatus === "FAILED" ? events.findLast(e => e.type === "run_finished")?.result as { mission_reason?: string; error?: string } | undefined : undefined
  const failureReason = planRejection ?? failedResult?.mission_reason ?? failedResult?.error
  const run = runTone(Boolean(activeRun) && !planRejection, planRejection ? "FAILED" : finalStatus)

  // Phased execution logic & state (hooks must remain before conditional returns)
  const agentMetrics = useMemo(() => parseAgentMetrics(events), [events])
  const hasModelEffortConfig = Boolean(
    readiness?.claude_model ||
    readiness?.claude_effort ||
    readiness?.codex_model ||
    readiness?.codex_effort
  )
  const isPhased = mode === "phased" || events.some(e => (e.type === "run_started" && e.mode === "phased") || e.type.startsWith("phase_"))
  const phasedTimeline = useMemo(() => isPhased ? phaseTimeline(events) : null, [isPhased, events])
  const [selectedPhaseId, setSelectedPhaseId] = useState<string | null>(null)

  // When an active run starts, clear manual selection so it tracks the running phase
  useEffect(() => {
    if (activeRun) {
      setSelectedPhaseId(null)
    }
  }, [activeRun])

  const defaultPhaseId = useMemo(() => deriveDefaultPhaseId(phasedTimeline, Boolean(activeRun)), [phasedTimeline, activeRun])

  const activePhaseId = selectedPhaseId && phasedTimeline?.phases.some(p => p.id === selectedPhaseId)
    ? selectedPhaseId
    : defaultPhaseId

  const selectedPhase = phasedTimeline?.phases.find(p => p.id === activePhaseId) ?? phasedTimeline?.phases[0] ?? null

  // Auto-open on transition to FAILED or BLOCKED (once per transition) and select the failed phase
  const openedTransitionsRef = useRef<Set<string>>(new Set())
  useEffect(() => {
    if (!isPhased || !phasedTimeline) return
    for (const phase of phasedTimeline.phases) {
      if (phase.status === "failed" || phase.status === "blocked") {
        const key = `${phase.id}:${phase.status}`
        if (!openedTransitionsRef.current.has(key)) {
          openedTransitionsRef.current.add(key)
          setSelectedPhaseId(phase.id)
          setDockOpen(true)
        }
      }
    }
  }, [isPhased, phasedTimeline, setDockOpen])

  // Spans for selected phase: only spans between phase_started and phase_completed
  const selectedPhaseTrace = useMemo(() => {
    if (!selectedPhase || !events.length) return null
    const startedEv = events.find(e => e.type === "phase_started" && e.phase_id === selectedPhase.id)
    if (!startedEv) return null
    const completedEv = events.find(e => e.type === "phase_completed" && e.phase_id === selectedPhase.id)
    const phaseEvents: RunEvent[] = events.filter(e => e.id >= startedEv.id && (completedEv ? e.id <= completedEv.id : true))
    if (completedEv) {
      phaseEvents.push({ id: Number.MAX_SAFE_INTEGER, type: "run_finished", at: completedEv.at })
    }
    return buildMissionTrace(phaseEvents, now)
  }, [selectedPhase, events, now])

  const selectedPhaseSpans = useMemo(() => {
    return selectedPhaseTrace?.spans.map(span => ({
      ...span,
      icon: span.agent ? <AgentMark agent={span.agent} className="size-3.5" /> : <TestTubeIcon size={14} />,
    })) ?? []
  }, [selectedPhaseTrace])

  // Overlays (sidebar drawer on phones, rail on narrow screens) close with Escape.
  useEffect(() => {
    if (!navOpen && !(railOpen && !wide("(min-width: 1280px)"))) return
    const onKey = (event: KeyboardEvent) => { if (event.key === "Escape") { setNavOpen(false); if (!wide("(min-width: 1280px)")) setRailOpenState(false) } }
    window.addEventListener("keydown", onKey)
    return () => window.removeEventListener("keydown", onKey)
  }, [navOpen, railOpen])

  const focusComposer = () => {
    setNavOpen(false)
    document.querySelector<HTMLTextAreaElement>('textarea[name="message"]')?.focus()
  }

  if (state.status === "loading") {
    return (
      <div className="castor-dark flex min-h-dvh items-center justify-center px-4">
        <p role="status" className="m-0 flex items-center gap-2.5 font-mono text-sm text-ink-soft">
          <LoaderCircle className="size-4 animate-spin" aria-hidden="true" />
          Cargando el chat…
        </p>
      </div>
    )
  }
  if (state.status === "error") {
    return (
      <main className="castor-dark flex min-h-dvh items-center justify-center px-4">
        <div className="w-full max-w-xl rounded-2xl border border-white/[.08] bg-sheet p-6 sm:p-8">
          <Link to="/" className="inline-flex rounded-md" aria-label="Castor (nombre provisional de ORCHESTOR), volver a la portada"><BrandLockup tone="dark" /></Link>
          <h1 className="mt-7 mb-0 text-3xl font-semibold tracking-[-0.03em] text-ink">Chat no disponible</h1>
          <p role="alert" className="mt-3 flex gap-2 text-ink-soft">
            <TriangleAlert className="mt-1 size-4 shrink-0 text-alert" aria-hidden="true" />
            <span>{state.error.message} (<span className="font-mono text-ink">{state.error.code}</span>)</span>
          </p>
          <div className="mt-6 flex flex-wrap gap-2">
            <Button className="cs-primary" onClick={() => void load()}>Reintentar</Button>
            <Link to="/workspace" className={cn(buttonVariants({ variant: "outline" }), "cs-beam")}>Nueva sesión</Link>
          </div>
        </div>
      </main>
    )
  }

  const selectedProject = projects.find(project => project.id === projectId)
  const modes: { value: RunMode; label: string; hint: string; disabled: boolean }[] = [
    { value: "single", label: "Un proveedor", hint: "Implementa uno y audita el otro", disabled: !availableModes.includes("single") },
    { value: "mission", label: "Misión", hint: "Claude supervisa · Codex y Antigravity implementan · Claude audita", disabled: !availableModes.includes("mission") },
    { value: "gravity-codex", label: "Gravity → Codex", hint: "Gravity orquesta y audita · Codex implementa", disabled: !availableModes.includes("gravity-codex") },
    { value: "phased", label: "Por fases", hint: "Ejecución por fases con verificación y contexto", disabled: !availableModes.includes("phased") },
  ]


  // Who takes part: the live run's real rows, phased runtime derivation, otherwise the configuration the chosen mode would use.
  const planned: { key: string; agent: string; role: string; detail: string; tone: BadgeTone; label: string }[] = live
    ? live.agents.map(a => ({ key: `${a.agent}/${a.role}`, agent: a.agent, role: a.role, detail: a.write_scope.join(", ") || a.phase || "—", ...agentTone(a.state) }))
    : (isPhased && events.some(e => e.type === "run_started"))
      ? derivePhasedPlannedAgents(events)
      : (mode === null ? [] : mode === "single"
        ? [{ agent: provider, role: "implementa", detail: provider === "claude" ? "Claude Code" : "Codex CLI" }, { agent: provider === "claude" ? "codex" : "claude", role: "audita", detail: provider === "claude" ? "Codex CLI" : "Claude Code" }]
        : mode === "gravity-codex"
          ? [{ agent: "antigravity", role: "orquesta y audita", detail: "Antigravity" }, { agent: "codex", role: "implementa", detail: "Codex CLI" }]
          : mode === "phased"
            ? [{ agent: "claude", role: "supervisa", detail: "Claude Code" }, { agent: "por planificar", role: "implementa", detail: "pendiente de propuesta" }, { agent: "claude", role: "audita", detail: "Claude Code" }]
            : [{ agent: "claude", role: "supervisa", detail: "Claude Code" }, ...(readiness?.s0?.assignments ?? readiness?.implementers.map(agent => ({ id: agent, agent, write_scope: [] as string[] })) ?? []).map(a => ({ agent: a.agent, role: "implementa", detail: a.write_scope.join(", ") || a.agent })), { agent: "claude", role: "audita", detail: "Claude Code" }]
      ).map((a, i) => ({ ...a, key: `${a.agent}-${i}`, tone: "idle" as BadgeTone, label: "en espera" }))

  const containmentBadge = (agent: "codex" | "claude") => {
    const status = readiness?.implementer_containment[agent]
    return status === "PROFILE_CANARY" ? { tone: "ok" as const, label: "perfil del SO · canario en cada ejecución" }
      : status === "UNAVAILABLE" ? { tone: "alert" as const, label: "no disponible" }
        : { tone: "idle" as const, label: readinessFailed ? "sin respuesta" : "comprobando…" }
  }

  const navItem = "flex h-9 items-center gap-2.5 rounded-lg px-2.5 text-sm text-ink-soft transition-colors hover:bg-white/[.05] hover:text-ink focus-visible:outline-2 focus-visible:outline-river"
  const hideWhenCollapsed = collapsed ? "md:hidden" : ""
  const labelWhenCollapsed = collapsed ? "md:sr-only" : ""

  const traceAgents = trace ? [...new Set(trace.spans.map(span => span.agent).filter((agent): agent is string => Boolean(agent)))] : []
  const traceSpans = trace?.spans.map(span => ({ ...span, icon: span.agent ? <AgentMark agent={span.agent} className="size-3.5" /> : <TestTubeIcon size={14} /> })) ?? []
  const failedSteps = trace?.spans.filter(span => span.status === "error").length ?? 0
  const traceDock = trace ? (
    <section aria-label="Traza de la misión" className="overflow-hidden rounded-2xl border border-white/[.08] bg-sheet shadow-[0_24px_60px_-36px_rgba(0,0,0,.9)]">
      <button type="button" aria-expanded={dockOpen} aria-controls="castor-trace" onClick={() => setDockOpen(!dockOpen)} className="flex w-full flex-col gap-2.5 px-4 py-3 text-left transition-colors hover:bg-white/[.02] focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-river">
        <span className="flex w-full items-center gap-3">
          <StatusBadge tone={run.tone} className="shrink-0">{run.label}</StatusBadge>
          <span className="min-w-0 flex-1 truncate text-sm font-medium text-ink">Traza de la misión</span>
          {traceAgents.length ? (
            <span aria-label={`Agentes: ${traceAgents.join(", ")}`} className="hidden shrink-0 -space-x-1.5 sm:flex">
              {traceAgents.map(agent => <span key={agent} className="grid size-6 place-items-center rounded-full border-2 border-sheet bg-paper-deep text-ink"><AgentMark agent={agent} className="size-3" /></span>)}
            </span>
          ) : null}
          <span className="inline-flex shrink-0 items-center gap-1 font-mono text-[11px] text-ink-soft tabular-nums"><ClockIcon size={12} aria-hidden="true" /><span className="sr-only">Duración </span>{formatElapsed(trace.duration)}</span>
          <span className="hidden shrink-0 rounded-full bg-white/[.06] px-2 py-0.5 font-mono text-[11px] text-ink tabular-nums sm:inline">{trace.totalTokens != null ? `${trace.totalTokens.toLocaleString("es")} tk` : "— tk"}</span>
          <ChevronDown aria-hidden="true" className={cn("size-4 shrink-0 text-ink-soft transition-transform duration-200", dockOpen && "rotate-180")} />
        </span>
        {!dockOpen && trace.spans.length ? (
          // Folded, the whole run still reads at a glance: one strip, each step at its real place in time.
          <span aria-hidden="true" className="flex w-full flex-col gap-[3px]">
            {[...traceAgents, null].filter(lane => lane !== null || trace.spans.some(span => !span.agent)).map(lane => (
              <span key={lane ?? "engine"} className="relative block h-[3px] w-full rounded-full bg-white/[.05]">
                {trace.spans.filter(span => span.agent === lane).map(span => (
                  <span key={span.id} className={cn("absolute inset-y-0 min-w-[3px] rounded-full", span.active ? "cs-trace-active" : span.status === "error" ? "bg-alert" : lane ? "bg-ink/70" : "bg-ink/35")} style={{ left: `${(span.start / trace.duration) * 100}%`, width: `${((span.end - span.start) / trace.duration) * 100}%` }} />
                ))}
              </span>
            ))}
          </span>
        ) : null}
      </button>
      {dockOpen ? (
        <div id="castor-trace" className="border-t border-white/[.06]">
          {traceSpans.length ? (
            <AgentTrace spans={traceSpans} duration={trace.duration} live={trace.live} runId={runId ? runId.slice(0, 8) : "run"} defaultTime={trace.live ? trace.duration : 0} autoPlay={!trace.live} showHeader={false} showTransport={!trace.live} labelWidth={196} rowHeight={40} className="rounded-none border-0 bg-transparent shadow-none" />
          ) : (
            <p className="m-0 px-4 py-3 text-sm text-ink-soft">Aún no hay pasos con tiempo registrado.</p>
          )}
          <div className="flex flex-wrap items-center gap-x-4 gap-y-1 border-t border-white/[.06] px-4 py-2 text-[11px] text-ink-soft">
            <span className="inline-flex items-center gap-1.5"><span aria-hidden="true" className="cs-trace-active h-1.5 w-4 rounded-full" />en curso</span>
            <span className="inline-flex items-center gap-1.5"><span aria-hidden="true" className="h-1.5 w-4 rounded-full bg-[linear-gradient(90deg,var(--color-primary),var(--castor-violet))]" />hecho</span>
            {failedSteps ? <span className="inline-flex items-center gap-1.5 text-alert"><span aria-hidden="true" className="h-1.5 w-4 rounded-full bg-alert" />{failedSteps} con fallo</span> : null}
            <span className="ml-auto">Tiempos del runtime · tokens solo si el proveedor los informa</span>
          </div>
        </div>
      ) : null}
    </section>
  ) : null

  const selectedPhaseFailedSteps = selectedPhaseTrace?.spans.filter(span => span.status === "error").length ?? 0

  const formatShortHash = (sha?: string | null) => {
    if (!sha) return "—"
    if (sha.length >= 14) return `${sha.slice(0, 8)}…${sha.slice(-6)}`
    return sha
  }

  const PHASE_STATUS_CONFIG: Record<PhaseStatus, { tone: BadgeTone; label: string }> = {
    verified: { tone: "ok", label: "verificada" },
    running: { tone: "run", label: "en curso" },
    waiting: { tone: "idle", label: "en espera" },
    failed: { tone: "alert", label: "fallida" },
    blocked: { tone: "alert", label: "bloqueada" },
    not_started: { tone: "idle", label: "no iniciada" },
  }

  const phasedDock = phasedTimeline && phasedTimeline.phases.length > 0 ? (
    <section aria-label="Tira de fases" className="overflow-hidden rounded-2xl border border-white/[.08] bg-sheet shadow-[0_24px_60px_-36px_rgba(0,0,0,.9)]">
      {/* Dock Bar / Segments Strip */}
      <div className="flex w-full items-center justify-between gap-2 px-3 py-2 bg-paper/40">
        <div aria-label="Fases del plan" className="flex min-w-0 flex-1 items-center gap-1.5 overflow-x-auto py-1">
          {phasedTimeline.phases.map((phase, index) => {
            const isSelected = phase.id === activePhaseId
            const statusInfo = PHASE_STATUS_CONFIG[phase.status] ?? { tone: "idle" as BadgeTone, label: phase.status }
            const displayTitle = phase.title || phase.id
            const ariaLabel = `Fase ${index + 1}, ${displayTitle}: ${statusInfo.label}`

            return (
              <button
                key={phase.id}
                type="button"
                aria-pressed={isSelected}
                aria-label={ariaLabel}
                title={displayTitle}
                onClick={() => setSelectedPhaseId(phase.id)}
                className={cn(
                  "flex min-w-36 shrink-0 items-center justify-between sm:justify-start gap-1.5 rounded-lg px-2 sm:px-2.5 py-1.5 text-xs font-medium transition-colors focus-visible:outline-2 focus-visible:outline-river",
                  isSelected
                    ? "bg-white/[.10] text-ink shadow-sm"
                    : "text-ink-soft hover:bg-white/[.04] hover:text-ink"
                )}
              >
                <span className="shrink-0 font-mono text-[11px] text-ink-soft">{index + 1}</span>
                <span className="truncate min-w-0 flex-1 text-ink font-medium">
                  {displayTitle}
                </span>
                <StatusBadge tone={statusInfo.tone} className="shrink-0 text-[10px] sm:text-[11px] px-1.5 py-0">
                  {statusInfo.label}
                </StatusBadge>
              </button>
            )
          })}
        </div>

        <div className="ml-auto flex items-center gap-3 shrink-0">
          <span className="font-mono text-xs text-ink-soft tabular-nums">
            {phasedTimeline.used}/{phasedTimeline.budget} inv.
          </span>
          <button
            type="button"
            aria-expanded={dockOpen}
            aria-controls="castor-trace"
            aria-label={dockOpen ? "Plegar detalle de fases" : "Desplegar detalle de fases"}
            onClick={() => setDockOpen(!dockOpen)}
            className="grid size-8 place-items-center rounded-lg text-ink-soft transition-colors hover:bg-white/[.06] hover:text-ink focus-visible:outline-2 focus-visible:outline-river"
          >
            <ChevronDown aria-hidden="true" className={cn("size-4 shrink-0 transition-transform duration-200", dockOpen && "rotate-180")} />
          </button>
        </div>
      </div>

      {/* Dock Content when open */}
      {dockOpen ? (
        <div id="castor-trace" className="border-t border-white/[.06]">
          {selectedPhase ? (
            <div className="grid grid-cols-1 divide-y divide-white/[.06] lg:grid-cols-[1fr_340px] lg:divide-y-0 lg:divide-x">
              {/* Left Column: AgentTrace */}
              <div className="min-w-0 flex flex-col justify-between">
                <div>
                  {selectedPhaseSpans.length ? (
                    <AgentTrace
                      spans={selectedPhaseSpans}
                      duration={selectedPhaseTrace?.duration}
                      live={selectedPhaseTrace?.live}
                      runId={runId ? runId.slice(0, 8) : "run"}
                      defaultTime={selectedPhaseTrace?.live ? selectedPhaseTrace.duration : 0}
                      autoPlay={!selectedPhaseTrace?.live}
                      showHeader={false}
                      showTransport={!selectedPhaseTrace?.live}
                      labelWidth={196}
                      rowHeight={40}
                      className="rounded-none border-0 bg-transparent shadow-none"
                    />
                  ) : (
                    <p className="m-0 px-4 py-6 text-sm text-ink-soft">Esta fase aún no ha registrado pasos.</p>
                  )}
                </div>
                <div className="flex flex-wrap items-center gap-x-4 gap-y-1 border-t border-white/[.06] px-4 py-2 text-[11px] text-ink-soft">
                  <span className="inline-flex items-center gap-1.5"><span aria-hidden="true" className="cs-trace-active h-1.5 w-4 rounded-full" />en curso</span>
                  <span className="inline-flex items-center gap-1.5"><span aria-hidden="true" className="h-1.5 w-4 rounded-full bg-[linear-gradient(90deg,var(--color-primary),var(--castor-violet))]" />hecho</span>
                  {selectedPhaseFailedSteps ? (
                    <span className="inline-flex items-center gap-1.5 text-alert">
                      <span aria-hidden="true" className="h-1.5 w-4 rounded-full bg-alert" />
                      {selectedPhaseFailedSteps} con fallo
                    </span>
                  ) : null}
                  <span className="ml-auto">Tiempos del runtime · tokens solo si el proveedor los informa</span>
                </div>
              </div>

              {/* Right Column: Phase Detail */}
              <div className="flex flex-col gap-4 p-4 text-xs bg-paper/20">
                {/* Objectives */}
                <div>
                  <h4 className="m-0 mb-2 font-mono text-[11px] uppercase tracking-wider text-ink-soft">
                    Objetivos
                  </h4>
                  {selectedPhase.objectives && selectedPhase.objectives.length > 0 ? (
                    <ul className="m-0 flex list-none flex-col gap-2 p-0">
                      {selectedPhase.objectives.map((obj, i) => {
                        const dotColor = obj.verified === true
                          ? "bg-ok"
                          : obj.verified === false
                            ? "bg-alert"
                            : "bg-white/30"
                        const dotTitle = obj.verified === true
                          ? "Verificado"
                          : obj.verified === false
                            ? "No verificado"
                            : "Pendiente"
                        return (
                          <li key={obj.id ?? i} className="flex items-start gap-2">
                            <span
                              className={cn("mt-1.5 size-2 shrink-0 rounded-full", dotColor)}
                              title={dotTitle}
                              aria-label={dotTitle}
                            />
                            <div className="min-w-0 flex-1">
                              <span className="block text-ink font-medium leading-snug">
                                {obj.statement || obj.id}
                              </span>
                              {obj.detail ? (
                                <span className="block mt-0.5 font-mono text-[11px] text-ink-soft break-words">
                                  {obj.detail}
                                </span>
                              ) : null}
                            </div>
                          </li>
                        )
                      })}
                    </ul>
                  ) : (
                    <p className="m-0 text-ink-soft">Sin objetivos definidos.</p>
                  )}
                </div>

                {/* Base -> Candidate */}
                {selectedPhase.dependencyInstallations?.map((item, index) => (
                  <p key={`${item.package_root}-${index}`} className="m-0 border-t border-white/[.06] pt-3 text-ink-soft">
                    dependencias instaladas ({item.package_count} paquetes, lockfile {formatShortHash(item.lockfile_sha256)})
                  </p>
                ))}
                {selectedPhase.dependencyRequests?.length ? (
                  <div className="border-t border-white/[.06] pt-3">
                    <span className="block font-mono text-[11px] uppercase tracking-wider text-ink-soft mb-1">Pendientes de aprobación del operador</span>
                    {selectedPhase.dependencyRequests.map((item, index) => (
                      <p key={`${item.name}-${index}`} className="m-0 text-ink-soft break-words">{item.name}@{item.version} · {item.package_root || "raíz"} · {item.reason}</p>
                    ))}
                  </div>
                ) : null}
                <div className="border-t border-white/[.06] pt-3">
                  <span className="block font-mono text-[11px] uppercase tracking-wider text-ink-soft mb-1">
                    Base → Candidato
                  </span>
                  <p className="m-0 font-mono text-ink text-[11px] truncate">
                    {formatShortHash(selectedPhase.baseSha)} → {formatShortHash(selectedPhase.candidateSha)}
                  </p>
                </div>

                {/* Context Received */}
                <div className="border-t border-white/[.06] pt-3">
                  <span className="block font-mono text-[11px] uppercase tracking-wider text-ink-soft mb-1">
                    Contexto recibido
                  </span>
                  <p className="m-0 font-mono text-ink text-[11px]">
                    {selectedPhase.contextBytes != null ? `${selectedPhase.contextBytes.toLocaleString("es")} B` : "—"}
                    {selectedPhase.contextSha ? ` · ${formatShortHash(selectedPhase.contextSha)}` : ""}
                  </p>
                </div>

                {/* Invocations */}
                <div className="border-t border-white/[.06] pt-3">
                  <span className="block font-mono text-[11px] uppercase tracking-wider text-ink-soft mb-1">
                    Invocaciones
                  </span>
                  <p className="m-0 font-mono text-ink text-[11px]">
                    {selectedPhase.invocations.used} / {selectedPhase.invocations.max || "—"} usadas
                  </p>
                </div>

                {/* Reason (if failure/blocked) */}
                {selectedPhase.reason ? (
                  <div className="border-t border-white/[.06] pt-3">
                    <span className="block font-mono text-[11px] uppercase tracking-wider text-ink-soft mb-1">
                      Motivo
                    </span>
                    <p className="m-0 font-mono text-[11px] text-alert break-words">
                      {dependencyErrorText(selectedPhase.reason)}
                    </p>
                  </div>
                ) : null}
              </div>
            </div>
          ) : null}
        </div>
      ) : null}
    </section>
  ) : null

  const activeDock = isPhased ? phasedDock : traceDock

  return (
    <div className="castor-dark flex min-h-dvh">
      {navOpen ? <button type="button" aria-label="Cerrar menú" className="fixed inset-0 z-40 bg-black/60 md:hidden" onClick={() => setNavOpen(false)} /> : null}
      <aside id="castor-sidebar" aria-label="Barra lateral" className={cn("fixed inset-y-0 left-0 z-50 flex w-[272px] flex-col gap-5 overflow-y-auto border-r border-white/[.07] bg-sheet p-3 transition-[transform,width] duration-200 md:sticky md:top-0 md:z-auto md:h-dvh md:translate-x-0", navOpen ? "translate-x-0" : "-translate-x-full", collapsed ? "md:w-[64px] md:items-center" : "md:w-[272px]")}>
        <div className={cn("flex items-center justify-between gap-2", collapsed && "md:flex-col")}>
          <Link to="/" className="rounded-md focus-visible:outline-2 focus-visible:outline-river" aria-label="Castor (nombre provisional de ORCHESTOR), volver a la portada">
            {collapsed ? <><span className="md:hidden"><BrandLockup tone="dark" /></span><CastorTile className="hidden size-9 md:inline-grid" /></> : <BrandLockup tone="dark" />}
          </Link>
          <button type="button" className={cn(ICON_BTN, "hidden md:grid")} aria-label={collapsed ? "Expandir barra lateral" : "Contraer barra lateral"} aria-expanded={!collapsed} aria-controls="castor-sidebar" onClick={() => setCollapsed(!collapsed)}>
            <PanelLeftCloseIcon className={cn("transition-transform", !collapsed && "rotate-180")} />
          </button>
          <button type="button" className={cn(ICON_BTN, "md:hidden")} aria-label="Cerrar menú" onClick={() => setNavOpen(false)}><X className="size-4" aria-hidden="true" /></button>
        </div>

        <Button size="sm" className={cn("cs-primary h-9 rounded-[10px]", collapsed ? "md:size-9 md:p-0" : "w-full")} onClick={focusComposer} disabled={busy}>
          <AddIcon aria-hidden="true" />
          <span className={labelWhenCollapsed}>Nueva orden</span>
        </Button>

        <nav aria-label="Espacio de trabajo" className="flex flex-col gap-0.5 self-stretch">
          <Link to={`/workspace/chat/${sessionId}`} aria-current="page" className={cn(navItem, "bg-white/[.07] text-ink", collapsed && "md:justify-center md:px-0")}><MessageIcon /><span className={labelWhenCollapsed}>Órdenes</span></Link>
          <Link to={`/sessions/${sessionId}`} className={cn(navItem, collapsed && "md:justify-center md:px-0")}><DashboardIcon /><span className={labelWhenCollapsed}>Mission Control</span></Link>
          <Link to="/" className={cn(navItem, collapsed && "md:justify-center md:px-0")}><ArrowLeftIcon /><span className={labelWhenCollapsed}>Portada</span></Link>
        </nav>

        {collapsed ? (
          <div className="hidden flex-col gap-1 md:flex">
            <button type="button" className={ICON_BTN} aria-label="Proyecto: expandir barra lateral" onClick={() => setCollapsed(false)}><FolderIcon /></button>
            <button type="button" className={ICON_BTN} aria-label="Modo de ejecución: expandir barra lateral" onClick={() => setCollapsed(false)}><LayersIcon /></button>
          </div>
        ) : null}

        <section aria-label="Proyecto desechable" className={cn("flex flex-col gap-2 self-stretch border-t border-white/[.06] pt-4", hideWhenCollapsed)}>
          <label className="flex flex-col gap-2">
            <span className="flex items-center gap-2 text-xs font-medium text-ink-soft"><FolderIcon size={14} />Proyecto</span>
            <select aria-label="Proyecto desechable" className={FIELD} value={projectId} onChange={event => handleSelectProject(event.target.value)} disabled={busy}>
              <option value="">Selecciona un proyecto</option>
              {projects.map(project => <option key={project.id} value={project.id} disabled={project.status !== "AVAILABLE"}>{project.label} · {project.status}</option>)}
            </select>
          </label>
          {projectId ? <p className="m-0 font-mono text-[11px] break-all text-ink-soft">{selectedProject?.repo_root}</p> : <p className="m-0 text-xs text-ink-soft">Crea un proyecto desechable para empezar una tarea aislada.</p>}
          <form className="flex gap-1.5" onSubmit={createProject}>
            <label className="sr-only" htmlFor="new-project-name">Nombre del proyecto nuevo</label>
            <input id="new-project-name" className="min-w-0 flex-1 rounded-lg border border-white/10 bg-paper px-2.5 py-1.5 text-sm text-ink transition-colors hover:border-white/25 focus-visible:border-river focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-river" value={projectName} maxLength={64} onChange={event => setProjectName(event.target.value)} />
            <button type="submit" className={cn(ICON_BTN, "border border-white/10 disabled:cursor-not-allowed disabled:opacity-50")} aria-label="Crear proyecto desechable" title="Crear proyecto desechable" disabled={busy || !projectName.trim()}><AddIcon /></button>
          </form>
        </section>

        <fieldset className={cn("m-0 flex flex-col gap-1 self-stretch border-0 border-t border-white/[.06] p-0 pt-4", hideWhenCollapsed)} disabled={busy}>
          <legend className="float-left mb-2 flex items-center gap-2 text-xs font-medium text-ink-soft"><LayersIcon size={14} />Modo de ejecución</legend>
          {modes.map(option => (
            <label key={option.value} className={cn("relative flex cursor-pointer items-start gap-2.5 rounded-lg border px-2.5 py-2 text-sm transition-colors has-[:focus-visible]:outline-2 has-[:focus-visible]:outline-river", mode === option.value ? "border-white/20 bg-white/[.06] text-ink" : "border-transparent text-ink-soft hover:bg-white/[.03] hover:text-ink", option.disabled && "cursor-not-allowed opacity-50 hover:bg-transparent hover:text-ink-soft")}>
              <input type="radio" name="run-mode" value={option.value} className="sr-only" checked={mode === option.value} disabled={option.disabled} onChange={() => setMode(option.value)} />
              <span aria-hidden="true" className={cn("mt-1 grid size-3.5 shrink-0 place-items-center rounded-full border", mode === option.value ? "border-ink" : "border-white/25")}>{mode === option.value ? <span className="size-1.5 rounded-full bg-ink" /> : null}</span>
              <span className="min-w-0">
                <span className="block font-medium">{option.label}{option.disabled ? <span className="ml-1.5 font-mono text-[10px] font-normal text-gate">{readiness ? "no disponible" : readinessFailed ? "sin respuesta" : "comprobando…"}</span> : null}</span>
                <span className="block text-xs leading-snug text-ink-soft">{option.hint}</span>
              </span>
            </label>
          ))}
          <p className="m-0 mt-2 font-mono text-[10.5px] leading-relaxed text-ink-soft" data-testid="mission-readiness">
          {readiness ? `Single ${readiness.single_enabled ? "habilitado" : "no disponible"} · misión ${readiness.enabled ? "habilitada" : "deshabilitada por el operador"} · Gravity → Codex ${readiness.gravity_codex_preflight ?? "NOT_AVAILABLE"}` : readinessFailed ? "Estado de misión sin respuesta." : "Comprobando disponibilidad…"}
          </p>
          {readiness && !mode ? <p role="status" className="m-0 text-xs text-gate">No hay modos de ejecución disponibles. Habilita un modo en el servidor para enviar órdenes.</p> : null}
        </fieldset>
      </aside>

      <div className="flex min-w-0 flex-1 flex-col">
        <header className="sticky top-0 z-30 flex h-14 items-center gap-2 border-b border-white/[.07] bg-paper/85 px-3 backdrop-blur-md sm:px-4">
          <button type="button" className={cn(ICON_BTN, "md:hidden")} aria-label="Abrir menú" aria-expanded={navOpen} aria-controls="castor-sidebar" onClick={() => setNavOpen(true)}><Menu className="size-4" aria-hidden="true" /></button>
          <h1 className="m-0 min-w-0 truncate text-[15px] font-medium text-ink"><span className="text-ink-soft">Órdenes / </span>{selectedProject?.label ?? "Sin proyecto"}</h1>
          <StatusBadge tone={run.tone} className="shrink-0">{run.label}</StatusBadge>
          {failureReason ? <span className="min-w-0 truncate font-mono text-[11px] text-alert" title={dependencyErrorText(failureReason)}>{dependencyErrorText(failureReason)}</span> : null}
          <span translate="no" className="ml-auto hidden font-mono text-[11px] text-ink-soft sm:inline">sesión {sessionId.slice(0, 8)}</span>
          <button type="button" className={cn(ICON_BTN, "ml-auto sm:ml-0", railOpen && "bg-white/[.06] text-ink")} aria-label={railOpen ? "Ocultar panel de agentes" : "Mostrar panel de agentes"} aria-expanded={railOpen} aria-controls="castor-rail" onClick={() => setRailOpen(!railOpen)}><PanelRightIcon /></button>
        </header>

        <main className="mx-auto flex w-full max-w-[54rem] flex-1 flex-col gap-4 px-3 pt-5 pb-16 sm:px-6">
          {pairingNeeded ? (
            // The operator code is a human gate: it takes the reserved amber.
            <form onSubmit={handlePairAndCancel} className="cs-toast rounded-xl border border-gate/40 bg-gate/[.07] p-4">
              <div className="flex items-start gap-3">
                <span aria-hidden="true" className="grid size-8 shrink-0 place-items-center rounded-lg bg-gate/15 text-gate"><KeyRound className="size-4" /></span>
                <div className="min-w-0 flex-1 space-y-2">
                  <p className="m-0 font-medium text-gate-ink">{activeRun ? "Autorización de operador requerida para cancelar" : "Autorización de operador requerida para iniciar"}</p>
                  <p className="m-0 text-sm text-ink-soft">Introduce el código de operador (formato ABCD-EFGH): el que fijaste al arrancar el servidor con ORCHESTOR_OPERATOR_CODE o, si no lo fijaste, el que muestra su terminal.</p>
                  <div className="flex flex-wrap gap-2 pt-1">
                    <label htmlFor="cancel-pairing-code" className="sr-only">Código de operador</label>
                    <input id="cancel-pairing-code" className="w-44 rounded-lg border border-white/15 bg-paper px-3 py-2 font-mono tracking-[0.14em] text-ink uppercase placeholder:text-ink-soft/70 focus-visible:border-river focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-river" placeholder="ABCD-EFGH" value={pairingCode} onChange={e => setPairingCode(e.target.value)} maxLength={9} autoComplete="off" spellCheck={false} />
                    <Button type="submit" variant="gate" disabled={!pairingCode.trim()}>
                      {activeRun ? "Emparejar y cancelar" : pendingRun ? "Emparejar e iniciar" : "Emparejar"}
                    </Button>
                    {!activeRun && pendingRun ? <Button type="button" variant="outline" onClick={cancelPairing}>Cancelar</Button> : null}
                  </div>
                </div>
              </div>
            </form>
          ) : null}
          {mode === "mission" && readiness ? <MissionS0Panel readiness={readiness} busy={busy} onStart={() => void startMission()} /> : null}
          <ChatPanel messages={state.detail.messages} objectives={state.detail.objectives} onSend={send} sending={busy || !projectId || !mode || !availableModes.includes(mode)} error={error} runEvents={events} onCancel={cancel} provider={provider} onProviderChange={setProvider} mode={mode ?? "single"} dock={activeDock} runStartedCount={runStartedCount} />

          {live ? (
            <details className="group overflow-hidden rounded-xl border border-white/[.08] bg-sheet" onToggle={event => setDetailOpen(event.currentTarget.open)}>
              <summary className="flex cursor-pointer list-none flex-wrap items-center gap-x-3 gap-y-1 px-3.5 py-3 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-river [&::-webkit-details-marker]:hidden">
                <DashboardIcon className="text-ink-soft" />
                <h2 className="m-0 text-sm font-medium text-ink">Mission Control</h2>
                <p className="m-0 font-mono text-[10.5px] tracking-wide text-ink-soft uppercase" data-testid="live-provenance">Ejecución real · eventos del runtime ({live.provenance}) · invocaciones {live.budget.provider_invocations}{live.finalStatus ? ` · ${live.finalStatus}` : " · en curso"}</p>
                <ChevronDown aria-hidden="true" className="ml-auto size-4 text-ink-soft transition-transform group-open:rotate-180" />
              </summary>
              {detailOpen ? (
                <div className="space-y-4 border-t border-white/[.06] p-3 sm:p-4">
                  <div className="overflow-x-auto rounded-lg border border-white/[.08] bg-paper">
                    <table className="w-full text-left text-xs" aria-label="Agentes de la misión">
                      <thead><tr className="border-b border-white/[.08] text-ink-soft"><th className="p-2.5 font-medium">Agente</th><th className="p-2.5 font-medium">Rol</th><th className="p-2.5 font-medium">Estado</th><th className="p-2.5 font-medium">Tarea asignada</th><th className="p-2.5 font-medium">Última acción</th><th className="p-2.5 font-medium">Invocaciones</th></tr></thead>
                      <tbody>{live.agents.map(agent => <tr key={`${agent.agent}/${agent.role}`} className="border-b border-white/[.05] align-top last:border-b-0"><td className="p-2.5 font-mono text-ink">{agent.agent}</td><td className="p-2.5 text-ink-soft">{agent.role}</td><td className="p-2.5"><StatusBadge tone={agentTone(agent.state).tone}>{agent.state}</StatusBadge></td><td className="p-2.5 font-mono text-[11px] break-all text-ink-soft">{agent.write_scope.join(", ") || "—"}</td><td className="p-2.5 text-ink-soft">{agent.last_action}</td><td className="p-2.5 font-mono text-ink">{agent.invocations}</td></tr>)}</tbody>
                    </table>
                  </div>
                  <Suspense fallback={<p role="status" className="m-0 text-sm text-ink-soft">Cargando el detalle…</p>}>
                    <RunInsightsPanel insights={live.insights} />
                    <div className="overflow-hidden rounded-lg border border-white/[.08]">
                      <M0ObservabilityDashboard className="min-h-0!" execution={live.execution} worker={live.worker} auditor={live.auditor} events={live.events} tasks={live.tasks} gates={live.gates} auditReport={live.auditReport} scopeReport={live.scopeReport} budget={live.budget} errorInfo={live.errorInfo} approvalState={live.approvalState} integrationReadiness={live.integrationReadiness} onCancelExecution={activeRun ? () => void cancel() : undefined} interactiveStateSelector={false} />
                    </div>
                  </Suspense>
                </div>
              ) : null}
            </details>
          ) : null}
        </main>
      </div>

      {railOpen ? <button type="button" aria-label="Cerrar panel de agentes" className="fixed inset-0 z-40 bg-black/60 xl:hidden" onClick={() => setRailOpenState(false)} /> : null}
      <aside id="castor-rail" aria-label="Agentes y motor" className={cn("cs-rail fixed inset-y-0 right-0 z-50 w-[300px] max-w-[88vw] flex-col gap-6 overflow-y-auto border-l border-white/[.07] bg-sheet p-4 xl:sticky xl:top-0 xl:z-auto xl:h-dvh", railOpen ? "flex" : "hidden")}>
        <section>
          <div className="flex items-start justify-between gap-2">
            <RailHeading>{(live || (isPhased && events.some(e => e.type === "run_started"))) ? "Agentes de esta ejecución" : "Agentes del modo elegido"}</RailHeading>
            <button type="button" className={cn(ICON_BTN, "-mt-2 -mr-2 size-8 xl:hidden")} aria-label="Cerrar panel de agentes" onClick={() => setRailOpen(false)}><X className="size-4" aria-hidden="true" /></button>
          </div>
          <ul className="m-0 flex list-none flex-col gap-1 p-0">
            {planned.map(a => {
              const agentKey = a.agent.toLowerCase()
              const cfg = agentMetrics.config[agentKey]
              let modelEffortSuffix = ""
              if (cfg?.model && cfg?.effort) {
                modelEffortSuffix = ` · ${cfg.model}/${cfg.effort}`
              } else if (cfg?.model) {
                modelEffortSuffix = ` · ${cfg.model}`
              } else if (cfg?.effort) {
                modelEffortSuffix = ` · ${cfg.effort}`
              }

              const usage = agentMetrics.tokens[agentKey]
              let tokenSuffix = ""
              if (usage && usage.hasUsage) {
                tokenSuffix = ` · ${formatTokensK(usage.total_tokens)} tokens`
              }

              return (
                <li key={a.key} className="flex items-center gap-2.5 rounded-lg py-1.5">
                  <span className="grid size-8 shrink-0 place-items-center rounded-lg border border-white/10 bg-paper text-ink"><AgentMark agent={a.agent} className="size-4" /></span>
                  <span className="min-w-0 flex-1">
                    <span className="block text-sm font-medium text-ink capitalize">{a.agent}</span>
                    <span className="block truncate font-mono text-[11px] text-ink-soft">{a.role} · {a.detail}{modelEffortSuffix}{tokenSuffix}</span>
                  </span>
                  <StatusBadge tone={a.tone} className="shrink-0">{a.label}</StatusBadge>
                </li>
              )
            })}
          </ul>
        </section>
        <section>
          <RailHeading>Motor</RailHeading>
          <dl className="m-0 flex flex-col gap-2 text-sm">
            {(["codex", "claude"] as const).map(agent => { const badge = containmentBadge(agent); return <div key={agent} className="flex items-start justify-between gap-3"><dt className="text-ink-soft capitalize">{agent} · contención</dt><dd className="m-0 min-w-0 text-right"><StatusBadge className="max-w-full whitespace-normal break-words text-left" tone={badge.tone}>{badge.label}</StatusBadge></dd></div> })}
            <div className="flex items-start justify-between gap-3"><dt className="text-ink-soft">Red Codex</dt><dd className="m-0 min-w-0 text-right"><StatusBadge className="max-w-full whitespace-normal break-words text-left" tone={readiness?.implementer_network.codex === "HTTPS_443_DNS" ? "gate" : "idle"}>{readiness?.implementer_network.codex === "HTTPS_443_DNS" ? "solo HTTPS (443) y DNS" : readinessFailed ? "sin respuesta" : "comprobando…"}</StatusBadge></dd></div>
            <div className="flex items-start justify-between gap-3"><dt className="text-ink-soft">Lanzador genérico</dt><dd className="m-0 min-w-0 text-right"><StatusBadge className="max-w-full whitespace-normal break-words text-left" tone={readiness?.engine_generic_isolation.status === "UNAVAILABLE" ? "idle" : readiness?.engine_generic_isolation.status === "VERIFIED" ? "ok" : "alert"}>{readiness?.engine_generic_isolation.status === "UNAVAILABLE" ? "no disponible" : readiness?.engine_generic_isolation.status ?? (readinessFailed ? "sin respuesta" : "comprobando…")}</StatusBadge></dd></div>
            <div className="flex items-center justify-between gap-3"><dt className="text-ink-soft">Modo</dt><dd className="m-0 text-ink">{modes.find(m => m.value === mode)?.label}</dd></div>
            {mode === "mission" && readiness?.s0 ? <>
              <div className="flex items-center justify-between gap-3"><dt className="text-ink-soft">Invocaciones máx.</dt><dd className="m-0 font-mono text-ink">{readiness.s0.limits.max_provider_invocations}</dd></div>
              <div className="flex items-center justify-between gap-3"><dt className="text-ink-soft">Reparaciones máx.</dt><dd className="m-0 font-mono text-ink">{readiness.s0.limits.max_repairs}</dd></div>
            </> : null}
            <div className="flex items-start justify-between gap-3">
              <dt className="text-ink-soft">Modelo · esfuerzo</dt>
              <dd className="m-0 min-w-0 text-right font-mono text-[11px] text-ink">
                {hasModelEffortConfig ? (
                  <span className="flex flex-col items-end gap-0.5">
                    <span>Claude · {formatModelEffort(readiness?.claude_model, readiness?.claude_effort)}</span>
                    <span>Codex · {formatModelEffort(readiness?.codex_model, readiness?.codex_effort)}</span>
                  </span>
                ) : (
                  <span className="text-ink-soft">por defecto</span>
                )}
              </dd>
            </div>
            <div className="flex items-start justify-between gap-3">
              <dt className="text-ink-soft">Tokens del run</dt>
              <dd className="m-0 min-w-0 text-right font-mono text-[11px] text-ink">
                {agentMetrics.totalReportedTokens !== null ? (
                  <span className="flex flex-col items-end gap-0.5">
                    <span>{formatTokensK(agentMetrics.totalReportedTokens)}</span>
                    {agentMetrics.unreportedAgents.length > 0 ? (
                      <span className="text-[10px] text-ink-soft">({agentMetrics.unreportedAgents.join(", ")}: no informado)</span>
                    ) : null}
                  </span>
                ) : Object.keys(agentMetrics.invocations).length > 0 ? (
                  <span className="text-ink-soft">no informado</span>
                ) : (
                  <span className="text-ink-soft">—</span>
                )}
              </dd>
            </div>
          </dl>
          {readiness?.engine_generic_isolation.status === "UNAVAILABLE" ? <p className="m-0 mt-2 text-xs leading-relaxed text-ink-soft">Este estado no afecta a los modos de misión de LiveRunner.</p> : null}
          <div className="mt-3"><OperatorAuthNotice readiness={readiness} /></div>
        </section>
        <section className="rounded-xl border border-gate/25 bg-gate/[.06] p-3.5">
          <p className="m-0 flex items-center gap-2 text-sm font-medium text-gate-ink"><ShieldCheckIcon size={15} />Integración manual</p>
          <p className="m-0 mt-1.5 text-xs leading-relaxed text-ink-soft">La integración automática está desactivada: el candidato queda en su rama hasta que lo revises.</p>
        </section>
      </aside>
    </div>
  )
}
