import { describe, expect, it } from "vitest"
import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { MemoryRouter, Route, Routes, useLocation, useParams } from "react-router"
import OrchestorSessionCard from "@/components/ui/orchestor-session-card"
import { useOpenSession, useOverview } from "@/lib/hooks"
import { DETAIL, OVERVIEW, SESSION_ID, mockApi } from "@/test/api-mock"

function Launcher() {
  const { state: overview } = useOverview()
  const { state, open } = useOpenSession()
  return <OrchestorSessionCard overview={overview} openState={state} onOpen={open} />
}
function SessionProbe() {
  const { sessionId } = useParams()
  const location = useLocation()
  return <p>session:{sessionId}:{(location.state as { outcome?: string } | null)?.outcome}</p>
}
const renderLauncher = () =>
  render(
    <MemoryRouter initialEntries={["/"]}>
      <Routes>
        <Route path="/" element={<Launcher />} />
        <Route path="/sessions/:sessionId" element={<SessionProbe />} />
      </Routes>
    </MemoryRouter>,
  )

const openRoutes = (outcome: "CREATED" | "RECOVERED") => ({
  "GET /api/overview": () => ({ body: OVERVIEW }),
  "GET /api/health": () => ({ body: { status: "OK", engine_checkpoint: "x", provider_invocations: 0 } }),
  "POST /api/sessions/open": () => ({ status: outcome === "CREATED" ? 201 : 200, body: { outcome, session: DETAIL.session, grants: [], provider_invocations: 0 } }),
})

describe("OrchestorSessionCard", () => {
  it("shows exactly ORCHESTOR, Claude Code and Codex CLI, with no remote images or placeholder links", async () => {
    mockApi(openRoutes("CREATED"))
    const { container } = renderLauncher()
    expect(screen.getAllByText("ORCHESTOR")).toHaveLength(1)
    expect(screen.getAllByText("Claude Code").length).toBeGreaterThanOrEqual(1)
    expect(screen.getAllByText("Codex CLI").length).toBeGreaterThanOrEqual(1)
    expect(container.querySelectorAll("figure figcaption")).toHaveLength(3)
    expect(container.querySelector("img")).toBeNull()
    expect(container.querySelector("a")).toBeNull()
    expect(container.textContent).not.toMatch(/Figma|Tailwind|shadcn|Motion|Learn more|Seamless Integrations/)
    expect(await screen.findAllByText("ISOLATION_UNAVAILABLE")).toHaveLength(2)
    expect(screen.getAllByText("CLI sin comprobar en esta ejecución")).toHaveLength(2)
  })

  it("opens the session with a real backend call and navigates to /sessions/:id", async () => {
    const { calls } = mockApi(openRoutes("CREATED"))
    renderLauncher()
    await userEvent.click(screen.getByRole("button", { name: /Abrir sesión de orquestación/ }))
    expect(await screen.findByText(`session:${SESSION_ID}:CREATED`)).toBeInTheDocument()
    const open = calls.find((c) => c.method === "POST" && c.url === "/api/sessions/open")!
    expect(new Headers(open.init?.headers).get("X-Orchestor-CSRF")).toBe("csrf-token")
    expect(calls.map((c) => `${c.method} ${c.url}`)).toEqual(expect.arrayContaining(["GET /api/health", "POST /api/sessions/open"]))
  })

  it("is activated from the keyboard and reports a recovered session", async () => {
    mockApi(openRoutes("RECOVERED"))
    renderLauncher()
    const user = userEvent.setup()
    const button = screen.getByRole("button", { name: /Abrir sesión de orquestación/ })
    button.focus()
    expect(button).toHaveFocus()
    await user.keyboard("{Enter}")
    expect(await screen.findByText(`session:${SESSION_ID}:RECOVERED`)).toBeInTheDocument()
  })

  it("does not navigate or claim a session when the API is down", async () => {
    const { calls } = mockApi({ "GET /api/overview": () => "network-error", "GET /api/health": () => "network-error" })
    renderLauncher()
    expect(await screen.findByText(/el servidor local no responde/)).toBeInTheDocument()
    await userEvent.click(screen.getByRole("button", { name: /Abrir sesión de orquestación/ }))
    const alert = await screen.findByRole("alert")
    expect(alert).toHaveTextContent("No se abrió ninguna sesión")
    expect(alert).toHaveTextContent("npm run api")
    expect(screen.queryByText(/^session:/)).toBeNull()
    expect(calls.some((c) => c.url === "/api/sessions/open")).toBe(false)
    expect(screen.getByRole("button", { name: /Abrir sesión de orquestación/ })).toBeEnabled()
  })

  it("surfaces a backend refusal with its code", async () => {
    mockApi({
      ...openRoutes("CREATED"),
      "POST /api/sessions/open": () => ({ status: 403, body: { error: { code: "ORIGIN_REQUIRED", message: "Las mutaciones exigen un origen permitido." } } }),
    })
    renderLauncher()
    await userEvent.click(screen.getByRole("button", { name: /Abrir sesión de orquestación/ }))
    expect(await screen.findByRole("alert")).toHaveTextContent("ORIGIN_REQUIRED")
  })
})
