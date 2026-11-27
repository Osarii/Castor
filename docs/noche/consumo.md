# Consumo por llamada

Consultado el 2026-11-27 sin ejecutar agentes. `codex exec --help` confirma `--json`; `claude --help` y `agy --help` confirman sus formatos JSON. Las solicitudes de `fiber-rs` ya pedían esos formatos. El problema visible era que la evidencia antigua no guardaba `uso`, y el panel exigía precios manuales por proveedor.

| CLI | Formato usado | Uso exacto | Modelo |
| --- | --- | --- | --- |
| Codex | `exec --json`, evento `turn.completed.usage` | `input_tokens`, `output_tokens`, `cached_input_tokens`, `cache_write_input_tokens`. Se resta la caché de entrada para no contarla dos veces. | Solo si `-m` lo fijó; el evento final no lo identifica. `--ephemeral` impide recuperar su sesión. |
| Claude | `-p --output-format json`, objeto `result.usage` | `input_tokens`, `output_tokens`, `cache_read_input_tokens`, `cache_creation_input_tokens`. | `--model` o un único identificador en `modelUsage`; con varios modelos queda sin dato. |
| Antigravity/agy | `-p --output-format stream-json`, evento `result.result.usage` | `input_tokens`, `output_tokens`, `cache_read_tokens`, `cache_write_tokens` si existe. | `--model` o `result.model` si el CLI lo emite. Los registros locales inspeccionados no lo incluían. |

El recibo nuevo guarda modelo explícito o reportado, fecha y cuatro métricas. El panel lee la evidencia al abrirse y mientras permanece visible. También recupera datos de llamadas antiguas cuando el registro `objetivos-actividad/<misión>.jsonl` contiene un evento final estructurado asociable a un recibo por agente y rol; no convierte ausencias en cero. La planificación por fases, que se invoca fuera del ejecutor de misiones, guarda un recibo compacto en `consumo-directo/` sin conversación. El chat ordinario es determinista y no llama a un CLI.

Los precios son estimaciones de API en USD por millón de tokens, con tabla fechada en el código y edición local opcional por ID exacto. Fuentes: [Claude](https://platform.claude.com/docs/en/about-claude/pricing), [OpenAI](https://developers.openai.com/api/docs/pricing), [Gemini](https://ai.google.dev/gemini-api/docs/pricing). Un modelo desconocido queda «sin precio». Las suscripciones no se cobran así.

Sin verificar con una llamada real: presencia de modelo en versiones nuevas de Codex/AGY, uso en errores o cancelaciones, y semántica de caché de AGY cuando `cache_read_tokens` sea distinto de cero. Las pruebas usan muestras sintéticas de los tres formatos; no se consumió cuota.
