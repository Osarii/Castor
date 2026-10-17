import React, { useState } from "react"
import {
  CheckCircle2,
  KeyRound,
  Lock,
  XCircle,
} from "lucide-react"
import { formatShortSha, formatTimestamp } from "./constants"
import type { HumanApprovalState } from "./types"
import { SectionHeader } from "./ui/SectionHeader"

export interface HumanApprovalGateProps {
  approvalState: HumanApprovalState
  onApprove?: (payload: { phrase?: string; operatorCode?: string; rationale?: string }) => void
  onReject?: (rationale: string) => void
  isBusy?: boolean
  className?: string
}

export const HumanApprovalGate: React.FC<HumanApprovalGateProps> = ({
  approvalState,
  onApprove,
  onReject,
  isBusy = false,
  className = "",
}) => {
  const [confirmationPhrase, setConfirmationPhrase] = useState("")
  const [operatorCode, setOperatorCode] = useState("")
  const [rationale, setRationale] = useState("")

  const expectedPhrase = approvalState.expected_phrase || "I_APPROVE_ORCHESTOR_PLAN"
  const isPhraseMatched =
    !approvalState.expected_phrase || confirmationPhrase.trim() === expectedPhrase

  const canSubmitApproval =
    !isBusy &&
    isPhraseMatched &&
    (!approvalState.operator_code_required || operatorCode.trim().length > 0)

  const isPending = approvalState.status === "PENDING"
  const isApproved = approvalState.status === "APPROVED"

  return (
    <section
      aria-label="Human Operator Approval Gate"
      className={`rounded-lg border ${
        isPending
          ? "border-amber-500/50 bg-[#171410]"
          : "border-[#252834] bg-[#12141c]"
      } text-[#f0f3f8] overflow-hidden ${className}`}
    >
      <SectionHeader
        icon={<Lock className="size-4 text-amber-400" />}
        title="Human Approval Gate"
        subtitle={`Phase: ${approvalState.phase} • Target: ${approvalState.target_id}`}
        badge={
          isPending ? (
            <span
              role="status"
              className="flex items-center gap-1.5 rounded bg-amber-500/20 border border-amber-500/40 px-2.5 py-0.5 font-mono text-xs font-bold text-amber-300"
            >
              <span className="size-1.5 rounded-full bg-amber-400 animate-pulse" />
              AWAITING OPERATOR DECISION
            </span>
          ) : isApproved ? (
            <span className="flex items-center gap-1 rounded bg-emerald-500/15 border border-emerald-500/30 px-2 py-0.5 font-mono text-xs text-emerald-300">
              <CheckCircle2 className="size-3" />
              AUTHORIZED
            </span>
          ) : (
            <span className="flex items-center gap-1 rounded bg-rose-500/15 border border-rose-500/30 px-2 py-0.5 font-mono text-xs text-rose-300">
              <XCircle className="size-3" />
              REJECTED
            </span>
          )
        }
      />

      <div className="p-4 space-y-4 font-mono text-xs">
        {/* State Summary Metadata */}
        <div className="grid grid-cols-1 sm:grid-cols-3 gap-2 border-b border-[#26201b] pb-3">
          <div className="rounded border border-[#26201a] bg-[#12100d] p-2">
            <div className="text-[0.68rem] text-[#8c8577] uppercase">Plan Digest / SHA</div>
            <div className="mt-0.5 font-semibold text-[#f0f3f8] truncate">
              {formatShortSha(approvalState.plan_hash, 16)}
            </div>
          </div>

          <div className="rounded border border-[#26201a] bg-[#12100d] p-2">
            <div className="text-[0.68rem] text-[#8c8577] uppercase">Base Git Commit</div>
            <div className="mt-0.5 font-semibold text-[#b5bcc9] truncate">
              {formatShortSha(approvalState.base_sha, 16)}
            </div>
          </div>

          <div className="rounded border border-[#26201a] bg-[#12100d] p-2">
            <div className="text-[0.68rem] text-[#8c8577] uppercase">Gate Status</div>
            <div className="mt-0.5 font-semibold text-amber-300">
              {approvalState.status}
            </div>
          </div>
        </div>

        {/* Display previous approval resolution if already processed */}
        {!isPending && (
          <div
            className={`rounded border p-3 ${
              isApproved
                ? "border-emerald-500/30 bg-emerald-500/5 text-emerald-200"
                : "border-rose-500/30 bg-rose-500/5 text-rose-200"
            }`}
          >
            <div className="flex items-center justify-between text-[0.68rem] uppercase">
              <span>Decision Log</span>
              <span>{approvalState.approved_at && formatTimestamp(approvalState.approved_at)}</span>
            </div>
            <div className="mt-1 font-semibold">
              Operator: <span className="underline">{approvalState.approved_by || "Local Operator"}</span>
            </div>
            {approvalState.rationale && (
              <p className="mt-1 text-xs text-[#d6d9e0]">Rationale: {approvalState.rationale}</p>
            )}
          </div>
        )}

        {/* Interactive Operator Decision Form */}
        {isPending && (
          <form
            onSubmit={(e) => {
              e.preventDefault()
              if (canSubmitApproval) {
                onApprove?.({
                  phrase: confirmationPhrase,
                  operatorCode: operatorCode.trim() || undefined,
                  rationale: rationale.trim() || undefined,
                })
              }
            }}
            className="space-y-3"
          >
            <div className="rounded bg-amber-500/10 border border-amber-500/20 p-3 text-amber-200 text-xs">
              <p className="font-semibold">Security Gate Protocol:</p>
              <p className="mt-1 text-[0.72rem] text-amber-200/90 leading-relaxed">
                Execution requires explicit human consent. Confirmation binds this decision to
                the exact plan SHA ({formatShortSha(approvalState.plan_hash)}) and base SHA (
                {formatShortSha(approvalState.base_sha)}).
              </p>
            </div>

            {/* Confirmation Phrase Input */}
            <div>
              <label className="block text-[0.7rem] uppercase text-[#8c94a4] mb-1">
                Type Confirmation Phrase: <span className="text-amber-300 font-bold">{expectedPhrase}</span>
              </label>
              <input
                type="text"
                value={confirmationPhrase}
                onChange={(e) => setConfirmationPhrase(e.target.value)}
                placeholder={expectedPhrase}
                className="w-full rounded border border-[#2b2520] bg-[#0d0c0b] px-3 py-1.5 font-mono text-xs text-[#f0f3f8] placeholder:text-[#524941] focus:border-amber-500 focus:outline-none"
                required
              />
            </div>

            {/* Optional Operator Code */}
            {approvalState.operator_code_required && (
              <div>
                <label className="block text-[0.7rem] uppercase text-[#8c94a4] mb-1">
                  Local Terminal Operator Code
                </label>
                <div className="relative flex items-center">
                  <KeyRound className="size-3.5 absolute left-2.5 text-[#7a8292]" />
                  <input
                    type="password"
                    value={operatorCode}
                    onChange={(e) => setOperatorCode(e.target.value)}
                    placeholder="Enter code printed in API terminal"
                    className="w-full rounded border border-[#2b2520] bg-[#0d0c0b] pl-8 pr-3 py-1.5 font-mono text-xs text-[#f0f3f8] placeholder:text-[#524941] focus:border-amber-500 focus:outline-none"
                    required
                  />
                </div>
              </div>
            )}

            {/* Optional Rationale */}
            <div>
              <label className="block text-[0.7rem] uppercase text-[#8c94a4] mb-1">
                Operator Notes / Justification (Optional)
              </label>
              <input
                type="text"
                value={rationale}
                onChange={(e) => setRationale(e.target.value)}
                placeholder="Reasoning or reference issue ID"
                className="w-full rounded border border-[#2b2520] bg-[#0d0c0b] px-3 py-1.5 font-mono text-xs text-[#f0f3f8] placeholder:text-[#524941] focus:border-amber-500 focus:outline-none"
              />
            </div>

            {/* Action Buttons */}
            <div className="flex flex-wrap items-center justify-between gap-3 pt-2">
              {onReject ? <button
                type="button"
                disabled={isBusy}
                onClick={() => onReject(rationale || "Rejected by operator")}
                className="rounded border border-rose-500/40 bg-rose-500/10 px-4 py-2 font-mono text-xs font-semibold text-rose-300 hover:bg-rose-500/20 transition-colors focus-visible:outline-2 focus-visible:outline-rose-500"
              >
                Reject / Halt
              </button> : null}

              <button
                type="submit"
                disabled={!canSubmitApproval}
                className="inline-flex items-center gap-1.5 rounded border border-amber-500 bg-amber-500/20 px-5 py-2 font-mono text-xs font-bold text-amber-200 hover:bg-amber-500/30 transition-colors disabled:opacity-40 disabled:cursor-not-allowed focus-visible:outline-2 focus-visible:outline-amber-500"
              >
                <CheckCircle2 className="size-3.5" />
                <span>Authorize & Seal Plan</span>
              </button>
            </div>
          </form>
        )}
      </div>
    </section>
  )
}
