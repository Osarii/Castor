import React from "react"
import {
  AlertOctagon,
  AlertTriangle,
  ArrowRight,
  CheckCircle2,
  LifeBuoy,
  RotateCcw,
  ShieldCheck,
  Terminal,
} from "lucide-react"
import { formatTimestamp } from "./constants"
import { explicar } from "@/lib/explicar"
import type { BlockedErrorInfo } from "./types"
import { CodeBlock } from "./ui/CodeBlock"
import { SectionHeader } from "./ui/SectionHeader"

export interface ErrorsBlockedStateProps {
  errorInfo: BlockedErrorInfo | null
  onExecuteRecovery?: (action: string) => void
  isBusy?: boolean
  className?: string
}

export const ErrorsBlockedState: React.FC<ErrorsBlockedStateProps> = ({
  errorInfo,
  onExecuteRecovery,
  isBusy = false,
  className = "",
}) => {
  if (!errorInfo) {
    return (
      <section
        aria-label="Errors and Blocked States"
        className={`rounded-lg border border-[#252834] bg-[#12141c] text-[#f0f3f8] overflow-hidden ${className}`}
      >
        <SectionHeader
          icon={<ShieldCheck className="size-4 text-emerald-400" />}
          title="Errors & Escalations"
          subtitle="System diagnostic monitors"
          badge={
            <span className="flex items-center gap-1.5 rounded bg-emerald-500/10 border border-emerald-500/30 px-2 py-0.5 font-mono text-[0.68rem] text-emerald-300">
              <CheckCircle2 className="size-3" />
              NO BLOCKED STATES
            </span>
          }
        />
        <div className="p-4 text-center text-xs font-mono text-[#7a8292]">
          Execution healthy. No active errors, policy blocks, or escalation traps.
        </div>
      </section>
    )
  }

  return (
    <section
      aria-label="Errors and Blocked States Alert Panel"
      className={`rounded-lg border border-rose-500/40 bg-[#161217] text-[#f0f3f8] overflow-hidden shadow-lg ${className}`}
    >
      <SectionHeader
        icon={<AlertOctagon className="size-4 text-rose-400" />}
        title="Escalated Blocked State"
        subtitle={`Error code: ${errorInfo.code}`}
        badge={
          <span
            role="alert"
            className="flex items-center gap-1.5 rounded bg-rose-500/20 border border-rose-500/50 px-2.5 py-0.5 font-mono text-xs font-bold text-rose-300 uppercase tracking-wider"
          >
            <AlertTriangle className="size-3.5" />
            {errorInfo.reason.replace("_", " ")}
          </span>
        }
      />

      <div className="p-4 space-y-4 font-mono text-xs">
        {/* Error Overview Message */}
        {(() => {
          const exp = explicar(errorInfo.code, { detalle: errorInfo.message })
          return (
            <div className="rounded border border-rose-500/30 bg-rose-500/10 p-3 text-rose-200">
              <div className="flex items-center justify-between text-[0.68rem] text-rose-300/80 uppercase">
                <span>Diagnóstico</span>
                <span>{formatTimestamp(errorInfo.occurred_at)}</span>
              </div>
              <p className="mt-1.5 font-bold text-sm text-rose-100 leading-snug">
                {exp.titulo}
              </p>
              <p className="mt-1 text-xs text-rose-200/90 leading-relaxed">
                {exp.detalle}
              </p>
              {exp.queHacer ? (
                <p className="mt-2 text-xs font-semibold text-rose-300">
                  Qué hacer: {exp.queHacer}
                </p>
              ) : null}
              <details className="mt-2 text-[0.7rem] text-rose-300/80 cursor-pointer">
                <summary className="hover:text-rose-200">Detalles técnicos</summary>
                <div className="mt-1 font-mono text-[11px] text-rose-300 bg-rose-950/40 p-2 rounded break-words">
                  {errorInfo.message}
                  <span className="block mt-0.5 text-rose-400">Código: {errorInfo.code}</span>
                </div>
              </details>
              {errorInfo.exit_code !== undefined && (
                <div className="mt-2 text-[0.7rem] text-rose-300">
                  Process Exit Code: <span className="font-bold">{errorInfo.exit_code}</span>
                </div>
              )}
            </div>
          )
        })()}

        {/* Stderr / Stacktrace Snippet */}
        {errorInfo.stderr_snippet && (
          <div>
            <div className="text-[0.68rem] text-[#8c94a4] uppercase mb-1 flex items-center gap-1">
              <Terminal className="size-3" />
              Captured Stderr / Process Trace
            </div>
            <CodeBlock
              title="Process Traceback"
              code={errorInfo.stderr_snippet}
              language="bash"
              maxHeight="12rem"
            />
          </div>
        )}

        {/* Actionable Recovery Triggers */}
        {errorInfo.recovery_options.length > 0 && (
          <div className="border-t border-[#26202c] pt-3">
            <div className="text-[0.7rem] uppercase tracking-wider text-[#9ba3b4] mb-2 flex items-center gap-1.5">
              <LifeBuoy className="size-3.5 text-blue-400" />
              Operator Recovery Options
            </div>

            <div className="flex flex-wrap gap-2">
              {errorInfo.recovery_options.map((opt) => (
                <button
                  key={opt.action}
                  type="button"
                  disabled={isBusy}
                  onClick={() => onExecuteRecovery?.(opt.action)}
                  className={`inline-flex items-center gap-1.5 rounded border px-3 py-1.5 text-xs font-mono font-medium transition-colors focus-visible:outline-2 ${
                    opt.destructive
                      ? "border-rose-500/40 bg-rose-500/20 text-rose-300 hover:bg-rose-500/30 focus-visible:outline-rose-500"
                      : "border-blue-500/40 bg-blue-500/20 text-blue-200 hover:bg-blue-500/30 focus-visible:outline-blue-500"
                  }`}
                >
                  {opt.action === "retry_attempt" ? (
                    <RotateCcw className="size-3.5" />
                  ) : opt.action === "override_approve" ? (
                    <CheckCircle2 className="size-3.5" />
                  ) : (
                    <ArrowRight className="size-3.5" />
                  )}
                  <span>{opt.label}</span>
                </button>
              ))}
            </div>
          </div>
        )}
      </div>
    </section>
  )
}
