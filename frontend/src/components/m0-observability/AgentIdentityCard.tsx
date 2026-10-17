import React, { useState } from "react"
import {
  Bot,
  CheckCircle2,
  HelpCircle,
  MinusCircle,
  ShieldAlert,
} from "lucide-react"
import type { AgentIdentity, TriState } from "./types"
import { SectionHeader } from "./ui/SectionHeader"

export interface AgentIdentityCardProps {
  agent: AgentIdentity
  isAuditor?: boolean
  showCapabilities?: boolean
  className?: string
  pairedAgentId?: string // to verify independence
}

const TriStateBadge: React.FC<{ value: TriState; label: string }> = ({ value, label }) => {
  if (value === true) {
    return (
      <span
        title={`${label}: Supported`}
        className="inline-flex items-center gap-1 rounded bg-emerald-500/10 px-1.5 py-0.5 font-mono text-[0.68rem] text-emerald-300 border border-emerald-500/20"
      >
        <CheckCircle2 className="size-2.5 text-emerald-400" />
        {label}
      </span>
    )
  }
  if (value === false) {
    return (
      <span
        title={`${label}: Unsupported`}
        className="inline-flex items-center gap-1 rounded bg-zinc-800/80 px-1.5 py-0.5 font-mono text-[0.68rem] text-zinc-400 border border-zinc-700/40 line-through opacity-70"
      >
        <MinusCircle className="size-2.5 text-zinc-500" />
        {label}
      </span>
    )
  }
  return (
    <span
      title={`${label}: Unknown (treated as false)`}
      className="inline-flex items-center gap-1 rounded bg-amber-500/10 px-1.5 py-0.5 font-mono text-[0.68rem] text-amber-300 border border-amber-500/20"
    >
      <HelpCircle className="size-2.5 text-amber-400" />
      {label}
    </span>
  )
}

export const AgentIdentityCard: React.FC<AgentIdentityCardProps> = ({
  agent,
  isAuditor = false,
  showCapabilities = true,
  className = "",
  pairedAgentId,
}) => {
  const [expandedCaps, setExpandedCaps] = useState(false)

  // Independence check
  const isSelfAuditing = pairedAgentId && pairedAgentId === agent.agent_id && isAuditor

  const roleColor = isAuditor
    ? "border-purple-500/40 bg-purple-500/10 text-purple-300"
    : "border-emerald-500/40 bg-emerald-500/10 text-emerald-300"

  const isolationColor =
    agent.isolation_status === "VERIFIED"
      ? "text-emerald-400 bg-emerald-500/10 border-emerald-500/30"
      : agent.isolation_status === "ISOLATION_UNAVAILABLE"
      ? "text-amber-300 bg-amber-500/10 border-amber-500/30"
      : "text-zinc-400 bg-zinc-800/40 border-zinc-700/40"

  const authColor =
    agent.auth_status === "ok"
      ? "text-emerald-400"
      : agent.auth_status === "required"
      ? "text-amber-400"
      : "text-rose-400"

  return (
    <div
      className={`rounded-lg border border-[#252834] bg-[#12141c] text-[#f0f3f8] overflow-hidden ${className}`}
    >
      <SectionHeader
        icon={<Bot className="size-4" />}
        title={agent.agent_id}
        subtitle={`${agent.provider} • ${agent.harness}`}
        badge={
          <div className="flex items-center gap-1.5">
            <span
              className={`rounded border px-2 py-0.5 font-mono text-[0.68rem] font-semibold uppercase tracking-wider ${roleColor}`}
            >
              {agent.role}
            </span>
            <span
              className={`rounded border px-1.5 py-0.5 font-mono text-[0.68rem] ${isolationColor}`}
            >
              {agent.isolation_status}
            </span>
          </div>
        }
      />

      {/* Independence Violation Warning */}
      {isSelfAuditing && (
        <div
          role="alert"
          className="flex items-center gap-2 border-b border-rose-500/40 bg-rose-500/15 px-3 py-1.5 font-mono text-xs text-rose-300"
        >
          <ShieldAlert className="size-3.5 shrink-0 text-rose-400" />
          <span>INDEPENDENCE VIOLATION: Worker and Auditor cannot share identity.</span>
        </div>
      )}

      {/* Primary Details Table */}
      <div className="p-3 text-xs font-mono">
        <dl className="grid grid-cols-2 gap-x-4 gap-y-2">
          <div className="flex flex-col">
            <dt className="text-[0.68rem] text-[#7a8292] uppercase">Harness Version</dt>
            <dd className="mt-0.5 text-[#d6d9e0] font-semibold truncate">
              {agent.harness_version || "— (not detected)"}
            </dd>
          </div>

          <div className="flex flex-col">
            <dt className="text-[0.68rem] text-[#7a8292] uppercase">Auth Status</dt>
            <dd className={`mt-0.5 font-semibold ${authColor} truncate`}>
              {agent.auth_status.toUpperCase()}
            </dd>
          </div>

          <div className="flex flex-col">
            <dt className="text-[0.68rem] text-[#7a8292] uppercase">Binary Path</dt>
            <dd
              className="mt-0.5 text-[#b5bcc9] truncate select-all"
              title={agent.binary_path || undefined}
            >
              {agent.binary_path || "—"}
            </dd>
          </div>

          <div className="flex flex-col">
            <dt className="text-[0.68rem] text-[#7a8292] uppercase">Model Hint</dt>
            <dd className="mt-0.5 text-[#d6d9e0] truncate" title={agent.model_hint}>
              {agent.model_hint || "default (unpinned)"}
            </dd>
          </div>

          {agent.pid && (
            <div className="flex flex-col">
              <dt className="text-[0.68rem] text-[#7a8292] uppercase">Process PID</dt>
              <dd className="mt-0.5 text-[#86e1fc] font-semibold">{agent.pid}</dd>
            </div>
          )}

          {agent.execution_id && (
            <div className="flex flex-col">
              <dt className="text-[0.68rem] text-[#7a8292] uppercase">Execution Scope</dt>
              <dd className="mt-0.5 text-[#a3abb8] truncate">{agent.execution_id}</dd>
            </div>
          )}
        </dl>

        {/* Capabilities Matrix */}
        {showCapabilities && (
          <div className="mt-3 border-t border-[#20232d] pt-2.5">
            <div className="flex items-center justify-between text-[0.68rem] text-[#7a8292] uppercase mb-1.5">
              <span>Security & Sandbox Capabilities</span>
              <button
                type="button"
                onClick={() => setExpandedCaps(!expandedCaps)}
                className="text-blue-400 hover:underline"
              >
                {expandedCaps ? "Show Compact" : "View All"}
              </button>
            </div>

            <div className="flex flex-wrap gap-1">
              <TriStateBadge value={agent.capabilities.os_sandbox} label="os_sandbox" />
              <TriStateBadge value={agent.capabilities.pre_tool_hook} label="pre_tool_hook" />
              <TriStateBadge value={agent.capabilities.tool_allowlist} label="tool_allowlist" />
              <TriStateBadge value={agent.capabilities.read_only_mode} label="read_only_mode" />
              <TriStateBadge value={agent.capabilities.workspace_write} label="workspace_write" />

              {expandedCaps && (
                <>
                  <TriStateBadge value={agent.capabilities.headless} label="headless" />
                  <TriStateBadge value={agent.capabilities.structured_events} label="structured_events" />
                  <TriStateBadge value={agent.capabilities.structured_final_output} label="structured_output" />
                  <TriStateBadge value={agent.capabilities.working_directory_control} label="cwd_control" />
                  <TriStateBadge value={agent.capabilities.cancellation} label="cancellation" />
                  <TriStateBadge value={agent.capabilities.usage_reporting} label="usage_reporting" />
                  <TriStateBadge value={agent.capabilities.session_resume} label="session_resume" />
                </>
              )}
            </div>
          </div>
        )}
      </div>
    </div>
  )
}
