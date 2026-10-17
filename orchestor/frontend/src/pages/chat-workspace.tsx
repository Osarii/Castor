import { useCallback, useEffect, useRef, useState, type FormEvent } from "react"
import { Link, useParams } from "react-router"
import { BrandLockup } from "@/components/landing/site-nav"
import { ChatPanel } from "@/components/workspace/panels"
import { Button, buttonVariants } from "@/components/ui/button"
import { ApiFailure, api, type LiveProject, type ProviderName, type RunEvent, type SessionDetail } from "@/lib/api"
import { asFailure } from "@/lib/hooks"

type LoadState = { status: "loading" } | { status: "ready"; detail: SessionDetail } | { status: "error"; error: ApiFailure }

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
  const streamingRef = useRef(false)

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

  const send = async (text: string) => {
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
    if (!projectId) {
      setError(new ApiFailure("http", "PROJECT_REQUIRED", "Selecciona o crea un proyecto desechable antes de ejecutar."))
      return false
    }

    setBusy(true)
    setEvents([])
    setError(null)

    try {
      const { run_id } = await api.startRun(sessionId, text, provider, projectId)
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
      setError(asFailure(value))
      await load()
      return false
    } finally {
      setBusy(false)
    }
  }

  const [pairingCode, setPairingCode] = useState("")
  const [pairingNeeded, setPairingNeeded] = useState(false)

  const cancel = async () => {
    if (!activeRun) return
    try {
      await api.cancelRun(activeRun)
      setPairingNeeded(false)
    } catch (value) {
      const fail = asFailure(value)
      if (fail.code === "PAIRING_REQUIRED" || fail.code === "OPERATOR_REQUIRED") {
        setPairingNeeded(true)
        setError(new ApiFailure("http", "PAIRING_REQUIRED", "Para cancelar la ejecución se requiere el código de operador de la terminal."))
      } else {
        setError(fail)
      }
    }
  }

  const handlePairAndCancel = async (e: FormEvent) => {
    e.preventDefault()
    if (!pairingCode.trim() || !activeRun) return
    try {
      await api.pair(pairingCode.trim().toUpperCase())
      setPairingNeeded(false)
      await api.cancelRun(activeRun)
      setError(null)
    } catch (value) {
      setError(asFailure(value))
    }
  }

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

  if (state.status === "loading") return <p role="status" className="p-8">Cargando el chat…</p>
  if (state.status === "error") {
    return (
      <main className="mx-auto flex min-h-dvh max-w-xl flex-col justify-center gap-3 px-4">
        <h1 className="type-title text-3xl">Chat no disponible</h1>
        <p role="alert">{state.error.message} ({state.error.code})</p>
        <div className="flex gap-2">
          <Button onClick={() => void load()}>Reintentar</Button>
          <Link to="/workspace" className={buttonVariants({ variant: "outline" })}>Nueva sesión</Link>
        </div>
      </main>
    )
  }

  return (
    <div className="min-h-dvh">
      <header className="border-b border-ink/15">
        <div className="mx-auto flex h-16 max-w-4xl items-center justify-between px-4">
          <Link to="/" aria-label="OSARII ORCHESTOR, volver a la portada"><BrandLockup /></Link>
          <Link to={`/sessions/${sessionId}`} className={buttonVariants({ variant: "outline", size: "sm" })}>Mission Control</Link>
        </div>
      </header>
      <main className="mx-auto max-w-4xl px-4 py-8">
        <h1 className="type-title mb-2 text-3xl">Chat con ORCHESTOR</h1>
        <p className="mb-5 text-sm text-ink-soft">Sesión {sessionId.slice(0, 8)} · Codex y Claude trabajan sobre un worktree desechable aislado.</p>
        <section className="mb-4 rounded-lg border border-ink/15 bg-paper p-4" aria-label="Proyecto desechable">
          <label className="block text-sm text-ink-soft">Proyecto
            <select aria-label="Proyecto desechable" className="mt-1 block w-full rounded border border-ink/20 bg-paper px-3 py-2 text-ink" value={projectId} onChange={event => handleSelectProject(event.target.value)} disabled={busy}>
              <option value="">Selecciona un proyecto</option>
              {projects.map(project => <option key={project.id} value={project.id} disabled={project.status !== "AVAILABLE"}>{project.label} · {project.status}</option>)}
            </select>
          </label>
          {projectId ? <p className="mb-0 mt-2 break-all text-xs text-ink-soft">{projects.find(project => project.id === projectId)?.repo_root}</p> : <p className="mb-0 mt-2 text-xs text-ink-soft">Crea un proyecto nuevo para empezar una tarea aislada.</p>}
          <form className="mt-3 flex flex-wrap gap-2" onSubmit={createProject}>
            <label className="sr-only" htmlFor="new-project-name">Nombre del proyecto nuevo</label>
            <input id="new-project-name" className="min-w-48 flex-1 rounded border border-ink/20 bg-paper px-3 py-2 text-sm" value={projectName} maxLength={64} onChange={event => setProjectName(event.target.value)} />
            <Button type="submit" variant="outline" disabled={busy || !projectName.trim()}>Crear proyecto desechable</Button>
          </form>
        </section>
        {pairingNeeded && activeRun ? (
          <form onSubmit={handlePairAndCancel} className="mb-4 rounded border border-alert/30 bg-paper p-3 text-xs space-y-2">
            <p className="font-semibold text-alert">Autorización de operador requerida para cancelar</p>
            <p className="text-ink-soft">Introduce el código de operador de 8 caracteres que muestra la terminal del servidor (por ejemplo: ABCD-EFGH):</p>
            <div className="flex gap-2">
              <label htmlFor="cancel-pairing-code" className="sr-only">Código de operador</label>
              <input
                id="cancel-pairing-code"
                className="rounded border border-ink/20 bg-paper px-3 py-1.5 font-mono text-xs uppercase"
                placeholder="ABCD-EFGH"
                value={pairingCode}
                onChange={e => setPairingCode(e.target.value)}
                maxLength={9}
              />
              <Button type="submit" size="sm" variant="outline" disabled={!pairingCode.trim()}>
                Emparejar y cancelar
              </Button>
            </div>
          </form>
        ) : null}
        <ChatPanel messages={state.detail.messages} objectives={state.detail.objectives} onSend={send} sending={busy || !projectId} error={error} runEvents={events} onCancel={cancel} provider={provider} onProviderChange={setProvider} />
      </main>
    </div>
  )
}
