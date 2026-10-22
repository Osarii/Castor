import type { RunEvent } from "@/lib/api"

const dependencyErrors: Record<string, string> = {
  DEPENDENCY_LOCKFILE_REQUIRED: "falta un package-lock.json válido en el commit base",
  DEPENDENCY_NODE_MODULES_NOT_IGNORED: "node_modules debe estar ignorado por Git",
  DEPENDENCY_INSTALL_FAILED: "falló la instalación de dependencias",
  DEPENDENCY_LOCKFILE_MUTATED: "la instalación modificó package.json o package-lock.json",
}
export const dependencyErrorText = (reason: string) => dependencyErrors[reason] ? `${reason} · ${dependencyErrors[reason]}` : reason

export type PhaseStatus =
  | "verified"
  | "running"
  | "waiting"
  | "failed"
  | "blocked"
  | "not_started"

export type PhaseTimelineObjective = {
  id: string
  statement?: string
  kind?: string
  path?: string
  verified?: boolean
  detail?: string
}

export type PhaseTimelineItem = {
  id: string
  title: string
  status: PhaseStatus
  reason: string | null
  objectives: PhaseTimelineObjective[]
  baseSha: string | null
  candidateSha: string | null
  invocations: { used: number; max: number }
  contextBytes: number | null
  contextSha: string | null
  dependencyInstallations?: Array<{ package_root: string; package_count: number; lockfile_sha256: string }>
  dependencyRequests?: Array<{ name: string; version: string; package_root: string; reason: string }>
}

export type PhaseTimelineResult = {
  phases: PhaseTimelineItem[]
  used: number
  budget: number
  planSha: string | null
}

function normalizeStatus(raw: unknown): PhaseStatus {
  if (typeof raw !== "string") return "not_started"
  const upper = raw.toUpperCase()
  if (upper === "VERIFIED") return "verified"
  if (upper === "RUNNING") return "running"
  if (upper === "WAITING") return "waiting"
  if (upper === "FAILED") return "failed"
  if (upper === "BLOCKED") return "blocked"
  if (upper === "NOT_STARTED") return "not_started"
  const lower = raw.toLowerCase()
  if (lower === "verified" || lower === "running" || lower === "waiting" || lower === "failed" || lower === "blocked" || lower === "not_started") {
    return lower as PhaseStatus
  }
  return "not_started"
}

export function phaseTimeline(events: RunEvent[], result?: any): PhaseTimelineResult {
  const safeEvents: any[] = Array.isArray(events) ? events : []
  const runFinished = safeEvents.find(e => e.type === "run_finished")
  const effectiveResult = result ?? runFinished?.result
  const isFinished = Boolean(effectiveResult || runFinished)

  const runStarted = safeEvents.find(e => e.type === "run_started")
  const planCreated: any = safeEvents.find(e => e.type === "plan_created")
  const planProposed: any = safeEvents.find(e => e.type === "phased_plan_proposed")

  const budget = Number(effectiveResult?.invocation_budget ?? runStarted?.invocation_budget ?? planCreated?.invocation_budget ?? 0)
  const planSha = (effectiveResult?.plan_sha256 ?? planProposed?.plan_sha256 ?? planCreated?.phased_plan_sha256 ?? null) as string | null

  // Count total provider_started events across execution
  const totalProviderStarted = safeEvents.filter(e => e.type === "provider_started").length

  // When finished, result commands. While running, count each invocation by provider_started.
  const used = isFinished
    ? Number(effectiveResult?.provider_invocations ?? runFinished?.provider_invocations ?? totalProviderStarted)
    : totalProviderStarted

  function countPhaseInvocations(phaseId: string): number {
    const startIndex = safeEvents.findIndex(e => e.type === "phase_started" && e.phase_id === phaseId)
    if (startIndex === -1) return 0
    const endIndex = safeEvents.findIndex(e => e.type === "phase_completed" && e.phase_id === phaseId)
    const slice = endIndex === -1
      ? safeEvents.slice(startIndex + 1)
      : safeEvents.slice(startIndex + 1, endIndex)
    return slice.filter(e => e.type === "provider_started").length
  }

  // 1. Gather planned phases list & dependency structure
  type PlannedPhaseMeta = {
    id: string
    title?: string
    depends_on?: string[]
    objectives?: PhaseTimelineObjective[]
    max_invocations?: number
  }

  const plannedMap = new Map<string, PlannedPhaseMeta>()
  const orderedIds: string[] = []

  const addPhaseId = (id: string, meta?: Partial<PlannedPhaseMeta>) => {
    if (!id) return
    if (!plannedMap.has(id)) {
      plannedMap.set(id, { id, ...meta })
      orderedIds.push(id)
    } else if (meta) {
      const existing = plannedMap.get(id)!
      plannedMap.set(id, { ...existing, ...meta })
    }
  }

  // Check plan_created
  if (planCreated) {
    if (Array.isArray(planCreated.plan?.phases)) {
      for (const p of planCreated.plan.phases) {
        if (p?.id) {
          addPhaseId(p.id, {
            title: p.title,
            depends_on: Array.isArray(p.depends_on) ? p.depends_on : [],
            objectives: Array.isArray(p.objectives) ? p.objectives.map((o: any) => ({
              id: o.id,
              statement: o.statement,
              kind: o.verification?.kind,
              path: o.verification?.path,
            })) : undefined,
            max_invocations: p.limits?.max_provider_invocations,
          })
        }
      }
    } else if (Array.isArray(planCreated.phases)) {
      // Could be waves: [['phase-1'], ['phase-2']]
      let prevWavePhaseId: string | null = null
      for (let w = 0; w < planCreated.phases.length; w++) {
        const wave = planCreated.phases[w]
        if (Array.isArray(wave)) {
          for (const item of wave) {
            const id = typeof item === "string" ? item : item?.id
            if (id) {
              const deps = typeof item === "object" && Array.isArray(item.depends_on)
                ? item.depends_on
                : prevWavePhaseId ? [prevWavePhaseId] : []
              addPhaseId(id, {
                title: typeof item === "object" ? item.title : undefined,
                depends_on: deps,
              })
            }
          }
          if (wave.length > 0) {
            const first = wave[0]
            prevWavePhaseId = typeof first === "string" ? first : first?.id ?? null
          }
        } else if (typeof wave === "string" || wave?.id) {
          const id = typeof wave === "string" ? wave : wave.id
          const deps = typeof wave === "object" && Array.isArray(wave.depends_on)
            ? wave.depends_on
            : prevWavePhaseId ? [prevWavePhaseId] : []
          addPhaseId(id, {
            title: typeof wave === "object" ? wave.title : undefined,
            depends_on: deps,
          })
          prevWavePhaseId = id
        }
      }
    }
  }

  if (Array.isArray(planProposed?.phases)) {
    for (const p of planProposed.phases) {
      if (p?.id) addPhaseId(p.id, {
        title: p.title,
        depends_on: Array.isArray(p.depends_on) ? p.depends_on : [],
        objectives: Array.isArray(p.objectives) ? p.objectives.map((o: any) => ({
          id: o.id, statement: o.statement, kind: o.verification?.kind, path: o.verification?.path,
        })) : undefined,
        max_invocations: p.limits?.max_provider_invocations,
      })
    }
  }

  // Check effectiveResult?.phases
  if (Array.isArray(effectiveResult?.phases)) {
    for (const p of effectiveResult.phases) {
      const id = p?.phase_id ?? p?.id
      if (id) addPhaseId(id, p.title ? { title: p.title } : undefined)
    }
  }

  // Check phase_started events
  for (const e of safeEvents) {
    if (e.type === "phase_started" && e.phase_id) {
      addPhaseId(e.phase_id, {
        title: e.title,
        depends_on: Array.isArray(e.depends_on) ? e.depends_on : [],
        objectives: Array.isArray(e.objectives) ? e.objectives : [],
        max_invocations: e.max_provider_invocations,
      })
    }
  }

  // 2. Build items for each phase
  const phases: PhaseTimelineItem[] = []

  for (let i = 0; i < orderedIds.length; i++) {
    const id = orderedIds[i]
    const meta = plannedMap.get(id)
    const countedInvocations = countPhaseInvocations(id)

    const startedEvent = safeEvents.find(e => e.type === "phase_started" && e.phase_id === id)
    const completedEvent = safeEvents.find(e => e.type === "phase_completed" && e.phase_id === id)
    const resultPhase = Array.isArray(effectiveResult?.phases)
      ? effectiveResult.phases.find((p: any) => (p.phase_id === id || p.id === id))
      : undefined

    const title = startedEvent?.title ?? meta?.title ?? resultPhase?.title ?? id
    const dependsOn = startedEvent?.depends_on ?? meta?.depends_on ?? (i > 0 ? [orderedIds[i - 1]] : [])
    const dependencyId = dependsOn.length > 0 ? dependsOn[0] : null

    // Base objectives from phase_started or meta
    const baseObjectives: PhaseTimelineObjective[] = (startedEvent?.objectives ?? meta?.objectives ?? []).map((o: any) => ({
      id: o.id,
      statement: o.statement,
      kind: o.kind ?? o.verification?.kind,
      path: o.path ?? o.verification?.path,
    }))

    if (isFinished && resultPhase) {
      // Honest Rule: "al terminar, el result.phases final manda sobre los eventos."
      const status = normalizeStatus(resultPhase.status)
      const reason = resultPhase.reason ?? null
      const baseSha = resultPhase.base_sha ?? null
      const candidateSha = resultPhase.candidate_sha ?? null
      const contextBytes = resultPhase.context_pack_bytes != null
        ? Number(resultPhase.context_pack_bytes)
        : (completedEvent?.context_pack_bytes != null ? Number(completedEvent.context_pack_bytes) : null)
      const contextSha = (resultPhase.context_pack_sha256 ?? completedEvent?.context_pack_sha256 ?? null) as string | null
      const usedInvocations = resultPhase.provider_invocations != null ? Number(resultPhase.provider_invocations) : countedInvocations
      const maxInvocations = Number(startedEvent?.max_provider_invocations ?? meta?.max_invocations ?? 0)

      // Merge verified & detail into objectives
      const outcomeObjs = Array.isArray(resultPhase.result?.objectives)
        ? resultPhase.result.objectives
        : Array.isArray(resultPhase.objectives)
          ? resultPhase.objectives
          : Array.isArray(completedEvent?.objectives)
            ? completedEvent.objectives
            : []

      const mergedObjectives: PhaseTimelineObjective[] = baseObjectives.length > 0
        ? baseObjectives.map(o => {
            const out = outcomeObjs.find((x: any) => x.id === o.id)
            return {
              ...o,
              verified: out?.verified,
              detail: out?.evidence?.detail ?? out?.detail,
            }
          })
        : outcomeObjs.map((o: any) => ({
            id: o.id,
            statement: o.statement,
            kind: o.evidence?.kind ?? o.kind,
            path: o.path,
            verified: o.verified,
            detail: o.evidence?.detail ?? o.detail,
          }))

      phases.push({
        id,
        title,
        status,
        reason,
        objectives: mergedObjectives,
        baseSha,
        candidateSha,
        invocations: { used: usedInvocations, max: maxInvocations },
        contextBytes,
        contextSha,
        dependencyInstallations: resultPhase.dependency_installations ?? completedEvent?.dependency_installations ?? [],
        dependencyRequests: resultPhase.result?.dependency_requests ?? completedEvent?.dependency_requests ?? [],
      })
    } else if (completedEvent) {
      // Honest Rule: "una fase solo es 'verified' si su phase_completed dice VERIFIED;"
      const status = completedEvent.status === "VERIFIED"
        ? "verified"
        : completedEvent.status === "BLOCKED"
          ? "blocked"
          : "failed"

      const reason = completedEvent.reason ?? null
      const baseSha = completedEvent.base_sha ?? startedEvent?.base_sha ?? null
      const candidateSha = completedEvent.candidate_sha ?? null
      const usedInvocations = completedEvent.provider_invocations != null ? Number(completedEvent.provider_invocations) : countedInvocations
      const maxInvocations = Number(startedEvent?.max_provider_invocations ?? meta?.max_invocations ?? 0)
      const contextBytes = completedEvent.context_pack_bytes != null ? Number(completedEvent.context_pack_bytes) : null
      const contextSha = (completedEvent.context_pack_sha256 ?? null) as string | null

      const outcomeObjs = Array.isArray(completedEvent.objectives) ? completedEvent.objectives : []
      const mergedObjectives: PhaseTimelineObjective[] = baseObjectives.length > 0
        ? baseObjectives.map(o => {
            const out = outcomeObjs.find((x: any) => x.id === o.id)
            return {
              ...o,
              verified: out?.verified,
              detail: out?.evidence?.detail ?? out?.detail,
            }
          })
        : outcomeObjs.map((o: any) => ({
            id: o.id,
            verified: o.verified,
            detail: o.detail,
          }))

      phases.push({
        id,
        title,
        status,
        reason,
        objectives: mergedObjectives,
        baseSha,
        candidateSha,
        invocations: { used: usedInvocations, max: maxInvocations },
        contextBytes,
        contextSha,
        dependencyInstallations: completedEvent.dependency_installations ?? [],
        dependencyRequests: completedEvent.dependency_requests ?? [],
      })
    } else if (startedEvent) {
      // Honest Rule: "'running' es la que tiene phase_started sin phase_completed;"
      const status: PhaseStatus = "running"
      const reason = null
      const baseSha = startedEvent.base_sha ?? null
      const candidateSha = null
      const usedInvocations = countedInvocations
      const maxInvocations = Number(startedEvent.max_provider_invocations ?? meta?.max_invocations ?? 0)

      phases.push({
        id,
        title,
        status,
        reason,
        objectives: baseObjectives,
        baseSha,
        candidateSha,
        invocations: { used: usedInvocations, max: maxInvocations },
        contextBytes: null,
        contextSha: null,
      })
    } else {
      // Honest Rule: "las que aún no empezaron son 'waiting' mientras la ejecución está activa
      // (con el id de la fase de la que dependen) y 'not_started' cuando la ejecución terminó;"
      const status: PhaseStatus = isFinished ? "not_started" : "waiting"
      const reason = isFinished ? "PREVIOUS_PHASE_NOT_VERIFIED" : dependencyId
      const maxInvocations = Number(meta?.max_invocations ?? 0)

      phases.push({
        id,
        title,
        status,
        reason,
        objectives: baseObjectives,
        baseSha: null,
        candidateSha: null,
        invocations: { used: 0, max: maxInvocations },
        contextBytes: null,
        contextSha: null,
      })
    }
  }

  return {
    phases,
    used,
    budget,
    planSha,
  }
}
