# Contrato para Gravity

El servidor embebe dist/ tal cual con go:embed, sin ejecutar ningún build.
Entrega aquí el HTML y sus archivos estáticos, con rutas relativas al mismo origen.
Los cambios de dist/ requieren recompilar cmd/servidor.

El contrato HTTP es [../api/openapi.yaml](../api/openapi.yaml).
POST /search y GET /health tienen prioridad sobre los archivos estáticos.

Todas las respuestas usan esta CSP:

    default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'; connect-src 'self'; frame-ancestors 'none'

Usa scripts y estilos en archivos locales separados: la CSP no permite código inline,
CDN, fuentes externas ni conexiones directas a Ollama. Las imágenes pueden ser locales o data URLs.
