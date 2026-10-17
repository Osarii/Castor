import React from "react"
import {
  AlertTriangle,
  CheckCircle2,
  GitBranch,
  GitCommit,
  GitMerge,
  RefreshCw,
  ShieldCheck,
  XCircle,
} from "lucide-react"
import { formatShortSha } from "./constants"
import type { IntegrationReadiness } from "./types"
import { SectionHeader } from "./ui/SectionHeader"

export interface IntegrationReadinessProps {
  readiness: IntegrationReadiness
  onRequestDryRun?: () => void
  onConfirmMerge?: () => void
  isBusy?: boolean
  className?: string
}

const ChecklistItem: React.FC<{ label: string; passed: boolean; note?: string }> = ({
  label,
  passed,
  note,
}) => {
  return (
    <div className="flex items-center justify-between gap-2 rounded border border-[#20232e] bg-[#141620] p-2.5 font-mono text-xs">
      <div className="flex items-center gap-2 min-w-0">
        {passed ? (
          <CheckCircle2 className="size-4 text-emerald-400 shrink-0" />
        ) : (
          <XCircle className="size-4 text-rose-400 shrink-0" />
        )}
        <div>
          <span className={passed ? "text-[#f0f3f8]" : "text-rose-300 font-semibold"}>
            {label}
          </span>
          {note && <div className="text-[0.68rem] text-[#7a8292] mt-0.5">{note}</div>}
        </div>
      </div>

      <span
        className={`rounded px-1.5 py-0.2 text-[0.65rem] font-bold uppercase shrink-0 ${
          passed
            ? "bg-emerald-500/10 text-emerald-300 border border-emerald-500/20"
            : "bg-rose-500/10 text-rose-300 border border-rose-500/20"
        }`}
      >
        {passed ? "READY" : "BLOCKED"}
      </span>
    </div>
  )
}

export const IntegrationReadinessView: React.FC<IntegrationReadinessProps> = ({
  readiness,
  onRequestDryRun,
  onConfirmMerge,
  isBusy = false,
  className = "",
}) => {
  const isReady = readiness.verdict === "READY"
  const isBlocked = readiness.verdict === "BLOCKED"

  return (
    <section
      aria-label="Integration Readiness Assessment"
      className={`rounded-lg border border-[#252834] bg-[#12141c] text-[#f0f3f8] overflow-hidden ${className}`}
    >
      <SectionHeader
        icon={<GitMerge className="size-4" />}
        title="Integration Readiness Gate"
        subtitle={`Target: ${readiness.target_branch} • Base SHA: ${formatShortSha(readiness.base_sha)}`}
        badge={
          isReady ? (
            <span
              role="status"
              className="flex items-center gap-1.5 rounded bg-emerald-500/15 border border-emerald-500/40 px-2.5 py-0.5 font-mono text-xs font-bold text-emerald-300 uppercase tracking-wider"
            >
              <CheckCircle2 className="size-3.5" />
              READY FOR MERGE
            </span>
          ) : isBlocked ? (
            <span
              role="alert"
              className="flex items-center gap-1.5 rounded bg-rose-500/15 border border-rose-500/40 px-2.5 py-0.5 font-mono text-xs font-bold text-rose-300 uppercase tracking-wider"
            >
              <XCircle className="size-3.5" />
              INTEGRATION BLOCKED
            </span>
          ) : (
            <span className="flex items-center gap-1.5 rounded bg-amber-500/15 border border-amber-500/40 px-2.5 py-0.5 font-mono text-xs font-bold text-amber-300 uppercase tracking-wider">
              PENDING VERIFICATION
            </span>
          )
        }
      />

      <div className="p-4 space-y-4 font-mono text-xs">
        {/* Branch and SHA Sync Status */}
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-2 border-b border-[#20232e] pb-3">
          <div className="rounded border border-[#232733] bg-[#141620] p-2.5">
            <div className="text-[0.68rem] text-[#7a8292] uppercase flex items-center gap-1">
              <GitBranch className="size-3" />
              Integration Target Branch
            </div>
            <div className="mt-1 font-semibold text-[#86e1fc] truncate">
              {readiness.target_branch}
            </div>
          </div>

          <div className="rounded border border-[#232733] bg-[#141620] p-2.5">
            <div className="text-[0.68rem] text-[#7a8292] uppercase flex items-center gap-1">
              <GitCommit className="size-3" />
              Head Sync Verification
            </div>
            <div className="mt-1 flex items-center gap-2">
              <span className="text-[#d6d9e0]">{formatShortSha(readiness.current_sha)}</span>
              {readiness.base_matches_current ? (
                <span className="rounded bg-emerald-500/10 px-1.5 py-0.2 text-[0.65rem] text-emerald-300 border border-emerald-500/20">
                  HEAD IN SYNC
                </span>
              ) : (
                <span className="rounded bg-amber-500/10 px-1.5 py-0.2 text-[0.65rem] text-amber-300 border border-amber-500/20">
                  REBASE REQUIRED
                </span>
              )}
            </div>
          </div>
        </div>

        {/* Readiness Pre-Flight Checklist */}
        <div>
          <div className="text-[0.7rem] uppercase tracking-wider text-[#7a8292] mb-2 flex items-center gap-1.5">
            <ShieldCheck className="size-3.5 text-blue-400" />
            Pre-Integration Invariants Checklist
          </div>

          <div className="space-y-1.5">
            <ChecklistItem
              label="Deterministic Gates Passed"
              passed={readiness.gates_passed}
              note="Unit tests, typecheck, format, and boundary checks"
            />
            <ChecklistItem
              label="Independent Audit Approved"
              passed={readiness.audit_approved}
              note="Strict separation (workerAgent !== auditorAgent) verified"
            />
            <ChecklistItem
              label="Write Scope Boundaries Intact"
              passed={readiness.scope_intact}
              note="Zero files modified outside task specification"
            />
            <ChecklistItem
              label="Clean Isolated Worktree"
              passed={readiness.clean_worktree}
              note="No untracked files or uncommitted artifacts"
            />
            <ChecklistItem
              label="Conflict-Free Dry Run"
              passed={readiness.no_merge_conflicts && readiness.dry_run_success}
              note="Fast-forward or clean 3-way merge without collision"
            />
          </div>
        </div>

        {/* Blockers Callout */}
        {readiness.blockers.length > 0 && (
          <div className="rounded border border-rose-500/30 bg-rose-500/10 p-3 text-rose-200">
            <div className="flex items-center gap-1.5 font-bold uppercase text-[0.7rem] text-rose-300">
              <AlertTriangle className="size-3.5" />
              Active Blocking Criteria ({readiness.blockers.length})
            </div>
            <ul className="mt-1.5 list-disc list-inside space-y-1 text-xs">
              {readiness.blockers.map((b, idx) => (
                <li key={idx} className="leading-snug">
                  {b}
                </li>
              ))}
            </ul>
          </div>
        )}

        {/* Action Controls */}
        <div className="flex flex-wrap items-center justify-between gap-3 border-t border-[#20232e] pt-3">
          {onRequestDryRun && (
            <button
              type="button"
              disabled={isBusy}
              onClick={onRequestDryRun}
              className="inline-flex items-center gap-1.5 rounded border border-[#2b3040] bg-[#1a1d28] px-3.5 py-1.5 font-mono text-xs text-[#c6ccd8] hover:bg-[#222736] hover:text-[#f0f3f8] transition-colors focus-visible:outline-2 focus-visible:outline-blue-500"
            >
              <RefreshCw className="size-3 text-[#7a8292]" />
              <span>Simulate Merge Dry-Run</span>
            </button>
          )}

          {onConfirmMerge && (
            <button
              type="button"
              disabled={!isReady || isBusy}
              onClick={onConfirmMerge}
              className="inline-flex items-center gap-1.5 rounded border border-blue-500 bg-blue-600/30 px-5 py-2 font-mono text-xs font-bold text-blue-200 hover:bg-blue-600/40 transition-colors disabled:opacity-35 disabled:cursor-not-allowed focus-visible:outline-2 focus-visible:outline-blue-500"
            >
              <GitMerge className="size-3.5" />
              <span>Execute Supervisor Integration</span>
            </button>
          )}
        </div>
      </div>
    </section>
  )
}
