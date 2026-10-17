import { lazy, Suspense } from "react"
import { Route, Routes } from "react-router"
import LandingPage from "@/pages/landing"
import WorkspaceLauncherPage from "@/pages/workspace-launcher"
import WorkspaceEntryPage from "@/pages/workspace-entry"
import ChatWorkspacePage from "@/pages/chat-workspace"
import NotFoundPage from "@/pages/not-found"

// Mission Control (and React Flow) load only after the user opens a session.
const WorkspacePage = lazy(() => import("@/pages/workspace"))

function Loading() {
  return (
    <p role="status" className="p-8 text-ink-soft">
      Cargando Mission Control…
    </p>
  )
}

export default function App() {
  return (
    <Routes>
      <Route path="/" element={<LandingPage />} />
      <Route path="/workspace" element={<WorkspaceEntryPage />} />
      <Route path="/workspace/launcher" element={<WorkspaceLauncherPage />} />
      <Route path="/workspace/chat/:sessionId" element={<ChatWorkspacePage />} />
      <Route
        path="/sessions/:sessionId"
        element={
          <Suspense fallback={<Loading />}>
            <WorkspacePage />
          </Suspense>
        }
      />
      <Route path="*" element={<NotFoundPage />} />
    </Routes>
  )
}
