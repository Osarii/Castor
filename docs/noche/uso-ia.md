# Uso de IA en la barra superior

La isla de la barra muestra Codex, Claude y los dos grupos de Antigravity con porcentaje usado y anillo. El panel muestra una tarjeta por grupo, ventana de 5 horas, cuota semanal y reinicio cuando el CLI lo informa de forma reconocible. La interfaz usa los tokens de color de Quimera e iconos propios.

| Proveedor | Comando oficial | Lectura |
| --- | --- | --- |
| Codex | `codex app-server`, `account/rateLimits/read` | Implementación existente `limites_codex`. |
| Claude Code ≥ 2.1.312 | `claude -p "/usage" --output-format json --no-session-persistence` | `result` de `local_command=usage` y `num_turns=0`; sesión y semana. |
| Antigravity agy ≥ 1.5.18 | `agy -p "/usage" --output-format json` | `command.name=usage` y `num_turns=0`; Gemini y Claude/GPT separados. `remaining_fraction` se convierte a porcentaje usado. |

Claude se inicia en un directorio temporal con `--safe-mode --strict-mcp-config --tools "" --permission-prompts none` para omitir personalizaciones, hooks, MCP y herramientas. Ambos CLI reciben stdin cerrado. Antes de consultar se comprueba `--version`; una versión anterior o desconocida se rechaza. Si una respuesta indica turnos o un comando distinto de `usage`, el proveedor queda desactivado durante el resto del proceso. No se leen credenciales ni se llaman APIs directamente. No se conserva ni expone la respuesta cruda.

Las consultas se hacen fuera del hilo de interfaz y de forma independiente. La salida se limita a 64 KiB, el tiempo a 12 segundos y cada hijo se mata y espera al terminar. Solo hay una consulta simultánea por proveedor. La isla inicia la primera consulta en diferido y repite como máximo cada cinco minutos mientras está visible; «Actualizar» permite una consulta manual. Un formato desconocido se presenta como «Sin dato». El reinicio 1970 de Antigravity se omite.

La compatibilidad con cambios futuros en las salidas de los CLI se decide conservadoramente: si dejan de reconocer la versión o el formato, aparecerá «Sin dato» hasta actualizar el analizador. No se ejecutaron consultas reales a modelos durante esta implementación.
