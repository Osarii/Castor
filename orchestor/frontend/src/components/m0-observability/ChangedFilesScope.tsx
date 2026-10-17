import React, { useState } from "react"
import {
  AlertTriangle,
  FileCode,
  FileDiff,
  FilePlus,
  FileText,
  FileX,
  GitBranch,
  GitCommit,
  ShieldAlert,
  ShieldCheck,
} from "lucide-react"
import { formatShortSha } from "./constants"
import type { ScopeFileChange, ScopeReport } from "./types"
import { SectionHeader } from "./ui/SectionHeader"

export interface ChangedFilesScopeProps {
  report: ScopeReport
  onSelectFile?: (file: ScopeFileChange) => void
  selectedFilePath?: string | null
  className?: string
}

export const ChangedFilesScope: React.FC<ChangedFilesScopeProps> = ({
  report,
  onSelectFile,
  selectedFilePath,
  className = "",
}) => {
  const [filterScope, setFilterScope] = useState<"ALL" | "VIOLATIONS">("ALL")

  const hasViolations = report.scope_violation_count > 0

  const displayedFiles = report.files.filter((f) => {
    if (filterScope === "VIOLATIONS") return !f.in_scope
    return true
  })

  return (
    <section
      aria-label="Changed Files and Scope Enforcement"
      className={`rounded-lg border border-[#252834] bg-[#12141c] text-[#f0f3f8] overflow-hidden flex flex-col ${className}`}
    >
      <SectionHeader
        icon={<FileDiff className="size-4" />}
        title="Changed Files & Scope Boundary"
        subtitle={`${report.files.length} files • +${report.total_additions ?? "NOT_AVAILABLE"} / -${report.total_deletions ?? "NOT_AVAILABLE"}`}
        badge={
          hasViolations ? (
            <span
              role="alert"
              className="flex items-center gap-1.5 rounded bg-rose-500/15 border border-rose-500/40 px-2 py-0.5 font-mono text-[0.68rem] text-rose-300 font-bold"
            >
              <ShieldAlert className="size-3" />
              {report.scope_violation_count} SCOPE VIOLATIONS
            </span>
          ) : (
            <span className="flex items-center gap-1.5 rounded bg-emerald-500/10 border border-emerald-500/30 px-2 py-0.5 font-mono text-[0.68rem] text-emerald-300 font-semibold">
              <ShieldCheck className="size-3" />
              SCOPE INTACT
            </span>
          )
        }
      />

      {/* Scope Metadata Bar */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-2 border-b border-[#20232e] bg-[#141620] p-3 text-xs font-mono">
        <div>
          <div className="text-[0.68rem] text-[#7a8292] uppercase flex items-center gap-1">
            <GitBranch className="size-3 text-[#7a8292]" />
            Branch
          </div>
          <div className="font-semibold text-[#86e1fc] truncate mt-0.5">{report.branch}</div>
        </div>

        <div>
          <div className="text-[0.68rem] text-[#7a8292] uppercase flex items-center gap-1">
            <GitCommit className="size-3 text-[#7a8292]" />
            Base / Snapshot SHA
          </div>
          <div className="text-[#b5bcc9] truncate mt-0.5">
            {formatShortSha(report.base_sha)} → {formatShortSha(report.head_sha)}
          </div>
        </div>

        <div className="sm:col-span-2">
          <div className="text-[0.68rem] text-[#7a8292] uppercase">Allowed Write Scopes</div>
          <div className="text-[#a8b3c6] truncate mt-0.5 text-[0.7rem]" title={report.allowed_scopes.join(", ")}>
            {report.allowed_scopes.join(", ")}
          </div>
        </div>
      </div>

      {/* Scope Breach Alert Banner */}
      {hasViolations && (
        <div
          role="alert"
          className="flex items-center justify-between border-b border-rose-500/40 bg-rose-500/15 px-3 py-2 text-xs font-mono text-rose-200"
        >
          <div className="flex items-center gap-2">
            <AlertTriangle className="size-4 shrink-0 text-rose-400" />
            <span>
              Out-of-contract writes detected. Changes outside declared write_scope are forbidden.
            </span>
          </div>
          <button
            type="button"
            onClick={() => setFilterScope(filterScope === "ALL" ? "VIOLATIONS" : "ALL")}
            className="rounded border border-rose-400/30 bg-rose-500/20 px-2 py-0.5 text-[0.68rem] uppercase font-bold hover:bg-rose-500/30"
          >
            {filterScope === "ALL" ? "Show Violations Only" : "Show All Files"}
          </button>
        </div>
      )}

      {/* Files List */}
      <div className="overflow-y-auto max-h-64 divide-y divide-[#1e212b]">
        {displayedFiles.map((f) => {
          const isSelected = selectedFilePath === f.path

          let statusIcon = <FileCode className="size-3.5 text-zinc-400" />
          if (f.status === "added") {
            statusIcon = <FilePlus className="size-3.5 text-emerald-400" />
          } else if (f.status === "deleted") {
            statusIcon = <FileX className="size-3.5 text-rose-400" />
          } else if (f.status === "modified") {
            statusIcon = <FileText className="size-3.5 text-blue-400" />
          }

          return (
            <div
              key={f.path}
              onClick={() => onSelectFile?.(f)}
              className={`flex items-center justify-between gap-3 p-2.5 font-mono text-xs cursor-pointer transition-colors ${
                isSelected
                  ? "bg-[#1d2232] border-l-2 border-blue-500"
                  : !f.in_scope
                  ? "bg-rose-500/5 hover:bg-rose-500/10"
                  : "hover:bg-[#161922]"
              }`}
            >
              <div className="flex items-center gap-2 min-w-0">
                <span className="shrink-0">{statusIcon}</span>
                <span className="truncate text-[#e6e9f0]" title={f.path}>
                  {f.path}
                </span>
              </div>

              <div className="flex items-center gap-3 shrink-0 text-[0.7rem]">
                <div className="flex items-center gap-1.5 font-semibold">
                  <span className="text-emerald-400">+{f.additions ?? "NOT_AVAILABLE"}</span>
                  <span className="text-rose-400">-{f.deletions ?? "NOT_AVAILABLE"}</span>
                </div>

                {!f.in_scope ? (
                  <span className="rounded bg-rose-500/20 border border-rose-500/40 px-1.5 py-0.2 text-[0.65rem] font-bold text-rose-300 uppercase">
                    SCOPE BREACH
                  </span>
                ) : (
                  <span className="rounded bg-zinc-800 px-1.5 py-0.2 text-[0.65rem] text-[#7a8292]">
                    ALLOWED
                  </span>
                )}
              </div>
            </div>
          )
        })}
      </div>
    </section>
  )
}
