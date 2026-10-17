import { useEffect, useRef } from "react"
import { Button } from "@/components/ui/button"
import { useOpenSession } from "@/lib/hooks"

export default function WorkspaceEntryPage() {
  const { state, open } = useOpenSession("/workspace/chat", true)
  const started = useRef(false)
  useEffect(() => {
    if (started.current) return
    started.current = true
    void open()
  }, [open])

  return (
    <main className="mx-auto flex min-h-dvh max-w-xl flex-col justify-center gap-4 px-4">
      <h1 className="type-title text-3xl">ORCHESTOR · Chat</h1>
      {state.status === "opening" || state.status === "idle" ? <p role="status">Abriendo el chat local…</p> : null}
      {state.status === "error" ? <>
        <p role="alert">{state.error.message} ({state.error.code})</p>
        <Button onClick={open}>Reintentar</Button>
      </> : null}
    </main>
  )
}
