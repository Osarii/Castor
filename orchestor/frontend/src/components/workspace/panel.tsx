import { useId } from "react"
import { cn } from "@/lib/utils"

export function Panel({ title, action, children, className, id }: { title: string; action?: React.ReactNode; children: React.ReactNode; className?: string; id?: string }) {
  const headingId = useId()
  return (
    <section id={id} aria-labelledby={headingId} className={cn("rounded-lg border border-ink/15 bg-sheet", className)}>
      <div className="flex items-center justify-between gap-3 border-b border-ink/10 px-4 py-3">
        <h2 id={headingId} className="type-title text-[1.15rem]">
          {title}
        </h2>
        {action}
      </div>
      <div className="p-4">{children}</div>
    </section>
  )
}

export function Empty({ children }: { children: React.ReactNode }) {
  return <div className="rounded-md border border-dashed border-ink/25 p-4 text-sm text-ink-soft">{children}</div>
}

const STATUS_STYLE: Record<string, string> = {
  PENDING: "border-ink/25 text-ink-soft",
  PROVISIONING: "border-cobalt/50 text-cobalt",
  AWAITING_INFERENCE_APPROVAL: "border-gate bg-gate/12 text-gate-ink",
  APPROVED: "border-cobalt/50 text-cobalt",
  INTEGRATING: "border-cobalt/50 text-cobalt",
  APPLIED: "border-ok/50 bg-ok/8 text-ok",
  BLOCKED_RECOVERY: "border-alert/50 bg-alert/6 text-alert",
  BLOCKED: "border-gate bg-gate/12 text-gate-ink",
  UNAVAILABLE: "border-alert/50 text-alert",
  VERIFIED: "border-ok/50 text-ok",
}

export function StatusTag({ status, className }: { status: string; className?: string }) {
  return (
    <span translate="no" className={cn("type-data inline-flex items-center rounded-sm border px-1.5 py-0.5 text-[0.72rem] leading-tight", STATUS_STYLE[status] ?? "border-ink/25 text-ink-soft", className)}>
      {status}
    </span>
  )
}

export function Sha({ label, value, title }: { label: string; value: string | null | undefined; title?: string }) {
  return (
    <div className="flex min-w-0 items-baseline justify-between gap-3 py-1.5">
      <dt className="shrink-0 text-sm text-ink-soft">{label}</dt>
      <dd translate="no" className="type-data m-0 min-w-0 truncate" title={title ?? value ?? undefined}>
        {value ? value.slice(0, 16) : "—"}
      </dd>
    </div>
  )
}
