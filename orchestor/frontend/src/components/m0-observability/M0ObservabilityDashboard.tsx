import React, { useState } from "react"
import {
  Activity,
  FileDiff,
  Layers,
  ShieldCheck,
} from "lucide-react"
import { AgentIdentityCard } from "./AgentIdentityCard"
import { ChangedFilesScope } from "./ChangedFilesScope"
import { ErrorsBlockedState } from "./ErrorsBlockedState"
import { ExecutionOverview } from "./ExecutionOverview"
import { HumanApprovalGate } from "./HumanApprovalGate"
import { IntegrationReadinessView } from "./IntegrationReadiness"
import { LiveEventTimeline } from "./LiveEventTimeline"
import { ResourceBudgetMonitor } from "./ResourceBudgetMonitor"
import { TaskProgressBoard } from "./TaskProgressBoard"
import { VerificationResults } from "./VerificationResults"
import type {
  AgentIdentity,
  AuditReport,
  BlockedErrorInfo,
  BudgetUsage,
  ExecutionOverviewData,
  GateCheck,
  HumanApprovalState,
  IntegrationReadiness,
  M0OperationState,
  ScopeReport,
  TaskNode,
  TimelineEvent,
} from "./types"

export interface M0ObservabilityDashboardProps {
  execution?: ExecutionOverviewData
  worker?: AgentIdentity
  auditor?: AgentIdentity | null
  events?: TimelineEvent[]
  tasks?: TaskNode[]
  gates?: GateCheck[]
  auditReport?: AuditReport | null
  scopeReport?: ScopeReport
  budget?: BudgetUsage
  errorInfo?: BlockedErrorInfo | null
  approvalState?: HumanApprovalState
  integrationReadiness?: IntegrationReadiness
  // Callbacks
  onCancelExecution?: (id: string) => void
  onRetryExecution?: (id: string) => void
  onApprovePlan?: (payload: { phrase?: string; operatorCode?: string; rationale?: string }) => void
  onRejectPlan?: (rationale: string) => void
  onExecuteRecovery?: (action: string) => void
  onRequestDryRun?: () => void
  onConfirmMerge?: () => void
  onSelectTask?: (task: TaskNode) => void
  onSelectEvent?: (event: TimelineEvent) => void
  // Interactive testing options
  interactiveStateSelector?: boolean
  initialState?: M0OperationState
  className?: string
}

const ALL_M0_STATES: M0OperationState[] = [
  "AWAITING_APPROVAL",
  "APPROVED",
  "WORKTREE_READY",
  "RUNNING",
  "AUDITING",
  "AWAITING_INTEGRATION_APPROVAL",
  "BLOCKED_RECOVERY",
  "FAILED",
  "CANCELLED",
]

export const M0ObservabilityDashboard: React.FC<M0ObservabilityDashboardProps> = ({
  execution,
  worker,
  auditor = null,
  events = [],
  tasks = [],
  gates = [],
  auditReport = null,
  scopeReport,
  budget,
  errorInfo,
  approvalState,
  integrationReadiness,
  onCancelExecution,
  onRetryExecution,
  onApprovePlan,
  onRejectPlan,
  onExecuteRecovery,
  onRequestDryRun,
  onConfirmMerge,
  onSelectTask,
  onSelectEvent,
  interactiveStateSelector = false,
  initialState = "RUNNING",
  className = "",
}) => {
  const [selectedSimulatedState, setSelectedSimulatedState] = useState<M0OperationState>(execution?.status ?? initialState)
  const [activeTab, setActiveTab] = useState<"overview" | "timeline" | "scope" | "audit">("overview")

  // If using simulation state switcher
  if (!execution || !worker || !scopeReport || !budget || !approvalState || !integrationReadiness) return null
  const effectiveExecution = execution
  const effectiveErrorInfo = errorInfo ?? null
  const effectiveApproval = approvalState
  const effectiveReadiness = integrationReadiness

  return (
    <div
      className={`min-h-screen bg-[#0d0f14] text-[#f0f3f8] font-sans antialiased selection:bg-blue-600 selection:text-white p-3 sm:p-5 lg:p-6 space-y-4 ${className}`}
    >
      {/* State Switcher Bar for Developer Inspection */}
      {interactiveStateSelector && (
        <aside
          aria-label="Simulation state switcher"
          className="rounded-lg border border-[#252834] bg-[#141720] p-3 text-xs font-mono"
        >
          <div className="flex flex-wrap items-center justify-between gap-3 mb-2">
            <div className="flex items-center gap-2 text-[#8c94a4]">
              <Activity className="size-3.5 text-blue-400" />
              <span className="font-semibold text-[#f0f3f8] uppercase tracking-wider text-[0.7rem]">
                Operator State Previewer
              </span>
              <span className="text-[#3c4252]">•</span>
              <span className="text-[0.68rem] text-amber-300">
                Interactive preview mode for all 9 M0 operation states
              </span>
            </div>
            <span className="text-[0.68rem] text-[#6b7280]">
              Authority: Phase Engine State Machine
            </span>
          </div>

          <div className="flex flex-wrap gap-1.5">
            {ALL_M0_STATES.map((st) => (
              <button
                key={st}
                type="button"
                onClick={() => setSelectedSimulatedState(st)}
                className={`rounded border px-2 py-1 text-[0.68rem] font-medium transition-colors ${
                  selectedSimulatedState === st
                    ? "border-blue-500 bg-blue-500/20 text-blue-200 font-bold"
                    : "border-[#252834] bg-[#1a1d26] text-[#8c94a4] hover:border-[#383e52] hover:text-[#d6d9e0]"
                }`}
              >
                {st}
              </button>
            ))}
          </div>
        </aside>
      )}

      {/* 1. Execution Overview (Primary Status & Metadata) */}
      <ExecutionOverview
        data={effectiveExecution}
        onCancelExecution={onCancelExecution}
        onRetryExecution={onRetryExecution}
      />

      {/* Navigation tabs for high-density navigation */}
      <nav aria-label="Console Views" className="flex items-center border-b border-[#20232e] bg-[#12141c] rounded-t-lg px-3 font-mono text-xs">
        <button
          type="button"
          onClick={() => setActiveTab("overview")}
          className={`flex items-center gap-2 border-b-2 py-2.5 px-3 transition-colors ${
            activeTab === "overview"
              ? "border-blue-500 text-blue-300 font-bold"
              : "border-transparent text-[#7a8292] hover:text-[#d6d9e0]"
          }`}
        >
          <Layers className="size-3.5" />
          <span>Operational Overview</span>
        </button>

        <button
          type="button"
          onClick={() => setActiveTab("timeline")}
          className={`flex items-center gap-2 border-b-2 py-2.5 px-3 transition-colors ${
            activeTab === "timeline"
              ? "border-blue-500 text-blue-300 font-bold"
              : "border-transparent text-[#7a8292] hover:text-[#d6d9e0]"
          }`}
        >
          <Activity className="size-3.5" />
          <span>Event Stream ({events.length})</span>
        </button>

        <button
          type="button"
          onClick={() => setActiveTab("scope")}
          className={`flex items-center gap-2 border-b-2 py-2.5 px-3 transition-colors ${
            activeTab === "scope"
              ? "border-blue-500 text-blue-300 font-bold"
              : "border-transparent text-[#7a8292] hover:text-[#d6d9e0]"
          }`}
        >
          <FileDiff className="size-3.5" />
          <span>Scope & Worktree ({scopeReport.files.length})</span>
        </button>

        <button
          type="button"
          onClick={() => setActiveTab("audit")}
          className={`flex items-center gap-2 border-b-2 py-2.5 px-3 transition-colors ${
            activeTab === "audit"
              ? "border-purple-500 text-purple-300 font-bold"
              : "border-transparent text-[#7a8292] hover:text-[#d6d9e0]"
          }`}
        >
          <ShieldCheck className="size-3.5" />
          <span>Gates & Audit Results</span>
        </button>
      </nav>

      {/* Main Multi-Column Content Area */}
      {activeTab === "overview" && (
        <div className="grid grid-cols-1 lg:grid-cols-12 gap-4">
          {/* Left Column (8 cols): Primary Flow */}
          <div className="lg:col-span-8 space-y-4">
            {/* 4. Task Progress & DAG Wave Pipeline */}
            <TaskProgressBoard
              tasks={tasks}
              onSelectTask={onSelectTask}
            />

            {/* 5. Verification Results (Deterministic Gates + Audit) */}
            <VerificationResults
              gates={gates}
              auditReport={auditReport}
            />

            {/* 3. Compact Live Event Timeline */}
            <LiveEventTimeline
              events={events}
              onSelectEvent={onSelectEvent}
              maxHeight="18rem"
            />
          </div>

          {/* Right Column (4 cols): Telemetry, Controls & Gates */}
          <div className="lg:col-span-4 space-y-4">
            {/* 8. Errors & Blocked States (renders alert when blocked) */}
            <ErrorsBlockedState
              errorInfo={effectiveErrorInfo}
              onExecuteRecovery={onExecuteRecovery}
            />

            {/* 9. Human Approval Gate */}
            <HumanApprovalGate
              approvalState={effectiveApproval}
              onApprove={onApprovePlan}
              onReject={onRejectPlan}
            />

            {/* 10. Integration Readiness Gate */}
            <IntegrationReadinessView
              readiness={effectiveReadiness}
              onRequestDryRun={onRequestDryRun}
              onConfirmMerge={onConfirmMerge}
            />

            {/* 7. Execution Duration & Resource Budget Monitor */}
            <ResourceBudgetMonitor budget={budget} />

            {/* 2. Agent Identity and Status Cards */}
            <div className="space-y-3">
              <AgentIdentityCard
                agent={worker}
                isAuditor={false}
                pairedAgentId={auditor?.agent_id}
              />

              {auditor && (
                <AgentIdentityCard
                  agent={auditor}
                  isAuditor={true}
                  pairedAgentId={worker.agent_id}
                />
              )}
            </div>
          </div>
        </div>
      )}

      {/* Secondary Tab: Full Event Stream */}
      {activeTab === "timeline" && (
        <div className="space-y-4">
          <LiveEventTimeline
            events={events}
            onSelectEvent={onSelectEvent}
            maxHeight="42rem"
          />
        </div>
      )}

      {/* Secondary Tab: Scope & Worktree */}
      {activeTab === "scope" && (
        <div className="space-y-4">
          <ChangedFilesScope report={scopeReport} />
        </div>
      )}

      {/* Secondary Tab: Gates & Audit Results */}
      {activeTab === "audit" && (
        <div className="space-y-4">
          <VerificationResults
            gates={gates}
            auditReport={auditReport}
            activeTab="audit"
          />
        </div>
      )}

      {/* Footer System Status Bar */}
      <footer className="flex flex-wrap items-center justify-between gap-3 border-t border-[#1d202a] pt-3 text-[0.7rem] font-mono text-[#5b6375]">
        <div className="flex items-center gap-2">
          <span>ORCHESTOR v0.5.0-b3</span>
          <span>•</span>
          <span>Phase M0 Live Operations Telemetry</span>
          <span>•</span>
          {/* A real run never shows fixture wording: its provenance is the runtime and its count is the runner's own. */}
          {effectiveExecution.is_simulated ? (
            <span className="text-[#8c94a4]" data-testid="dashboard-provenance">Zero Real Invocations In Fixture Mode</span>
          ) : (
            <span className="text-[#8c94a4]" data-testid="dashboard-provenance">Provenance RUNTIME · {budget.provider_invocations} real provider invocation{budget.provider_invocations === 1 ? "" : "s"}</span>
          )}
        </div>
        <div>
          {effectiveExecution.is_simulated ? <span>Local Engine Checkpoint: 399378b2</span> : <span>Execution {effectiveExecution.execution_id}</span>}
        </div>
      </footer>
    </div>
  )
}
