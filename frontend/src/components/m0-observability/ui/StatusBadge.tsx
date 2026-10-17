import React from "react"
import { OPERATION_STATE_CONFIG } from "../constants"
import type { M0OperationState } from "../types"

interface StatusBadgeProps {
  status: M0OperationState | string
  size?: "sm" | "md"
  showDot?: boolean
  className?: string
}

export const StatusBadge: React.FC<StatusBadgeProps> = ({
  status,
  size = "md",
  showDot = true,
  className = "",
}) => {
  const config = OPERATION_STATE_CONFIG[status as M0OperationState]

  if (!config) {
    return (
      <span
        className={`inline-flex items-center gap-1.5 rounded border border-zinc-700/50 bg-zinc-800/60 font-mono text-zinc-300 ${
          size === "sm" ? "px-1.5 py-0.5 text-[0.68rem]" : "px-2 py-0.5 text-xs"
        } ${className}`}
      >
        {status}
      </span>
    )
  }

  return (
    <span
      role="status"
      aria-label={`Operation state: ${config.label}`}
      className={`inline-flex items-center gap-1.5 rounded font-mono font-medium tracking-wide uppercase border ${
        config.badgeClass
      } ${size === "sm" ? "px-1.5 py-0.5 text-[0.68rem]" : "px-2.5 py-1 text-xs"} ${className}`}
    >
      {showDot && (
        <span
          className={`size-1.5 rounded-full shrink-0 ${config.dotClass}`}
          aria-hidden="true"
        />
      )}
      <span>{config.label}</span>
    </span>
  )
}
