import React from "react"
import {
  Activity,
  Clock,
  OctagonX,
  RefreshCw,
  Terminal,
} from "lucide-react"
import { OPERATION_STATE_CONFIG, formatDuration, formatTimestamp } from "./constants"
import type { ExecutionOverviewData } from "./types"
import { StatusBadge } from "./ui/StatusBadge"

export interface ExecutionOverviewProps {
  data: ExecutionOverviewData
  onCancelExecution?: (executionId: string) => void
  onRetryExecution?: (executionId: string) => void
  onViewWorktree?: () => void
  className?: string
}

export const ExecutionOverview: React.FC<ExecutionOverviewProps> = ({
  data,
  onCancelExecution,
  onRetryExecution,
  onViewWorktree,
  className = "",
}) => {
  const stateCfg = OPERATION_STATE_CONFIG[data.status]
  const canCancel = !stateCfg?.isTerminal && data.status !== "AWAITING_APPROVAL"
  const canRetry = data.status === "BLOCKED_RECOVERY" || data.status === "FAILED"

  return (
    <section
      aria-label="Execution Overview"
      className={`rounded-lg border border-[#252834] bg-[#12141c] text-[#f0f3f8] overflow-hidden shadow-lg ${className}`}
    >
      {/* Top simulated warning indicator if demo */}
      {data.is_simulated && (
        <div
          role="note"
          className="flex items-center justify-between border-b border-amber-500/30 bg-amber-500/10 px-4 py-1.5 text-xs text-amber-300 font-mono"
        >
          <div className="flex items-center gap-2">
            <span className="rounded bg-amber-500/20 px-1.5 py-0.5 text-[0.68rem] font-bold uppercase tracking-wider">
              SIMULATED / DEMO
            </span>
            <span>SIMULATED EXECUTION — NO REAL CODEX INVOCATION. Provider invocations: 0.</span>
          </div>
          <span className="text-[0.68rem] text-amber-400/80">NOT A PROVIDER RECEIPT</span>
        </div>
      )}

      {/* Main Header / Status Bar */}
      <div className="border-b border-[#232733] bg-[#151822] p-4">
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div className="space-y-1">
            <div className="flex items-center gap-3">
              <span className="text-xs font-mono text-[#8c94a4] uppercase tracking-wider">
                ORCHESTOR M0 OPERATIONAL CONSOLE
              </span>
              <span className="text-[#3c4252]">•</span>
              <span className="text-xs font-mono text-[#b5bcc9]">{data.project_label}</span>
            </div>

            <div className="flex flex-wrap items-center gap-3">
              <h2 className="text-xl font-bold font-sans tracking-tight text-[#f0f3f8]">
                {data.active_phase}
              </h2>
              <StatusBadge status={data.status} size="md" />
              {data.active_task_id && (
                <span className="rounded border border-blue-500/30 bg-blue-500/10 px-2 py-0.5 font-mono text-xs text-blue-300">
                  Task: {data.active_task_id}
                </span>
              )}
            </div>
          </div>

          {/* Action triggers */}
          <div className="flex items-center gap-2">
            {onViewWorktree && (
              <button
                type="button"
                onClick={onViewWorktree}
                className="inline-flex items-center gap-1.5 rounded border border-[#2b3040] bg-[#1c202c] px-3 py-1.5 text-xs font-mono text-[#c6ccd8] hover:bg-[#252b3b] hover:text-[#f0f3f8] transition-colors focus-visible:outline-2 focus-visible:outline-blue-500"
              >
                <Terminal className="size-3.5 text-[#8c94a4]" />
                <span>Worktree</span>
              </button>
            )}

            {canRetry && onRetryExecution && (
              <button
                type="button"
                onClick={() => onRetryExecution(data.execution_id)}
                className="inline-flex items-center gap-1.5 rounded border border-blue-500/40 bg-blue-600/20 px-3 py-1.5 text-xs font-mono font-medium text-blue-300 hover:bg-blue-600/30 transition-colors focus-visible:outline-2 focus-visible:outline-blue-500"
              >
                <RefreshCw className="size-3.5" />
                <span>Retry Run</span>
              </button>
            )}

            {canCancel && onCancelExecution && (
              <button
                type="button"
                onClick={() => onCancelExecution(data.execution_id)}
                className="inline-flex items-center gap-1.5 rounded border border-rose-500/40 bg-rose-600/15 px-3 py-1.5 text-xs font-mono font-medium text-rose-300 hover:bg-rose-600/25 transition-colors focus-visible:outline-2 focus-visible:outline-rose-500"
              >
                <OctagonX className="size-3.5" />
                <span>Abort Run</span>
              </button>
            )}
          </div>
        </div>
      </div>

      {/* Grid of Key Metadata */}
      <div className="grid grid-cols-2 divide-x divide-y divide-[#232733] sm:grid-cols-3 lg:grid-cols-6 border-b border-[#232733] bg-[#101219]">
        <div className="p-3">
          <div className="text-[0.68rem] font-mono uppercase text-[#7e8798]">Execution ID</div>
          <div className="mt-1 font-mono text-xs font-semibold text-[#f0f3f8] truncate" title={data.execution_id}>
            {data.execution_id}
          </div>
        </div>

        <div className="p-3">
          <div className="text-[0.68rem] font-mono uppercase text-[#7e8798]">Attempt Counter</div>
          <div className="mt-1 font-mono text-xs font-semibold text-[#f0f3f8]">
            Attempt {data.attempt} / {data.max_attempts}
            {data.attempt > 1 && (
              <span className="ml-1.5 text-[0.68rem] text-amber-400 font-normal">
                (fix #{data.attempt - 1})
              </span>
            )}
          </div>
        </div>

        <div className="p-3">
          <div className="text-[0.68rem] font-mono uppercase text-[#7e8798]">Duration Elapsed</div>
          <div className="mt-1 flex items-center gap-1 font-mono text-xs font-semibold text-[#f0f3f8]">
            <Clock className="size-3 text-[#7e8798]" />
            <span>{formatDuration(data.elapsed_ms)}</span>
          </div>
        </div>

        <div className="p-3">
          <div className="text-[0.68rem] font-mono uppercase text-[#7e8798]">Worker Agent</div>
          <div className="mt-1 font-mono text-xs font-semibold text-emerald-400 truncate">
            {data.worker.agent_id}
            <span className="ml-1 text-[0.68rem] text-[#7e8798] font-normal">
              ({data.worker.provider})
            </span>
          </div>
        </div>

        <div className="p-3">
          <div className="text-[0.68rem] font-mono uppercase text-[#7e8798]">Auditor Agent</div>
          <div className="mt-1 font-mono text-xs font-semibold text-purple-400 truncate">
            {data.auditor ? (
              <>
                {data.auditor.agent_id}
                <span className="ml-1 text-[0.68rem] text-[#7e8798] font-normal">
                  ({data.auditor.provider})
                </span>
              </>
            ) : (
              <span className="text-[#606775] italic">Not Assigned</span>
            )}
          </div>
        </div>

        <div className="p-3">
          <div className="text-[0.68rem] font-mono uppercase text-[#7e8798]">Last Updated</div>
          <div className="mt-1 font-mono text-xs text-[#a3abb8]">
            {formatTimestamp(data.updated_at)}
          </div>
        </div>
      </div>

      {/* State narrative bar */}
      <div className="flex items-center justify-between gap-3 px-4 py-2 bg-[#0e1017] text-xs font-mono text-[#8c94a4]">
        <div className="flex items-center gap-2 truncate">
          <Activity className="size-3.5 text-[#5e6677] shrink-0" />
          <span className="truncate">{stateCfg.description}</span>
        </div>
        <div className="shrink-0 text-[0.7rem] text-[#616878]">
          Session: <span className="text-[#b5bcc9]">{data.session_id}</span>
        </div>
      </div>
    </section>
  )
}
