import React, { useEffect, useMemo, useRef, useState } from "react"
import {
  Activity,
  ArrowDownCircle,
  ChevronDown,
  ChevronRight,
  Clock,
  Filter,
  Search,
} from "lucide-react"
import { SEVERITY_CONFIG, formatDuration, formatShortSha, formatTimestamp } from "./constants"
import type { TimelineEvent } from "./types"
import { CodeBlock } from "./ui/CodeBlock"
import { SectionHeader } from "./ui/SectionHeader"

export interface LiveEventTimelineProps {
  events: TimelineEvent[]
  isLive?: boolean
  selectedEventId?: string | null
  onSelectEvent?: (event: TimelineEvent) => void
  maxHeight?: string
  className?: string
}

export const LiveEventTimeline: React.FC<LiveEventTimelineProps> = ({
  events,
  isLive = true,
  selectedEventId,
  onSelectEvent,
  maxHeight = "24rem",
  className = "",
}) => {
  const [filterSeverity, setFilterSeverity] = useState<string>("ALL")
  const [searchQuery, setSearchQuery] = useState("")
  const [expandedEventIds, setExpandedEventIds] = useState<Set<string>>(new Set())
  const [autoScroll, setAutoScroll] = useState(true)
  const bottomRef = useRef<HTMLDivElement>(null)

  // Auto-scroll to bottom on new events if autoScroll is enabled
  useEffect(() => {
    if (autoScroll && bottomRef.current && typeof bottomRef.current.scrollIntoView === "function") {
      bottomRef.current.scrollIntoView({ behavior: "smooth" })
    }
  }, [events.length, autoScroll])

  const toggleExpand = (id: string, e: React.MouseEvent) => {
    e.stopPropagation()
    setExpandedEventIds((prev) => {
      const next = new Set(prev)
      if (next.has(id)) next.delete(id)
      else next.add(id)
      return next
    })
  }

  const filteredEvents = useMemo(() => {
    return events.filter((ev) => {
      if (filterSeverity !== "ALL" && ev.severity !== filterSeverity) return false
      if (searchQuery.trim()) {
        const q = searchQuery.toLowerCase()
        const matchType = ev.type.toLowerCase().includes(q)
        const matchSummary = ev.summary.toLowerCase().includes(q)
        const matchActor = ev.actor.toLowerCase().includes(q)
        if (!matchType && !matchSummary && !matchActor) return false
      }
      return true
    })
  }, [events, filterSeverity, searchQuery])

  return (
    <section
      aria-label="Live Event Timeline"
      className={`rounded-lg border border-[#252834] bg-[#12141c] text-[#f0f3f8] overflow-hidden flex flex-col ${className}`}
    >
      <SectionHeader
        icon={<Activity className="size-4" />}
        title="Live Event Timeline"
        subtitle={`${events.length} domain events recorded`}
        badge={
          isLive ? (
            <span className="flex items-center gap-1.5 rounded bg-emerald-500/10 px-2 py-0.5 font-mono text-[0.68rem] text-emerald-300 border border-emerald-500/30">
              <span className="size-1.5 rounded-full bg-emerald-400 animate-pulse" />
              STREAM ACTIVE
            </span>
          ) : (
            <span className="rounded bg-zinc-800 px-2 py-0.5 font-mono text-[0.68rem] text-zinc-400 border border-zinc-700/50">
              STREAM PAUSED
            </span>
          )
        }
        actions={
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => setAutoScroll(!autoScroll)}
              className={`flex items-center gap-1 rounded border px-2 py-1 font-mono text-[0.68rem] transition-colors ${
                autoScroll
                  ? "border-blue-500/40 bg-blue-500/15 text-blue-300"
                  : "border-[#252834] bg-[#1a1d26] text-[#8c94a4] hover:text-[#d6d9e0]"
              }`}
              title="Toggle auto-scroll on new events"
            >
              <ArrowDownCircle className="size-3" />
              <span>Auto-scroll</span>
            </button>
          </div>
        }
      />

      {/* Filter and Search Bar */}
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[#20232e] bg-[#151722] px-3 py-2 text-xs font-mono">
        <div className="flex items-center gap-1.5">
          <Filter className="size-3 text-[#7a8292]" />
          <span className="text-[0.68rem] uppercase text-[#7a8292]">Severity:</span>
          {(["ALL", "info", "success", "warning", "error"] as const).map((sev) => (
            <button
              key={sev}
              type="button"
              onClick={() => setFilterSeverity(sev)}
              className={`rounded px-1.5 py-0.5 text-[0.68rem] uppercase transition-colors ${
                filterSeverity === sev
                  ? "bg-[#252a39] text-[#f0f3f8] font-bold"
                  : "text-[#7a8292] hover:text-[#d6d9e0]"
              }`}
            >
              {sev}
            </button>
          ))}
        </div>

        <div className="relative flex items-center min-w-44">
          <Search className="size-3 absolute left-2 text-[#616878]" />
          <input
            type="text"
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            placeholder="Search events, actor..."
            className="w-full rounded border border-[#252834] bg-[#0e1017] pl-7 pr-2 py-1 text-xs text-[#f0f3f8] placeholder:text-[#525866] focus:border-blue-500 focus:outline-none"
          />
        </div>
      </div>

      {/* Timeline Event Stream */}
      <div
        className="overflow-y-auto divide-y divide-[#1e212b] p-2"
        style={{ maxHeight }}
        role="feed"
        aria-label="Stream of operational events"
      >
        {filteredEvents.length === 0 ? (
          <div className="p-6 text-center text-xs font-mono text-[#7a8292]">
            No domain events match current filters.
          </div>
        ) : (
          filteredEvents.map((ev) => {
            const isExpanded = expandedEventIds.has(ev.event_id)
            const isSelected = selectedEventId === ev.event_id
            const sevCfg = SEVERITY_CONFIG[ev.severity] || SEVERITY_CONFIG.neutral

            return (
              <article
                key={ev.event_id}
                onClick={() => onSelectEvent?.(ev)}
                className={`group rounded p-2 text-xs font-mono transition-colors cursor-pointer ${
                  isSelected
                    ? "bg-[#1c2233] border border-blue-500/50"
                    : "hover:bg-[#161922]"
                }`}
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="flex items-start gap-2 min-w-0">
                    <button
                      type="button"
                      onClick={(e) => toggleExpand(ev.event_id, e)}
                      className="mt-0.5 text-[#7a8292] hover:text-[#d6d9e0]"
                      aria-label={isExpanded ? "Collapse event payload" : "Expand event payload"}
                    >
                      {isExpanded ? (
                        <ChevronDown className="size-3.5" />
                      ) : (
                        <ChevronRight className="size-3.5" />
                      )}
                    </button>

                    <div className="space-y-1 min-w-0">
                      <div className="flex flex-wrap items-center gap-1.5 text-[0.7rem]">
                        <span className="text-[#596070] font-semibold">#{ev.seq}</span>
                        <span className="text-[#7a8292]">{formatTimestamp(ev.ts)}</span>
                        <span
                          className={`rounded border px-1.5 py-0.2 text-[0.65rem] font-bold uppercase tracking-wider ${sevCfg.badge}`}
                        >
                          {ev.type}
                        </span>
                        <span className="rounded bg-zinc-800/80 px-1.5 py-0.2 text-[0.65rem] text-[#b5bcc9]">
                          {ev.actor}
                        </span>
                        {ev.duration_ms !== undefined && (
                          <span className="flex items-center gap-0.5 text-[#7a8292] text-[0.65rem]">
                            <Clock className="size-2.5" />
                            {formatDuration(ev.duration_ms)}
                          </span>
                        )}
                        {ev.artifact_sha && (
                          <span className="text-[#64748b] text-[0.65rem]">
                            sha:{formatShortSha(ev.artifact_sha)}
                          </span>
                        )}
                      </div>

                      <p className="text-[#d6d9e0] leading-snug break-words">
                        {ev.summary}
                      </p>

                      {ev.details && (
                        <p className="text-[0.7rem] text-[#8c94a4] break-words">
                          {ev.details}
                        </p>
                      )}
                    </div>
                  </div>
                </div>

                {/* Expanded Payload / Artifact Inspector */}
                {isExpanded && ev.payload && (
                  <div className="mt-2.5 pl-6">
                    <CodeBlock
                      title={`Event Payload (ID: ${ev.event_id})`}
                      code={JSON.stringify(ev.payload, null, 2)}
                      language="json"
                      maxHeight="12rem"
                    />
                  </div>
                )}
              </article>
            )
          })
        )}
        <div ref={bottomRef} />
      </div>
    </section>
  )
}
