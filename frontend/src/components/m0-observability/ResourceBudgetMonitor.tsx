import React from "react"
import {
  AlertTriangle,
  Clock,
  Cpu,
  Gauge,
  HardDrive,
  Info,
  Sparkles,
} from "lucide-react"
import { formatBytes, formatDuration } from "./constants"
import type { BudgetUsage } from "./types"
import { MetricTile } from "./ui/MetricTile"
import { SectionHeader } from "./ui/SectionHeader"

export interface ResourceBudgetMonitorProps {
  budget: BudgetUsage
  className?: string
}

const ProgressBar: React.FC<{ used: number; total: number; label: string; unit?: string }> = ({
  used,
  total,
  label,
  unit = "",
}) => {
  const percentage = total > 0 ? Math.min(100, Math.round((used / total) * 100)) : 0
  const isWarning = percentage >= 75 && percentage < 90
  const isAlert = percentage >= 90

  let barColor = "bg-blue-500"
  if (isAlert) barColor = "bg-rose-500"
  else if (isWarning) barColor = "bg-amber-500"

  return (
    <div className="space-y-1 font-mono text-xs">
      <div className="flex items-center justify-between text-[0.7rem] text-[#8c94a4]">
        <span>{label}</span>
        <span className="text-[#f0f3f8]">
          {used.toLocaleString()} {unit} / {total.toLocaleString()} {unit}{" "}
          <span className="text-[#7a8292]">({percentage}%)</span>
        </span>
      </div>
      <div className="h-1.5 w-full rounded-full bg-[#1e222d] overflow-hidden">
        <div
          className={`h-full transition-all duration-300 ${barColor}`}
          style={{ width: `${percentage}%` }}
        />
      </div>
    </div>
  )
}

export const ResourceBudgetMonitor: React.FC<ResourceBudgetMonitorProps> = ({
  budget,
  className = "",
}) => {
  const timePercentage =
    budget.timeout_ms > 0
      ? Math.min(100, Math.round((budget.elapsed_ms / budget.timeout_ms) * 100))
      : 0
  const isTimeNearLimit = timePercentage >= 80

  return (
    <section
      aria-label="Execution Duration and Resource Budget Monitor"
      className={`rounded-lg border border-[#252834] bg-[#12141c] text-[#f0f3f8] overflow-hidden ${className}`}
    >
      <SectionHeader
        icon={<Gauge className="size-4" />}
        title="Execution Duration & Resource Budget"
        subtitle="Bounded execution limits, memory context, and token meters"
        badge={
          isTimeNearLimit ? (
            <span className="flex items-center gap-1 rounded bg-amber-500/10 border border-amber-500/30 px-2 py-0.5 font-mono text-[0.68rem] text-amber-300">
              <AlertTriangle className="size-3" />
              NEAR TIMEOUT
            </span>
          ) : (
            <span className="rounded bg-zinc-800 border border-zinc-700 px-2 py-0.5 font-mono text-[0.68rem] text-zinc-300">
              WITHIN BUDGET
            </span>
          )
        }
      />

      <div className="p-3 space-y-4">
        {/* Metric Tiles Row */}
        <div className="grid grid-cols-2 lg:grid-cols-4 gap-2">
          <MetricTile
            icon={<Clock className="size-3.5" />}
            label="Elapsed / Timeout"
            value={formatDuration(budget.elapsed_ms)}
            subtext={`Limit: ${formatDuration(budget.timeout_ms)} (${timePercentage}%)`}
            tone={isTimeNearLimit ? "warning" : "default"}
          />

          <MetricTile
            icon={<HardDrive className="size-3.5" />}
            label="Context Window"
            value={formatBytes(budget.context_bytes_used)}
            subtext={`Limit: ${formatBytes(budget.context_bytes_limit)}`}
            tone={
              budget.context_bytes_used / budget.context_bytes_limit > 0.85
                ? "warning"
                : "default"
            }
          />

          <MetricTile
            icon={<Cpu className="size-3.5" />}
            label="Output Payload"
            value={formatBytes(budget.output_bytes_used)}
            subtext={`Limit: ${formatBytes(budget.output_bytes_limit)}`}
          />

          <MetricTile
            icon={<Sparkles className="size-3.5" />}
            label="Provider Invocations"
            value={budget.provider_invocations}
            subtext={
              budget.is_simulated || budget.provider_invocations === 0
                ? "Simulated: zero external API calls"
                : "Real provider executions"
            }
            tone={budget.provider_invocations === 0 ? "success" : "default"}
          />
        </div>

        {/* Linear Meter Bars */}
        <div className="rounded border border-[#20232e] bg-[#141620] p-3 space-y-3">
          <ProgressBar
            label="Execution Wall-Clock Time"
            used={budget.elapsed_ms}
            total={budget.timeout_ms}
            unit="ms"
          />

          <ProgressBar
            label="Context Payload Buffer"
            used={budget.context_bytes_used}
            total={budget.context_bytes_limit}
            unit="bytes"
          />

          <ProgressBar
            label="Agent Output Buffer"
            used={budget.output_bytes_used}
            total={budget.output_bytes_limit}
            unit="bytes"
          />

          {budget.token_budget && (
            <ProgressBar
              label="Token Usage Meter"
              used={budget.token_budget.total_tokens}
              total={budget.token_budget.limit_tokens}
              unit="tokens"
            />
          )}
        </div>

        {/* Cost & Quota Footnote */}
        <div className="flex flex-wrap items-center justify-between gap-2 text-[0.7rem] font-mono text-[#7a8292] px-1">
          <div className="flex items-center gap-1.5">
            <Info className="size-3" />
            <span>
              All M0 execution is constrained by Command Broker and budget timeouts.
            </span>
          </div>
          {budget.cost_usd_cents !== undefined && (
            <span className="text-[#a3abb8]">
              Estimated cost: ${(budget.cost_usd_cents / 100).toFixed(4)} USD
            </span>
          )}
        </div>
      </div>
    </section>
  )
}
