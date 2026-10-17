import React from "react"
import { createRoot } from "react-dom/client"
import "../src/index.css"
import { M0ObservabilityDashboard } from "../src/components/m0-observability"

function PreviewApp() {
  return (
    <div className="min-h-screen bg-[#0d0f14] text-[#f0f3f8]">
      <M0ObservabilityDashboard
        interactiveStateSelector={true}
        initialState="RUNNING"
        onCancelExecution={(id) => {
          console.log("[M0 Console Event] Abort execution triggered:", id)
          alert(`Execution aborted: ${id}`)
        }}
        onRetryExecution={(id) => {
          console.log("[M0 Console Event] Retry execution triggered:", id)
          alert(`Execution retried: ${id}`)
        }}
        onApprovePlan={(payload) => {
          console.log("[M0 Console Event] Operator approved plan:", payload)
          alert(`Plan sealed with phrase: ${payload.phrase}`)
        }}
        onRejectPlan={(rationale) => {
          console.log("[M0 Console Event] Operator rejected plan:", rationale)
          alert(`Plan rejected: ${rationale}`)
        }}
        onExecuteRecovery={(action) => {
          console.log("[M0 Console Event] Recovery action executed:", action)
          alert(`Recovery initiated: ${action}`)
        }}
        onRequestDryRun={() => {
          console.log("[M0 Console Event] Merge dry run requested")
          alert("Merge dry-run simulation: Clean fast-forward merge without conflict.")
        }}
        onConfirmMerge={() => {
          console.log("[M0 Console Event] Supervisor merge confirmed")
          alert("Integration executed by Supervisor to target branch.")
        }}
      />
    </div>
  )
}

const container = document.getElementById("m0-preview-root")
if (container) {
  const root = createRoot(container)
  root.render(
    <React.StrictMode>
      <PreviewApp />
    </React.StrictMode>,
  )
}
