import HalftoneWordmarkFooter from "@/components/ui/halftone-wordmark-footer"

const ARCHIVO = '"Archivo Variable", "Helvetica Neue", Arial, sans-serif'

export function SiteFooter() {
  return (
    <HalftoneWordmarkFooter
      wordmark="osarii"
      label="OSARII"
      meta="ORCHESTOR, director multiagente local"
      fontFamily={ARCHIVO}
      fontStretch="expanded"
      monoFamily={ARCHIVO}
      height="clamp(400px, 44vw, 600px)"
    />
  )
}
