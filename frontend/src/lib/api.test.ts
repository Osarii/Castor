import { describe, expect, it } from "vitest"
import { api, ApiFailure } from "@/lib/api"
import { mockApi } from "@/test/api-mock"

describe("api client", () => {
  it("sends JSON with the CSRF header on mutations", async () => {
    const { calls } = mockApi({ "POST /api/pair": () => ({ body: { paired: true } }) })
    await api.pair("ABCD-EFGH")
    const call = calls.find((c) => c.url === "/api/pair")!
    const headers = new Headers(call.init?.headers)
    expect(headers.get("Content-Type")).toBe("application/json")
    expect(headers.get("X-Orchestor-CSRF")).toBe("csrf-token")
    expect(call.init?.body).toBe(JSON.stringify({ code: "ABCD-EFGH" }))
  })

  it("re-bootstraps once when a restarted server rejects the CSRF token", async () => {
    let attempts = 0
    const { calls } = mockApi({
      "POST /api/sessions/open": () =>
        ++attempts === 1 ? { status: 403, body: { error: { code: "CSRF_REJECTED", message: "x" } } } : { status: 201, body: { outcome: "CREATED" } },
    })
    await expect(api.openSession()).resolves.toMatchObject({ outcome: "CREATED" })
    expect(calls.filter((c) => c.url === "/api/bootstrap")).toHaveLength(2)
  })

  it("maps network failures and proxy 502 pages to an unreachable error", async () => {
    mockApi({ "GET /api/health": () => "network-error" })
    await expect(api.health()).rejects.toMatchObject({ kind: "unreachable", code: "API_UNREACHABLE" })
    mockApi({ "GET /api/health": () => ({ status: 502, body: null }) })
    const error = await api.health().catch((e: unknown) => e)
    expect(error).toBeInstanceOf(ApiFailure)
    expect((error as ApiFailure).kind).toBe("unreachable")
  })

  it("keeps backend error codes for refusals", async () => {
    mockApi({ "POST /api/projects/demo/next": () => ({ status: 403, body: { error: { code: "PAIRING_REQUIRED", message: "Código" } } }) })
    await expect(api.next("demo", "s")).rejects.toMatchObject({ kind: "http", code: "PAIRING_REQUIRED", status: 403 })
  })
})
