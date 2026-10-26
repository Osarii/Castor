import React from "react"
import { explicar, type Gravedad } from "@/lib/explicar"
import { cn } from "@/lib/utils"

export interface ErrorHumanoProps {
  codigo: string
  contexto?: { agente?: string; fase?: string; detalle?: unknown; gravedad?: Gravedad }
  className?: string
  compact?: boolean
}

export const ErrorHumano: React.FC<ErrorHumanoProps> = ({
  codigo,
  contexto,
  className,
  compact = false,
}) => {
  const exp = explicar(codigo, contexto)
  const isError = exp.gravedad === "error"
  const isAviso = exp.gravedad === "aviso"
  const isExito = exp.gravedad === "exito"

  const toneClass = isError
    ? "text-alert border-alert/30 bg-alert/10"
    : isAviso
    ? "text-gate-ink border-gate/30 bg-gate/10"
    : isExito
    ? "text-ok border-ok/30 bg-ok/10"
    : "text-ink border-white/10 bg-sheet/40"

  const textTone = isError ? "text-alert" : isAviso ? "text-gate" : isExito ? "text-ok" : "text-ink"

  if (compact) {
    return (
      <div className={cn("inline-flex items-center gap-2 max-w-full text-xs", className)}>
        <span className={cn("font-semibold truncate", textTone)} title={exp.detalle}>
          {exp.titulo}
        </span>
        <details className="inline-flex items-center text-[11px] text-ink-soft cursor-pointer shrink-0">
          <summary className="hover:text-ink">Detalles técnicos</summary>
          <span className="font-mono text-[10px] ml-1 text-ink-soft">{exp.codigo ?? codigo}</span>
        </details>
      </div>
    )
  }

  return (
    <div className={cn("flex flex-col gap-1.5 p-3 rounded-xl border text-xs", toneClass, className)}>
      <div className="flex flex-wrap items-center justify-between gap-1">
        <strong className={cn("font-semibold", textTone)}>{exp.titulo}</strong>
        <details className="text-[11px] text-ink-soft cursor-pointer">
          <summary className="hover:text-ink">Detalles técnicos</summary>
          <span className="font-mono text-[10px] ml-1 text-ink-soft">{exp.codigo ?? codigo}</span>
        </details>
      </div>
      <p className="m-0 text-ink-soft leading-relaxed">{exp.detalle}</p>
      {exp.queHacer ? (
        <p className="m-0 text-cobalt font-medium pt-1">
          <strong>Qué hacer:</strong> {exp.queHacer}
        </p>
      ) : null}
    </div>
  )
}
