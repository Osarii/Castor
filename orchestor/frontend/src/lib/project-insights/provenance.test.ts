import { describe, expect, test } from "vitest"
import provenance from "./PROVENANCE.json"
import agentHistory from "./agent-history.js?raw"
import runTimeline from "./run-timeline.js?raw"
import runPhases from "./run-phases.js?raw"
import runMarkdown from "./run-markdown.js?raw"
import missionControlEvents from "./mission-control-events.js?raw"
import runInsights from "./run-insights.js?raw"

const sources: Record<string, string> = { "agent-history.js": agentHistory, "run-timeline.js": runTimeline, "run-phases.js": runPhases, "run-markdown.js": runMarkdown, "mission-control-events.js": missionControlEvents, "run-insights.js": runInsights }
const sha256 = async (text: string) => [...new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text)))].map(byte => byte.toString(16).padStart(2, "0")).join("")

describe("vendored project modules", () => {
  test("every copy is byte-identical to the project commit recorded in PROVENANCE.json", async () => {
    expect(provenance.files.map(file => file.file).sort()).toEqual(Object.keys(sources).sort())
    for (const file of provenance.files) expect(await sha256(sources[file.file]), file.file).toBe(file.sha256)
    expect(provenance.source_commit).toMatch(/^[0-9a-f]{40}$/)
  })
})
