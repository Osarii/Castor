import React, { useState } from "react"
import { Check, Copy } from "lucide-react"

interface CodeBlockProps {
  code: string
  language?: string
  maxHeight?: string
  showLineNumbers?: boolean
  className?: string
  title?: string
}

export const CodeBlock: React.FC<CodeBlockProps> = ({
  code,
  language = "text",
  maxHeight = "16rem",
  showLineNumbers = false,
  className = "",
  title,
}) => {
  const [copied, setCopied] = useState(false)

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(code)
      setCopied(true)
      setTimeout(() => setCopied(false), 2000)
    } catch {
      // Fallback
    }
  }

  const lines = code.trim().split("\n")

  return (
    <div className={`rounded border border-[#252834] bg-[#0c0d12] text-[#d6d9e0] font-mono text-xs overflow-hidden ${className}`}>
      {(title || language) && (
        <div className="flex items-center justify-between border-b border-[#20232b] bg-[#12141a] px-3 py-1.5 text-[0.7rem] text-[#8c94a4]">
          <div className="flex items-center gap-2">
            <span className="font-semibold text-[#b5bcc9]">{title || language}</span>
          </div>
          <button
            type="button"
            onClick={handleCopy}
            className="flex items-center gap-1 rounded px-1.5 py-0.5 hover:bg-[#1f222b] hover:text-[#f0f3f8] transition-colors focus-visible:outline-2 focus-visible:outline-blue-500"
            aria-label="Copy code snippet to clipboard"
          >
            {copied ? (
              <>
                <Check className="size-3 text-emerald-400" />
                <span className="text-emerald-400">Copied</span>
              </>
            ) : (
              <>
                <Copy className="size-3" />
                <span>Copy</span>
              </>
            )}
          </button>
        </div>
      )}

      <div
        className="p-3 overflow-auto font-mono text-[0.75rem] leading-relaxed select-text"
        style={{ maxHeight }}
      >
        {showLineNumbers ? (
          <table className="border-collapse w-full">
            <tbody>
              {lines.map((line, idx) => (
                <tr key={idx} className="hover:bg-white/[0.02]">
                  <td className="w-8 pr-3 text-right select-none text-[#525866] font-mono text-[0.7rem] align-top">
                    {idx + 1}
                  </td>
                  <td className="whitespace-pre font-mono text-[#d6d9e0] align-top">{line}</td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <pre className="whitespace-pre-wrap font-mono text-[#d6d9e0]">{code}</pre>
        )}
      </div>
    </div>
  )
}
