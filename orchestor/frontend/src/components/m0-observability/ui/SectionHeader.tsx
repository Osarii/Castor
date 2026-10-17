import React from "react"

interface SectionHeaderProps {
  title: string
  subtitle?: string
  icon?: React.ReactNode
  badge?: React.ReactNode
  actions?: React.ReactNode
  className?: string
}

export const SectionHeader: React.FC<SectionHeaderProps> = ({
  title,
  subtitle,
  icon,
  badge,
  actions,
  className = "",
}) => {
  return (
    <div
      className={`flex flex-wrap items-center justify-between gap-3 border-b border-[#232733] bg-[#141720] px-4 py-2.5 ${className}`}
    >
      <div className="flex items-center gap-2.5 min-w-0">
        {icon && <span className="text-[#8c94a4] shrink-0">{icon}</span>}
        <div className="min-w-0">
          <div className="flex items-center gap-2">
            <h3 className="font-sans text-xs font-semibold uppercase tracking-wider text-[#e6e9f0] truncate">
              {title}
            </h3>
            {badge}
          </div>
          {subtitle && (
            <p className="text-[0.7rem] text-[#7a8292] font-mono truncate">{subtitle}</p>
          )}
        </div>
      </div>

      {actions && <div className="flex items-center gap-2 shrink-0">{actions}</div>}
    </div>
  )
}
