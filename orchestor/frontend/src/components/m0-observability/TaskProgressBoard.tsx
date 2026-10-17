import React from "react"
import {
  CheckCircle2,
  Clock,
  GitBranch,
  GitCommit,
  GitMerge,
  Layers,
  RotateCcw,
  ShieldCheck,
  Terminal,
} from "lucide-react"
import { formatDuration, formatShortSha } from "./constants"
import type { TaskLifecycleStep, TaskNode } from "./types"
import { StatusBadge } from "./ui/StatusBadge"
import { SectionHeader } from "./ui/SectionHeader"

export interface TaskProgressBoardProps {
  tasks: TaskNode[]
  selectedTaskId?: string | null
  onSelectTask?: (task: TaskNode) => void
  className?: string
}

const LIFECYCLE_STEPS: Array<{ key: TaskLifecycleStep; label: string; icon: React.ReactNode }> = [
  { key: "worktree", label: "Worktree", icon: <GitBranch className="size-3" /> },
  { key: "context", label: "Context", icon: <Layers className="size-3" /> },
  { key: "execution", label: "Execute", icon: <Terminal className="size-3" /> },
  { key: "gates", label: "Gates", icon: <CheckCircle2 className="size-3" /> },
  { key: "audit", label: "Audit", icon: <ShieldCheck className="size-3" /> },
  { key: "approval", label: "Integrate", icon: <GitMerge className="size-3" /> },
]

export const TaskProgressBoard: React.FC<TaskProgressBoardProps> = ({
  tasks,
  selectedTaskId,
  onSelectTask,
  className = "",
}) => {
  const completedCount = tasks.filter((t) => t.status === "COMPLETED" || t.status === "APPROVED").length
  const failedCount = tasks.filter((t) => t.status === "FAILED" || t.status === "BLOCKED_RECOVERY").length
  const runningCount = tasks.filter((t) => t.status === "RUNNING" || t.status === "AUDITING").length

  return (
    <section
      aria-label="Task Progress and Dependency Pipeline"
      className={`rounded-lg border border-[#252834] bg-[#12141c] text-[#f0f3f8] overflow-hidden ${className}`}
    >
      <SectionHeader
        icon={<Layers className="size-4" />}
        title="Task Progress & Wave Pipeline"
        subtitle={`${completedCount}/${tasks.length} tasks resolved`}
        badge={
          <div className="flex items-center gap-2 font-mono text-[0.68rem]">
            {runningCount > 0 && (
              <span className="rounded bg-emerald-500/10 px-2 py-0.5 text-emerald-300 border border-emerald-500/20">
                {runningCount} Active
              </span>
            )}
            {failedCount > 0 && (
              <span className="rounded bg-rose-500/10 px-2 py-0.5 text-rose-300 border border-rose-500/20">
                {failedCount} Blocked/Failed
              </span>
            )}
          </div>
        }
      />

      {/* Task List */}
      <div className="divide-y divide-[#1e212b] p-2 space-y-2">
        {tasks.map((task) => {
          const isSelected = selectedTaskId === task.id
          const hasDeps = task.depends_on.length > 0
          const isFixing = task.attempt > 1

          return (
            <div
              key={task.id}
              onClick={() => onSelectTask?.(task)}
              className={`rounded border p-3 font-mono text-xs transition-all cursor-pointer ${
                isSelected
                  ? "border-blue-500/50 bg-[#171b28]"
                  : "border-[#20232e] bg-[#141620] hover:border-[#2f3547] hover:bg-[#181b26]"
              }`}
            >
              {/* Task Header Row */}
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2 min-w-0">
                  <span className="text-[0.8rem] font-bold text-[#f0f3f8]">{task.id}</span>
                  <span className="text-[#3b4150]">·</span>
                  <span className="text-[#b5bcc9] truncate font-sans text-xs">{task.title}</span>
                </div>

                <div className="flex items-center gap-2 shrink-0">
                  {isFixing && (
                    <span className="inline-flex items-center gap-1 rounded bg-amber-500/10 px-1.5 py-0.5 text-[0.68rem] text-amber-300 border border-amber-500/30">
                      <RotateCcw className="size-2.5" />
                      Fix attempt #{task.attempt}
                    </span>
                  )}
                  <StatusBadge status={task.status} size="sm" />
                </div>
              </div>

              {/* Lifecycle Step Tracker */}
              <div className="mt-3 border-t border-[#1f222d] pt-2.5">
                <div className="flex items-center justify-between text-[0.68rem] text-[#7a8292] uppercase mb-1">
                  <span>Lifecycle Stage</span>
                  {task.duration_ms !== undefined && (
                    <span className="flex items-center gap-1">
                      <Clock className="size-2.5" />
                      {formatDuration(task.duration_ms)}
                    </span>
                  )}
                </div>

                <div className="grid grid-cols-6 gap-1">
                  {LIFECYCLE_STEPS.map((step, idx) => {
                    const stepOrder = LIFECYCLE_STEPS.findIndex((s) => s.key === task.active_step)
                    const isDone = task.status === "COMPLETED" || task.status === "APPROVED" || idx < stepOrder
                    const isCurrent = task.active_step === step.key

                    let stepClass = "border-zinc-800 bg-zinc-900/60 text-zinc-500"
                    if (isDone) {
                      stepClass = "border-emerald-500/40 bg-emerald-500/10 text-emerald-300 font-semibold"
                    } else if (isCurrent) {
                      stepClass = "border-blue-500/50 bg-blue-500/20 text-blue-200 animate-pulse font-bold"
                    }

                    return (
                      <div
                        key={step.key}
                        className={`flex items-center justify-center gap-1 rounded border py-1 px-0.5 text-[0.65rem] truncate ${stepClass}`}
                        title={`${step.label}: ${isDone ? "Completed" : isCurrent ? "Active" : "Pending"}`}
                      >
                        {step.icon}
                        <span className="hidden sm:inline">{step.label}</span>
                      </div>
                    )
                  })}
                </div>
              </div>

              {/* Task Meta Footer */}
              <div className="mt-3 flex flex-wrap items-center justify-between gap-3 text-[0.7rem] text-[#7a8292]">
                <div className="flex flex-wrap items-center gap-3">
                  <span>
                    Owner: <span className="text-[#a8b3c6]">{task.owner}</span>
                  </span>

                  {hasDeps && (
                    <span>
                      Deps: <span className="text-[#86e1fc]">{task.depends_on.join(", ")}</span>
                    </span>
                  )}

                  {task.commit_sha && (
                    <span className="flex items-center gap-1">
                      <GitCommit className="size-3 text-[#7a8292]" />
                      <span className="text-[#b5bcc9]">{formatShortSha(task.commit_sha)}</span>
                    </span>
                  )}
                </div>

                <div className="truncate max-w-xs text-[#525866]">
                  Scope: {task.write_scope.join(", ")}
                </div>
              </div>

              {task.failure_reason && (
                <div className="mt-2 rounded bg-rose-500/10 border border-rose-500/20 p-2 text-[0.7rem] text-rose-300">
                  <span className="font-bold">Failure:</span> {task.failure_reason}
                </div>
              )}
            </div>
          )
        })}
      </div>
    </section>
  )
}
