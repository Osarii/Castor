import type { M0OperationState, TimelineEventSeverity } from "./types"

export interface StateConfig {
  label: string
  description: string
  badgeClass: string
  dotClass: string
  accentColor: string
  isTerminal?: boolean
  isPendingHuman?: boolean
}

export const OPERATION_STATE_CONFIG: Record<M0OperationState, StateConfig> = {
  AWAITING_APPROVAL: {
    label: "AWAITING APPROVAL",
    description: "Plan sealed; pending operator authorization before worktree provisioning.",
    badgeClass: "border-amber-500/40 bg-amber-500/10 text-amber-300",
    dotClass: "bg-amber-400 animate-pulse",
    accentColor: "#f59e0b",
    isPendingHuman: true,
  },
  APPROVED: {
    label: "APPROVED",
    description: "Operator authorization confirmed. Queued for worktree scheduler allocation.",
    badgeClass: "border-blue-500/40 bg-blue-500/10 text-blue-300",
    dotClass: "bg-blue-400",
    accentColor: "#3b82f6",
  },
  WORKTREE_READY: {
    label: "WORKTREE READY",
    description: "Git worktree isolated and scoped. Context package built and verified.",
    badgeClass: "border-cyan-500/40 bg-cyan-500/10 text-cyan-300",
    dotClass: "bg-cyan-400",
    accentColor: "#06b6d4",
  },
  RUNNING: {
    label: "RUNNING",
    description: "Worker agent is actively executing commands inside isolated worktree sandbox.",
    badgeClass: "border-emerald-500/40 bg-emerald-500/10 text-emerald-300",
    dotClass: "bg-emerald-400 animate-pulse",
    accentColor: "#10b981",
  },
  AUDITING: {
    label: "AUDITING",
    description: "Worker execution complete; independent auditor evaluating acceptance criteria.",
    badgeClass: "border-purple-500/40 bg-purple-500/10 text-purple-300",
    dotClass: "bg-purple-400 animate-pulse",
    accentColor: "#a855f7",
  },
  AWAITING_INTEGRATION_APPROVAL: {
    label: "AWAITING INTEGRATION",
    description: "All gates and audit passed. Operator confirmation required for branch merge.",
    badgeClass: "border-amber-400/40 bg-amber-400/10 text-amber-200",
    dotClass: "bg-amber-300 animate-pulse",
    accentColor: "#fbbf24",
    isPendingHuman: true,
  },
  BLOCKED_RECOVERY: {
    label: "BLOCKED / RECOVERY",
    description: "Execution halted due to gate failure, budget exhaustion or policy violation.",
    badgeClass: "border-rose-500/40 bg-rose-500/10 text-rose-300",
    dotClass: "bg-rose-400",
    accentColor: "#f43f5e",
    isPendingHuman: true,
  },
  FAILED: {
    label: "FAILED",
    description: "Non-recoverable execution error or infra crash. Manual review required.",
    badgeClass: "border-red-600/50 bg-red-600/15 text-red-400",
    dotClass: "bg-red-500",
    accentColor: "#ef4444",
    isTerminal: true,
  },
  CANCELLED: {
    label: "CANCELLED",
    description: "Execution aborted by human operator. Worktree purged.",
    badgeClass: "border-zinc-600/40 bg-zinc-600/10 text-zinc-400",
    dotClass: "bg-zinc-500",
    accentColor: "#71717a",
    isTerminal: true,
  },
}

export const SEVERITY_CONFIG: Record<TimelineEventSeverity, { badge: string; iconColor: string }> = {
  info: { badge: "border-blue-500/30 bg-blue-500/10 text-blue-300", iconColor: "text-blue-400" },
  success: { badge: "border-emerald-500/30 bg-emerald-500/10 text-emerald-300", iconColor: "text-emerald-400" },
  warning: { badge: "border-amber-500/30 bg-amber-500/10 text-amber-300", iconColor: "text-amber-400" },
  error: { badge: "border-red-500/30 bg-red-500/10 text-red-300", iconColor: "text-red-400" },
  neutral: { badge: "border-zinc-700/40 bg-zinc-800/40 text-zinc-400", iconColor: "text-zinc-400" },
}

export function formatDuration(ms: number): string {
  if (ms < 1000) return `${ms}ms`
  const seconds = Math.floor(ms / 1000)
  if (seconds < 60) return `${(ms / 1000).toFixed(1)}s`
  const minutes = Math.floor(seconds / 60)
  const remainingSeconds = seconds % 60
  if (minutes < 60) {
    return `${minutes}m ${remainingSeconds}s`
  }
  const hours = Math.floor(minutes / 60)
  return `${hours}h ${minutes % 60}m`
}

export function formatBytes(bytes: number): string {
  if (bytes === 0) return "0 B"
  const k = 1024
  const sizes = ["B", "KB", "MB", "GB"]
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return `${(bytes / Math.pow(k, i)).toFixed(1)} ${sizes[i]}`
}

export function formatShortSha(sha?: string | null, length = 8): string {
  if (!sha) return "—"
  return sha.slice(0, length)
}

export function formatTimestamp(isoStr: string): string {
  try {
    const d = new Date(isoStr)
    return d.toLocaleTimeString(undefined, {
      hour12: false,
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
    })
  } catch {
    return isoStr
  }
}
