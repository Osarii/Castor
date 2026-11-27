# Uso de IA en la barra superior

Inspiración visual: la «isla de uso» de [Muelle](https://github.com/crafter-station/Muelle) (MIT). La implementación de Quimera usa sus propios componentes y fuentes de datos.

## Cómo obtiene Muelle los datos

En `apps/dock/src/usage.rs`, Muelle detecta procesos de clientes activos y refresca cada cinco minutos mediante un trabajador. `menubar.rs` dibuja la píldora, los anillos y el panel a partir de ventanas de cuota (`used_percent`, duración y reinicio). Los tipos de configuración están en `crates/muelle-config`; los iconos compartidos, en `crates/muelle-shell`.

| Proveedor | Fuente que usa Muelle | Decisión en Quimera |
| --- | --- | --- |
| Claude | Lee `CLAUDE_CONFIG_DIR/.credentials.json` o `~/.claude/.credentials.json`, extrae `claudeAiOauth.accessToken` y llama `https://api.anthropic.com/api/oauth/usage`. | No disponible: requiere leer una credencial y consultar una API de sesión no documentada para este uso. |
| Codex | Lee `CODEX_HOME/auth.json` o `~/.codex/auth.json` y llama `https://chatgpt.com/backend-api/wham/usage`; como respaldo escanea archivos JSONL de sesiones en `sessions/` y `archived_sessions/`. | Usar únicamente el comando existente `limites_codex`, que pregunta a `codex app-server` por `account/rateLimits/read`. |
| OpenCode Go | Usa `OPENCODE_API_KEY` o `opencode/auth.json` y consulta `https://opencode.ai/zen/go/v1/usage`. | No disponible: Quimera no dispone de una vía oficial de CLI para esa cuota. |
| Z.ai | Usa `ZAI_API_KEY` / `ZHIPU_API_KEY` o claves de `opencode/auth.json` y consulta endpoints de monitor de uso. | No disponible por la misma razón. |
| Gemini CLI | Lee `~/.gemini/oauth_creds.json` y llama `cloudcode-pa.googleapis.com/v1internal:loadCodeAssist` y `v1internal:retrieveUserQuota`. | No disponible: credencial y API interna. |
| Antigravity | Lee `~/.gemini/antigravity/daemon/hub_*.json` para obtener puerto y `csrfToken`; consulta el servicio local `exa.language_server_pb.LanguageServerService` (incluso con certificados no verificados). | No disponible: token de sesión, protocolo privado y verificación TLS desactivada. |

Leer esos archivos expondría tokens reutilizables o datos de sesiones; consultar los servicios privados podría usar la identidad de la persona fuera de la interfaz oficial. Para añadir esos proveedores haría falta una consulta de cuota documentada en el CLI respectivo, sin leer secretos ni ejecutar modelos. Hasta entonces Quimera no muestra porcentajes para ellos. Los recibos locales del panel **Consumo** describen llamadas y tokens, pero no revelan qué porcentaje de la suscripción queda.

`limites_codex` ya ejecuta `codex app-server` fuera del hilo de interfaz, limita la espera a 20 segundos y mata y espera al hijo al terminar. La isla consulta en diferido, cada cinco minutos como máximo mientras la ventana está visible, y al pulsar «Actualizar». Nunca llama a un modelo. Si el CLI no devuelve una cifra válida, presenta «Sin dato».
