import { describe, expect, test } from "vitest"
import { render, screen, within } from "@testing-library/react"
import { RunInsightsPanel } from "./run-insights-panel"

describe("RunInsightsPanel", () => {
  test("shows each closed agent turn with its duration and the per-agent Markdown summary", () => {
    const markdown = "| agent | invoked | completed | failed | last |\n| --- | --- | --- | --- | --- |\n| codex/implementer | 1 | 0 | 1 | failed |"
    render(<RunInsightsPanel insights={{ agents: ["claude/supervisor", "codex/implementer"], markdown, durations: [
      { agent: "claude/supervisor", phase: "planning", state: "completed", ms: 18_400 },
      { agent: "codex/implementer", phase: "implementation", state: "failed", ms: 1_250 },
    ] }} />)
    const rows = within(screen.getByRole("table", { name: "Duración por fase" })).getAllByRole("row").slice(1).map(row => row.textContent)
    expect(rows).toEqual(["claude/supervisorplanningcompleted18.4 s", "codex/implementerimplementationfailed1.3 s"])
    expect(screen.getByTestId("run-markdown").textContent).toBe(markdown)
  })

  test("before any turn closes there are no durations and no summary block", () => {
    render(<RunInsightsPanel insights={{ agents: [], durations: [], markdown: "" }} />)
    expect(screen.getByText("Ningún turno de agente terminado todavía.")).toBeInTheDocument()
    expect(screen.queryByTestId("run-markdown")).toBeNull()
  })
})
