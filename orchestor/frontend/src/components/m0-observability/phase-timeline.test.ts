import { describe, it, expect } from "vitest"
import { dependencyErrorText, phaseTimeline } from "./phase-timeline"
import type { RunEvent } from "@/lib/api"

describe("phaseTimeline", () => {
  it("shows installed dependencies and operator requests in the completed phase", () => {
    const installed = { package_root: "backend/", package_count: 12, lockfile_sha256: "a".repeat(64) }
    const request = { name: "express", version: "5.1.0", package_root: "backend/", reason: "API" }
    const events: RunEvent[] = [
      { id: 1, type: "phased_plan_proposed", phases: [{ id: "backend", title: "Backend", depends_on: [], objectives: [], limits: { max_provider_invocations: 3 } }] },
      { id: 2, type: "phase_completed", phase_id: "backend", status: "VERIFIED", dependency_installations: [installed], dependency_requests: [request] },
    ]
    const item = phaseTimeline(events).phases[0]
    expect(item.dependencyInstallations).toEqual([installed])
    expect(item.dependencyRequests).toEqual([request])
    expect(dependencyErrorText("DEPENDENCY_LOCKFILE_MUTATED")).toContain("modificó package.json")
  })
  it("keeps proposed titles and budgets for phases that have not started", () => {
    const events: RunEvent[] = [
      { id: 1, type: "phased_plan_proposed", plan_sha256: "proposed-sha", phases: [
        { id: "p1", title: "Base", depends_on: [], objectives: [], limits: { max_provider_invocations: 3 } },
        { id: "p2", title: "Interfaz", depends_on: ["p1"], objectives: [{ id: "ui", statement: "Crear UI", verification: { kind: "file_in_candidate", path: "src/ui.tsx" } }], limits: { max_provider_invocations: 4 } },
        { id: "p3", title: "API", depends_on: ["p2"], objectives: [{ id: "api", statement: "Crear API", verification: { kind: "file_in_candidate", path: "src/api.ts" } }], limits: { max_provider_invocations: 5 } },
      ] },
      { id: 2, type: "plan_created", phases: [["p1"], ["p2"], ["p3"]] },
      { id: 3, type: "phase_started", phase_id: "p1", title: "Base", depends_on: [], max_provider_invocations: 3 },
    ]
    const timeline = phaseTimeline(events)
    expect(timeline.planSha).toBe("proposed-sha")
    expect(timeline.phases.map(p => [p.title, p.status, p.invocations.max])).toEqual([
      ["Base", "running", 3], ["Interfaz", "waiting", 4], ["API", "waiting", 5],
    ])
    expect(timeline.phases[1].objectives[0]).toMatchObject({ id: "ui", statement: "Crear UI", path: "src/ui.tsx" })
    expect(timeline.phases[2].objectives[0]).toMatchObject({ id: "api", statement: "Crear API", path: "src/api.ts" })
    const finished = phaseTimeline([...events, { id: 4, type: "run_finished", status: "FAILED", result: { mode: "phased", phases: [
      { phase_id: "p1", status: "FAILED" }, { phase_id: "p2", status: "NOT_STARTED" }, { phase_id: "p3", status: "NOT_STARTED" },
    ] } }])
    expect(finished.phases.map(p => p.title)).toEqual(["Base", "Interfaz", "API"])
  })

  const planCreatedEvent: RunEvent = {
    id: 1,
    type: "plan_created",
    at: "2026-10-20T12:00:00.000Z",
    invocation_budget: 12,
    phased_plan_sha256: "abc123plan",
    phases: [["backend"], ["frontend"]],
  }

  const phase1StartedEvent: RunEvent = {
    id: 2,
    type: "phase_started",
    phase_id: "backend",
    title: "Backend Core",
    depends_on: [],
    base_sha: "1111111111111111111111111111111111111111",
    max_provider_invocations: 5,
    invocations_before: 0,
    objectives: [
      { id: "obj-1", statement: "Verify src/core.js", kind: "file_exists", path: "src/core.js" },
    ],
  }

  const phase1CompletedEvent: RunEvent = {
    id: 3,
    type: "phase_completed",
    phase_id: "backend",
    status: "VERIFIED",
    reason: "TESTS_PASSED",
    base_sha: "1111111111111111111111111111111111111111",
    candidate_sha: "2222222222222222222222222222222222222222",
    objectives: [
      { id: "obj-1", verified: true, detail: "src/core.js verified" },
    ],
    provider_invocations: 3,
  }

  it("handles active run: running phase and waiting phase", () => {
    // Only phase 1 has started; phase 2 has not started yet
    const events: RunEvent[] = [
      planCreatedEvent,
      phase1StartedEvent,
    ]

    const timeline = phaseTimeline(events)

    expect(timeline.phases).toHaveLength(2)

    // Phase 1: running
    const p1 = timeline.phases[0]
    expect(p1.id).toBe("backend")
    expect(p1.status).toBe("running")
    expect(p1.status).not.toBe("verified")
    expect(p1.status).not.toBe("waiting")
    expect(p1.baseSha).toBe("1111111111111111111111111111111111111111")
    expect(p1.candidateSha).toBeNull()
    expect(p1.objectives[0].verified).toBeUndefined()

    // Phase 2: waiting with reason = dependency id (backend)
    const p2 = timeline.phases[1]
    expect(p2.id).toBe("frontend")
    expect(p2.status).toBe("waiting")
    expect(p2.status).not.toBe("running")
    expect(p2.status).not.toBe("verified")
    expect(p2.reason).toBe("backend")
  })

  it("handles verified phase followed by next running phase", () => {
    const phase2Started: RunEvent = {
      id: 4,
      type: "phase_started",
      phase_id: "frontend",
      title: "Frontend UI",
      depends_on: ["backend"],
      base_sha: "2222222222222222222222222222222222222222",
      max_provider_invocations: 4,
      invocations_before: 3,
      objectives: [
        { id: "obj-2", statement: "Verify src/ui.js", kind: "file_exists", path: "src/ui.js" },
      ],
    }

    const events: RunEvent[] = [
      planCreatedEvent,
      phase1StartedEvent,
      phase1CompletedEvent,
      phase2Started,
    ]

    const timeline = phaseTimeline(events)
    expect(timeline.phases[0].status).toBe("verified")
    expect(timeline.phases[0].candidateSha).toBe("2222222222222222222222222222222222222222")
    expect(timeline.phases[0].objectives[0].verified).toBe(true)

    expect(timeline.phases[1].status).toBe("running")
  })

  it("handles failed and blocked phase statuses", () => {
    const failedEvent: RunEvent = {
      id: 3,
      type: "phase_completed",
      phase_id: "backend",
      status: "FAILED",
      reason: "TESTS_FAILED",
      base_sha: "1111111111111111111111111111111111111111",
      candidate_sha: "2222222222222222222222222222222222222222",
      objectives: [{ id: "obj-1", verified: false, detail: "Tests failed" }],
      provider_invocations: 2,
    }

    const timeline = phaseTimeline([planCreatedEvent, phase1StartedEvent, failedEvent])
    expect(timeline.phases[0].status).toBe("failed")
    expect(timeline.phases[0].reason).toBe("TESTS_FAILED")

    const blockedEvent: RunEvent = {
      id: 3,
      type: "phase_completed",
      phase_id: "backend",
      status: "BLOCKED",
      reason: "PHASE_BUDGET_EXHAUSTED",
      base_sha: "1111111111111111111111111111111111111111",
      candidate_sha: null,
      objectives: [],
      provider_invocations: 0,
    }

    const timelineBlocked = phaseTimeline([planCreatedEvent, phase1StartedEvent, blockedEvent])
    expect(timelineBlocked.phases[0].status).toBe("blocked")
    expect(timelineBlocked.phases[0].reason).toBe("PHASE_BUDGET_EXHAUSTED")
  })

  it("honest rule: result.phases commands over events when run finishes and unstarted phases become not_started", () => {
    const events: RunEvent[] = [
      planCreatedEvent,
      phase1StartedEvent,
      {
        id: 3,
        type: "phase_completed",
        phase_id: "backend",
        status: "FAILED",
        reason: "REPAIR_EXHAUSTED",
        base_sha: "1111111111111111111111111111111111111111",
        candidate_sha: "2222222222222222222222222222222222222222",
        objectives: [{ id: "obj-1", verified: false, detail: "Failed" }],
        provider_invocations: 4,
      },
      {
        id: 4,
        type: "run_finished",
        status: "FAILED",
      },
    ]

    const finalResult = {
      verified: false,
      mission_status: "FAILED",
      mission_reason: "REPAIR_EXHAUSTED",
      plan_sha256: "abc123plan",
      provider_invocations: 4,
      invocation_budget: 12,
      phases: [
        {
          phase_id: "backend",
          status: "FAILED",
          reason: "REPAIR_EXHAUSTED",
          base_sha: "1111111111111111111111111111111111111111",
          candidate_sha: "2222222222222222222222222222222222222222",
          context_pack_bytes: 0,
          context_pack_sha256: null,
          provider_invocations: 4,
          result: {
            objectives: [{ id: "obj-1", verified: false, evidence: { detail: "Failed" } }],
          },
        },
        {
          phase_id: "frontend",
          status: "NOT_STARTED",
          reason: "PREVIOUS_PHASE_NOT_VERIFIED",
          base_sha: null,
          candidate_sha: null,
          context_pack_bytes: 0,
          context_pack_sha256: null,
          provider_invocations: 0,
          result: null,
        },
      ],
    }

    const timeline = phaseTimeline(events, finalResult)

    expect(timeline.phases).toHaveLength(2)

    // Phase 1: failed
    expect(timeline.phases[0].status).toBe("failed")

    // Phase 2: not_started (dictated by result.phases, never appeared as running nor verified!)
    expect(timeline.phases[1].status).toBe("not_started")
    expect(timeline.phases[1].status).not.toBe("waiting")
    expect(timeline.phases[1].status).not.toBe("running")
    expect(timeline.phases[1].status).not.toBe("verified")
    expect(timeline.phases[1].reason).toBe("PREVIOUS_PHASE_NOT_VERIFIED")

    expect(timeline.used).toBe(4)
    expect(timeline.budget).toBe(12)
    expect(timeline.planSha).toBe("abc123plan")
  })

  it("Point 2: cuenta invocaciones por provider_started con una fase en curso de 3 invocaciones", () => {
    const events: RunEvent[] = [
      planCreatedEvent,
      phase1StartedEvent, // max: 5
      {
        id: 10,
        type: "provider_started",
        agent: "codex",
        role: "implementer",
        phase: "backend",
      },
      {
        id: 11,
        type: "provider_started",
        agent: "codex",
        role: "implementer",
        phase: "backend",
      },
      {
        id: 12,
        type: "phase_completed",
        phase_id: "backend",
        status: "VERIFIED",
        provider_invocations: 2,
      },
      {
        id: 13,
        type: "phase_started",
        phase_id: "frontend",
        title: "Frontend UI",
        depends_on: ["backend"],
        max_provider_invocations: 5,
        invocations_before: 2,
      },
      // 3 provider_started during running phase 2
      {
        id: 14,
        type: "provider_started",
        agent: "codex",
        role: "implementer",
        phase: "frontend",
      },
      {
        id: 15,
        type: "provider_started",
        agent: "claude",
        role: "auditor",
        phase: "frontend",
      },
      {
        id: 16,
        type: "provider_started",
        agent: "codex",
        role: "implementer",
        phase: "frontend",
      },
    ]

    const timeline = phaseTimeline(events)

    // Running phase (frontend) has 3 invocations used
    expect(timeline.phases[1].status).toBe("running")
    expect(timeline.phases[1].invocations.used).toBe(3)
    expect(timeline.phases[1].invocations.max).toBe(5)

    // Verified phase 1 has 2 invocations
    expect(timeline.phases[0].invocations.used).toBe(2)

    // Total used across the active execution is 5
    expect(timeline.used).toBe(5)
  })

  it("Point 7: result.phases que contradice a los eventos gana al terminar (evento VERIFIED -> resultado FAILED y contexto solo en resultado)", () => {
    const events: RunEvent[] = [
      planCreatedEvent,
      phase1StartedEvent,
      {
        id: 10,
        type: "provider_started",
        agent: "codex",
        role: "implementer",
        phase: "backend",
      },
      {
        id: 11,
        type: "phase_completed",
        phase_id: "backend",
        status: "VERIFIED",
        provider_invocations: 1,
        // no context pack in event
      },
      {
        id: 12,
        type: "run_finished",
        status: "FAILED",
      },
    ]

    // Result explicitly contradicts event: status is FAILED and context was provided in result
    const contradictoryResult = {
      verified: false,
      mission_status: "FAILED",
      phases: [
        {
          phase_id: "backend",
          status: "FAILED",
          reason: "OBJECTIVE_UNVERIFIED",
          context_pack_bytes: 2048,
          context_pack_sha256: "deadbeef0000111122223333444455556666777788889999aaaabbbbccccdddd",
          provider_invocations: 3,
        },
        {
          phase_id: "frontend",
          status: "NOT_STARTED",
          reason: "PREVIOUS_PHASE_NOT_VERIFIED",
          context_pack_bytes: 0,
        },
      ],
    }

    const timeline = phaseTimeline(events, contradictoryResult)

    // result.phases must command over completedEvent!
    expect(timeline.phases[0].status).toBe("failed")
    expect(timeline.phases[0].reason).toBe("OBJECTIVE_UNVERIFIED")
    expect(timeline.phases[0].contextBytes).toBe(2048)
    expect(timeline.phases[0].contextSha).toBe("deadbeef0000111122223333444455556666777788889999aaaabbbbccccdddd")
    expect(timeline.phases[0].invocations.used).toBe(3)
  })

  it("Point 4: mientras el contexto no se conozca contextBytes es null (nunca 0)", () => {
    // During active running phase, context is unknown
    const timelineRunning = phaseTimeline([planCreatedEvent, phase1StartedEvent])
    expect(timelineRunning.phases[0].contextBytes).toBeNull()
    expect(timelineRunning.phases[1].contextBytes).toBeNull()

    // When phase_completed arrives with context_pack_bytes
    const completedWithContext: RunEvent = {
      id: 20,
      type: "phase_completed",
      phase_id: "backend",
      status: "VERIFIED",
      context_pack_bytes: 1536,
      context_pack_sha256: "1234567890abcdef",
    }
    const timelineCompleted = phaseTimeline([planCreatedEvent, phase1StartedEvent, completedWithContext])
    expect(timelineCompleted.phases[0].contextBytes).toBe(1536)
    expect(timelineCompleted.phases[0].contextSha).toBe("1234567890abcdef")
  })

})
