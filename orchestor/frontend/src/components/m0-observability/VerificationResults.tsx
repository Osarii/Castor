import React, { useState } from "react"
import {
  AlertTriangle,
  CheckCircle2,
  ChevronDown,
  ChevronRight,
  Clock,
  ListChecks,
  RefreshCw,
  Shield,
  ShieldAlert,
  ShieldCheck,
  Terminal,
  XCircle,
} from "lucide-react"
import { formatDuration } from "./constants"
import type { AuditReport, GateCheck } from "./types"
import { CodeBlock } from "./ui/CodeBlock"
import { SectionHeader } from "./ui/SectionHeader"

export interface VerificationResultsProps {
  gates: GateCheck[]
  auditReport: AuditReport | null
  activeTab?: "gates" | "audit"
  onRerunGates?: () => void
  onInspectArtifact?: (artifactSha: string) => void
  className?: string
}

export const VerificationResults: React.FC<VerificationResultsProps> = ({
  gates,
  auditReport,
  activeTab = "gates",
  onRerunGates,
  onInspectArtifact,
  className = "",
}) => {
  const [tab, setTab] = useState<"gates" | "audit">(activeTab)
  const [expandedGateId, setExpandedGateId] = useState<string | null>(null)

  const allGatesPass = gates.length > 0 && gates.every((g) => g.status === "pass")
  const hasGateFails = gates.some((g) => g.status === "fail")

  const auditDecision = auditReport?.decision ?? "PENDING"
  const isApproved = auditDecision === "APPROVE"
  const isRejected = auditDecision === "REJECT"

  return (
    <section
      aria-label="Verification Results and Audit Pipeline"
      className={`rounded-lg border border-[#252834] bg-[#12141c] text-[#f0f3f8] overflow-hidden flex flex-col ${className}`}
    >
      <SectionHeader
        icon={<ShieldCheck className="size-4" />}
        title="Verification & Audit Engine"
        subtitle="Deterministic gates & independent auditor assessment"
        badge={
          <div className="flex items-center gap-1.5 font-mono text-[0.68rem]">
            {hasGateFails ? (
              <span className="rounded bg-rose-500/15 border border-rose-500/30 px-2 py-0.5 text-rose-300">
                GATES FAILED
              </span>
            ) : allGatesPass ? (
              <span className="rounded bg-emerald-500/15 border border-emerald-500/30 px-2 py-0.5 text-emerald-300">
                GATES PASS
              </span>
            ) : (
              <span className="rounded bg-zinc-800 border border-zinc-700 px-2 py-0.5 text-zinc-400">
                GATES PENDING
              </span>
            )}

            {auditReport && (
              <span
                className={`rounded border px-2 py-0.5 uppercase font-bold tracking-wider ${
                  isApproved
                    ? "border-emerald-500/40 bg-emerald-500/10 text-emerald-300"
                    : isRejected
                    ? "border-rose-500/40 bg-rose-500/10 text-rose-300"
                    : "border-purple-500/40 bg-purple-500/10 text-purple-300"
                }`}
              >
                AUDIT: {auditReport.decision}
              </span>
            )}
          </div>
        }
      />

      {/* Tabs */}
      <div className="flex items-center justify-between border-b border-[#20232e] bg-[#151722] px-3 font-mono text-xs">
        <div className="flex items-center">
          <button
            type="button"
            onClick={() => setTab("gates")}
            className={`flex items-center gap-1.5 border-b-2 py-2 px-3 transition-colors ${
              tab === "gates"
                ? "border-blue-500 text-blue-300 font-bold"
                : "border-transparent text-[#7a8292] hover:text-[#d6d9e0]"
            }`}
          >
            <Terminal className="size-3.5" />
            <span>Deterministic Gates ({gates.length})</span>
          </button>

          <button
            type="button"
            onClick={() => setTab("audit")}
            className={`flex items-center gap-1.5 border-b-2 py-2 px-3 transition-colors ${
              tab === "audit"
                ? "border-purple-500 text-purple-300 font-bold"
                : "border-transparent text-[#7a8292] hover:text-[#d6d9e0]"
            }`}
          >
            <Shield className="size-3.5" />
            <span>Independent Audit ({auditReport?.criteria_results.length || 0})</span>
          </button>
        </div>

        {tab === "gates" && onRerunGates && (
          <button
            type="button"
            onClick={onRerunGates}
            className="flex items-center gap-1 rounded border border-[#2b3040] bg-[#1a1d28] px-2 py-1 text-[0.68rem] text-[#c6ccd8] hover:bg-[#222736] hover:text-[#f0f3f8] transition-colors"
          >
            <RefreshCw className="size-2.5 text-[#7a8292]" />
            <span>Re-run Gates</span>
          </button>
        )}
      </div>

      {/* Tab 1: Deterministic Gates */}
      {tab === "gates" && (
        <div className="p-3 divide-y divide-[#1e212b] space-y-2">
          {gates.map((gate) => {
            const isExpanded = expandedGateId === gate.id

            let statusIcon = <Clock className="size-4 text-zinc-500" />
            let statusBadge = "border-zinc-700 bg-zinc-800 text-zinc-400"

            if (gate.status === "pass") {
              statusIcon = <CheckCircle2 className="size-4 text-emerald-400" />
              statusBadge = "border-emerald-500/30 bg-emerald-500/10 text-emerald-300"
            } else if (gate.status === "fail") {
              statusIcon = <XCircle className="size-4 text-rose-400" />
              statusBadge = "border-rose-500/30 bg-rose-500/10 text-rose-300"
            } else if (gate.status === "running") {
              statusIcon = <Clock className="size-4 text-blue-400 animate-spin" />
              statusBadge = "border-blue-500/30 bg-blue-500/10 text-blue-300"
            }

            return (
              <div key={gate.id} className="pt-2 first:pt-0 font-mono text-xs">
                <div
                  onClick={() => setExpandedGateId(isExpanded ? null : gate.id)}
                  className="flex items-center justify-between gap-2 p-2 rounded hover:bg-[#181a24] cursor-pointer transition-colors"
                >
                  <div className="flex items-center gap-2.5 min-w-0">
                    <span className="shrink-0">{statusIcon}</span>
                    <span className="font-semibold text-[#f0f3f8]">{gate.name}</span>
                    {gate.command && (
                      <span className="text-[0.7rem] text-[#7a8292] truncate hidden md:inline">
                        $ {gate.command}
                      </span>
                    )}
                  </div>

                  <div className="flex items-center gap-2 shrink-0">
                    {gate.duration_ms !== undefined && (
                      <span className="text-[0.68rem] text-[#7a8292]">
                        {formatDuration(gate.duration_ms)}
                      </span>
                    )}
                    <span
                      className={`rounded border px-1.5 py-0.5 text-[0.65rem] font-bold uppercase tracking-wider ${statusBadge}`}
                    >
                      {gate.status}
                    </span>
                    {isExpanded ? (
                      <ChevronDown className="size-3 text-[#7a8292]" />
                    ) : (
                      <ChevronRight className="size-3 text-[#7a8292]" />
                    )}
                  </div>
                </div>

                {/* Gate Log Snippet */}
                {isExpanded && gate.output_snippet && (
                  <div className="mt-2 pl-6">
                    <CodeBlock
                      title={`Gate Output: ${gate.name} (exit: ${gate.exit_code ?? 0})`}
                      code={gate.output_snippet}
                      language="bash"
                      maxHeight="10rem"
                    />
                  </div>
                )}
              </div>
            )
          })}
        </div>
      )}

      {/* Tab 2: Independent Audit */}
      {tab === "audit" && (
        <div className="p-3 text-xs font-mono space-y-4">
          {!auditReport ? (
            <div className="p-6 text-center text-[#7a8292]">
              Audit not started. Waiting for deterministic gates to pass.
            </div>
          ) : (
            <>
              {/* Auditor & Independence Meta */}
              <div className="grid grid-cols-1 sm:grid-cols-3 gap-2 border-b border-[#20232e] pb-3">
                <div className="rounded border border-[#232733] bg-[#141720] p-2">
                  <div className="text-[0.68rem] text-[#7a8292] uppercase">Auditor Agent</div>
                  <div className="font-semibold text-purple-300 mt-0.5 truncate">
                    {auditReport.auditor_id}
                  </div>
                </div>

                <div className="rounded border border-[#232733] bg-[#141720] p-2">
                  <div className="text-[0.68rem] text-[#7a8292] uppercase">Worker Agent</div>
                  <div className="font-semibold text-emerald-300 mt-0.5 truncate">
                    {auditReport.worker_id}
                  </div>
                </div>

                <div className="rounded border border-[#232733] bg-[#141720] p-2">
                  <div className="text-[0.68rem] text-[#7a8292] uppercase">Independence Integrity</div>
                  <div className="mt-0.5 flex items-center gap-1.5">
                    {auditReport.independence_verified ? (
                      <span className="text-emerald-400 font-semibold flex items-center gap-1">
                        <CheckCircle2 className="size-3" /> VERIFIED (Different Agents)
                      </span>
                    ) : (
                      <span className="text-rose-400 font-semibold flex items-center gap-1">
                        <ShieldAlert className="size-3" /> VIOLATION: Shared Agent
                      </span>
                    )}
                  </div>
                </div>
              </div>

              {/* Tamper Detection Flag */}
              {auditReport.tamper_detected && (
                <div
                  role="alert"
                  className="rounded border border-rose-500/40 bg-rose-500/15 p-2.5 text-rose-300 flex items-center gap-2"
                >
                  <ShieldAlert className="size-4 shrink-0 text-rose-400" />
                  <span>
                    TAMPER WARNING: Discrepancy detected between worker snapshot and audit tree.
                  </span>
                </div>
              )}

              {/* Acceptance Criteria Checklist */}
              <div>
                <h4 className="text-[0.72rem] uppercase tracking-wider text-[#7a8292] mb-2 flex items-center gap-1.5">
                  <ListChecks className="size-3.5" />
                  Acceptance Criteria Verification
                </h4>
                <div className="space-y-1.5">
                  {auditReport.criteria_results.map((ac) => (
                    <div
                      key={ac.id}
                      className="flex items-start justify-between gap-2 rounded border border-[#20232e] bg-[#13151f] p-2"
                    >
                      <div className="flex items-start gap-2 min-w-0">
                        {ac.passed ? (
                          <CheckCircle2 className="size-3.5 text-emerald-400 shrink-0 mt-0.5" />
                        ) : (
                          <XCircle className="size-3.5 text-rose-400 shrink-0 mt-0.5" />
                        )}
                        <div>
                          <div className="text-[#f0f3f8]">{ac.criterion}</div>
                          {ac.evidence && (
                            <div className="text-[0.7rem] text-[#8c94a4] mt-0.5">
                              Evidence: {ac.evidence}
                            </div>
                          )}
                        </div>
                      </div>
                      <span
                        className={`rounded px-1.5 py-0.2 text-[0.65rem] font-bold uppercase shrink-0 ${
                          ac.passed
                            ? "bg-emerald-500/10 text-emerald-300"
                            : "bg-rose-500/10 text-rose-300"
                        }`}
                      >
                        {ac.passed ? "PASS" : "FAIL"}
                      </span>
                    </div>
                  ))}
                </div>
              </div>

              {/* Issues List (if any) */}
              {auditReport.issues.length > 0 && (
                <div>
                  <h4 className="text-[0.72rem] uppercase tracking-wider text-rose-400 mb-2 flex items-center gap-1.5">
                    <AlertTriangle className="size-3.5" />
                    Identified Issues ({auditReport.issues.length})
                  </h4>
                  <div className="space-y-1.5">
                    {auditReport.issues.map((issue) => (
                      <div
                        key={issue.id}
                        className="rounded border border-rose-500/30 bg-rose-500/5 p-2 text-rose-200"
                      >
                        <div className="flex items-center gap-2">
                          <span className="rounded bg-rose-500/20 px-1 py-0.2 text-[0.62rem] font-bold uppercase">
                            {issue.severity}
                          </span>
                          {issue.file && (
                            <span className="text-[0.7rem] font-mono text-[#b5bcc9]">
                              {issue.file}:{issue.line}
                            </span>
                          )}
                        </div>
                        <p className="mt-1 text-xs">{issue.description}</p>
                      </div>
                    ))}
                  </div>
                </div>
              )}

              {/* Raw Verdict Summary */}
              {auditReport.raw_verdict_summary && (
                <div>
                  <div className="flex items-center justify-between mb-1.5">
                    <h4 className="text-[0.72rem] uppercase tracking-wider text-[#7a8292]">
                      Auditor Summary
                    </h4>
                    {auditReport.artifact_sha && onInspectArtifact && (
                      <button
                        type="button"
                        onClick={() => onInspectArtifact(auditReport.artifact_sha!)}
                        className="text-[0.68rem] text-purple-400 hover:underline flex items-center gap-1"
                      >
                        Inspect Artifact ({auditReport.artifact_sha.slice(0, 8)})
                      </button>
                    )}
                  </div>
                  <p className="rounded border border-[#20232e] bg-[#0f1118] p-2.5 text-xs text-[#b5bcc9] leading-relaxed">
                    {auditReport.raw_verdict_summary}
                  </p>
                </div>
              )}
            </>
          )}
        </div>
      )}
    </section>
  )
}
