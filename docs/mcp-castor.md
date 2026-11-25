# Servidor MCP de Castor

`castor-mcp` expone objetivos y resultados de Fiber por MCP sobre stdio. Compílalo desde `prototipo/fiber-rs` con `cargo build --bin castor-mcp`. Regístralo en Codex:

```sh
CASTOR_DATA_DIR=/ruta/a/datos codex mcp add castor -- /ruta/al/target/debug/castor-mcp
```

El servidor acepta `CASTOR_DATA_DIR` o `ORCHESTOR_DATA_DIR`; si faltan, termina con un error en stderr. Para habilitar escrituras, define `CASTOR_MCP_PERMITIR_ESCRITURA=1` en el entorno del servidor. En otro caso las herramientas de escritura fallan de forma explícita. `objetivo_continuar` y `tarea_aprobar` requieren `confirmado: true`.

## Herramientas

| Herramienta | Argumentos | Uso |
|---|---|---|
| `objetivos_listar` | ninguno | Estado de objetivos y tareas |
| `objetivo_estado` | `id` UUID | Estado y detalle de un objetivo |
| `fase_resultado` | `run_id` UUID | Estado, reason, archivos cambiados, diffs y capturas |
| `actividad_corrida` | `mision`, `desde` opcional | Eventos de actividad desde el índice indicado |
| `objetivo_crear` | argumentos de `NuevoObjetivo` (`solicitud_id`, `titulo`, `tareas`; política opcional) | Crea un objetivo pausado |
| `objetivo_continuar` | `id`, `confirmado: true` | Reanuda y puede consumir cuota |
| `objetivo_pausar` | `id` | Pausa |
| `objetivo_cancelar` | `id` | Cancela |
| `tarea_aprobar` | `id`, `tarea`, `confirmado: true` | Aprueba una tarea y puede consumir cuota |
| `integracion_confirmar` | `id`, `tarea`, `base_commit` | Confirma integración |

Las consultas leen JSON/JSONL directamente y no adquieren el lock exclusivo del almacén. El almacén escribe JSON mediante reemplazo atómico; por tanto se observa el documento anterior o el nuevo completo. Las escrituras delegan el intento de lock a `autonomia::comando`, cuyo lock `create_new` falla rápido si la app u otro trabajador lo tiene abierto. Para creación, el servidor usa `EjecutorFailClosed`: no lanza agentes reales.

Mensajes JSON-RPC se intercambian una línea por mensaje. La entrada está limitada a 256 KiB. No se expone caché de fases previstas porque no se encontró función reutilizable de lectura. `recuperar_ultima` tampoco se expone porque esa acción no existe en esta rama. No se implementaron herramientas generales de reporte ni consultas ajenas a las solicitadas.
