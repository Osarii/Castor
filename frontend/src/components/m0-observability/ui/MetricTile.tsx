import React from "react"

interface MetricTileProps {
  label: string
  value: React.ReactNode
  subtext?: React.ReactNode
  badge?: React.ReactNode
  tone?: "default" | "warning" | "alert" | "success" | "accent"
  icon?: React.ReactNode
  className?: string
}

const TONE_CLASSES = {
  default: "border-[#252834] bg-[#14161e] text-[#f0f3f8]",
  warning: "border-amber-500/30 bg-amber-500/5 text-amber-200",
  alert: "border-rose-500/30 bg-rose-500/5 text-rose-200",
  success: "border-emerald-500/30 bg-emerald-500/5 text-emerald-200",
  accent: "border-blue-500/30 bg-blue-500/5 text-blue-200",
}

export const MetricTile: React.FC<MetricTileProps> = ({
  label,
  value,
  subtext,
  badge,
  tone = "default",
  icon,
  className = "",
}) => {
  return (
    <div
      className={`rounded-md border p-3 flex flex-col justify-between transition-colors ${TONE_CLASSES[tone]} ${className}`}
    >
      <div className="flex items-center justify-between gap-2 text-[0.72rem] font-mono text-[#8c94a4] uppercase tracking-wider">
        <span className="flex items-center gap-1.5 truncate">
          {icon && <span className="opacity-70">{icon}</span>}
          {label}
        </span>
        {badge}
      </div>

      <div className="mt-1.5 flex items-baseline justify-between gap-2">
        <div className="font-mono text-lg font-semibold tracking-tight text-[#f0f3f8] truncate">
          {value}
        </div>
      </div>

      {subtext && (
        <div className="mt-1 text-[0.7rem] text-[#8c94a4] font-mono truncate">
          {subtext}
        </div>
      )}
    </div>
  )
}
