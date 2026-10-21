import { vi } from "vitest"
import { resetApiClientForTests, type Overview, type Provider, type SessionDetail } from "@/lib/api"

export const PROVIDERS: Provider[] = [
  { name: "claude", label: "Claude Code", command: "claude", cli: { status: "NOT_CHECKED" }, account_auth: "NOT_VERIFIED", inference: { status: "BLOCKED", code: "ISOLATION_UNAVAILABLE", evidence: "sandbox-exec unavailable" } },
  { name: "codex", label: "Codex CLI", command: "codex", cli: { status: "NOT_CHECKED" }, account_auth: "NOT_VERIFIED", inference: { status: "BLOCKED", code: "ISOLATION_UNAVAILABLE", evidence: "sandbox-exec unavailable" } },
]
export const OVERVIEW: Overview = {
  isolation: { status: "UNAVAILABLE", code: "ISOLATION_UNAVAILABLE", evidence: "sandbox-exec unavailable" },
  providers: PROVIDERS,
  projects: [],
  registry_error: null,
  sessions: { count: 0, latest_id: null },
}
export const SESSION_ID = "0b0674d9-2073-4f26-b8d9-395c764982e9"
export const DETAIL: SessionDetail = {
  session: { id: SESSION_ID, created_at: "2026-10-14T00:00:00.000Z", last_opened_at: "2026-10-14T00:00:00.000Z", project_id: null, status: "OPEN", grants: [] },
  messages: [],
  objectives: [],
  events: [{ seq: 1, kind: "SESSION_CREATED", payload: { grants: [] }, created_at: "2026-10-14T00:00:00.000Z" }],
  project: null,
}

type Route = (init: RequestInit | undefined, url: string) => { status?: number; body: unknown } | "network-error"

/** Routes fetch by "METHOD /path" and records every call. */
export function mockApi(routes: Record<string, Route>) {
  resetApiClientForTests()
  const calls: { method: string; url: string; init?: RequestInit }[] = []
  const fetchMock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
    const url = String(input)
    const method = init?.method ?? "GET"
    calls.push({ method, url, init })
    const route = routes[`${method} ${url}`] ?? (url === "/api/bootstrap" ? () => ({ body: { csrf: "csrf-token", paired: false } }) : url === "/api/mission/readiness" ? () => ({ body: { enabled: false, implementers: [], codex_home_isolated: false, single_enabled: true, single_codex_home_isolated: true, implementer_containment: { codex: "PROFILE_CANARY", claude: "PROFILE_CANARY" }, implementer_network: { codex: "HTTPS_443_DNS", claude: "DEFAULT" }, engine_generic_isolation: { status: "UNAVAILABLE", code: "ISOLATION_UNAVAILABLE", evidence: "generic launcher unavailable" }, agy_keychain_cli: false, max_repairs: 2, preflight: "DISABLED", gravity_codex_preflight: "NOT_AVAILABLE", s0: null, provider_invocations: 0 } }) : url === "/api/bridge/receipts" ? () => ({ body: { connection: "NO_RECEIPTS", receipts: [] } }) : method === "GET" && /\/api\/sessions\/[^/]+\/drafts$/.test(url) ? () => ({ body: { drafts: [] } }) : undefined)
    if (!route) return new Response(JSON.stringify({ error: { code: "NOT_FOUND", message: "nope" } }), { status: 404 })
    const result = route(init, url)
    if (result === "network-error") throw new TypeError("Failed to fetch")
    return new Response(JSON.stringify(result.body), { status: result.status ?? 200, headers: { "Content-Type": "application/json" } })
  })
  vi.stubGlobal("fetch", fetchMock)
  return { calls, fetchMock }
}
