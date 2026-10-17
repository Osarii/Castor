import { useCallback, useEffect, useState } from "react"
import { useNavigate } from "react-router"
import { api, ApiFailure, type Overview } from "@/lib/api"

export type Loadable<T> = { status: "loading" } | { status: "ready"; data: T } | { status: "error"; error: ApiFailure }

const asFailure = (error: unknown) =>
  error instanceof ApiFailure ? error : new ApiFailure("http", "ORCH_M05B3_UNEXPECTED", "Respuesta inesperada del servidor local.")

export function useOverview() {
  const [state, setState] = useState<Loadable<Overview>>({ status: "loading" })
  const [nonce, setNonce] = useState(0)
  useEffect(() => {
    let alive = true
    api
      .overview()
      .then((data) => alive && setState({ status: "ready", data }))
      .catch((error) => alive && setState({ status: "error", error: asFailure(error) }))
    return () => {
      alive = false
    }
  }, [nonce])
  const reload = useCallback(() => {
    setState({ status: "loading" })
    setNonce((n) => n + 1)
  }, [])
  return { state, reload, setState }
}

export type OpenState = { status: "idle" } | { status: "opening" } | { status: "error"; error: ApiFailure }

/**
 * The launcher action: check the API is reachable, create or recover the local
 * session through the backend, then navigate. Opening grants nothing.
 */
export function useOpenSession(destination = "/sessions", replace = false) {
  const navigate = useNavigate()
  const [state, setState] = useState<OpenState>({ status: "idle" })
  const open = useCallback(async () => {
    setState({ status: "opening" })
    // Fetch the Mission Control chunk in parallel with the API calls.
    void import("@/pages/workspace").catch(() => undefined)
    try {
      await api.health()
      const opened = await api.openSession()
      navigate(`${destination}/${opened.session.id}`, { replace, state: { outcome: opened.outcome } })
    } catch (error) {
      setState({ status: "error", error: asFailure(error) })
    }
  }, [destination, navigate, replace])
  return { state, open }
}

export { asFailure }
