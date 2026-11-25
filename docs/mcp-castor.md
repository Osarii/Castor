# Servidor MCP de Castor

`castor-mcp` expone objetivos y resultados de Fiber por MCP sobre stdio. Compílalo desde `prototipo/fiber-rs` con `cargo build --bin castor-mcp`. Regístralo en Codex:

```sh
CASTOR_DATA_DIR=/ruta/a/datos codex mcp add castor -- /ruta/al/target/debug/castor-mcp
```

El servidor acepta `CASTOR_DATA_DIR` o `ORCHESTOR_DATA_DIR`; si faltan, termina con un error en stderr. Para habilitar escrituras, define `CASTOR_MCP_PERMITIR_ESCRITURA=1` en el entorno del servidor. En otro caso las herramientas de escritura fallan de forma explícita. `objetivo_continuar` y `tarea_aprobar` requieren `confirmado: true`. Las capturas usan su permiso independiente `CASTOR_MCP_PERMITIR_CAPTURA=1`.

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
| `tarea_recuperar_ultima` | `id`, `tarea` | Revisa el checkpoint y recupera una entrega parcial/fallida si las compuertas deterministas pasan; requiere `CASTOR_MCP_PERMITIR_ESCRITURA=1` |
| `captura_pantalla` | `objetivo`, `espera_ms` opcional, `ancho`/`alto` opcional, `etiqueta` opcional | Captura una ventana concreta de macOS o una URL local y devuelve PNG como bloque `image`; requiere `CASTOR_MCP_PERMITIR_CAPTURA=1` |

`captura_pantalla` acepta objetivos como `{"tipo":"ventana","app":"Castor"}` o `{"tipo":"url","url":"http://localhost:5173/","ancho":1280,"alto":800}`. Las URLs solo admiten `http`/`https` con host `localhost`, `127.0.0.1` o `[::1]`; `ancho` va de 320 a 3840, `alto` de 240 a 2400, `espera_ms` de 0 a 10000 y `etiqueta` solo admite `[a-z0-9_-]` hasta 40 caracteres. Se usa Chrome o Brave instalado en `/Applications`, en modo headless con perfil temporal y límite de 30 segundos. Las imágenes se guardan en `capturas-mcp/` dentro de la carpeta de datos, con permisos de directorio 0700; se conservan las 50 más recientes y PNG mayores de 5 MiB se devuelven solo como ruta.

En macOS, la captura de ventana obtiene `kCGWindowNumber` mediante JXA (`osascript` con CoreGraphics), filtra por nombre exacto del propietario y ventanas visibles de nivel normal, y elige la de mayor área. Después ejecuta `/usr/sbin/screencapture -l <windowID> -o -x`; nunca captura toda la pantalla. Si macOS deniega acceso, habilita Grabación de pantalla para el proceso/terminal que ejecuta `castor-mcp` en Ajustes del Sistema > Privacidad y seguridad > Grabación de pantalla. No se intenta omitir ese permiso.

Ejemplos de uso desde Codex:

```text
Usa captura_pantalla con objetivo {"tipo":"url","url":"http://127.0.0.1:5173/","ancho":1280,"alto":800}, etiqueta "inicio".
Usa captura_pantalla con objetivo {"tipo":"ventana","app":"Castor"}, espera_ms 500.
Usa tarea_recuperar_ultima con el id del objetivo y tarea "principal" (requiere escritura habilitada).
```

Los IDs `before_capture_id` y `after_capture_id` de `fase_resultado` se muestran si existen, pero `captura_fase` no está disponible: `fiber-rs` no tiene una ruta de lectura reutilizable al almacén de imágenes del módulo Diseño y los IDs guardados no señalan archivos accesibles aquí.

Las consultas leen JSON/JSONL directamente y no adquieren el lock exclusivo del almacén. El almacén escribe JSON mediante reemplazo atómico; por tanto se observa el documento anterior o el nuevo completo. Las escrituras delegan el intento de lock a `autonomia::comando`, cuyo lock `create_new` falla rápido si la app u otro trabajador lo tiene abierto. Para creación, el servidor usa `EjecutorFailClosed`: no lanza agentes reales.

Mensajes JSON-RPC se intercambian una línea por mensaje. La entrada está limitada a 256 KiB. No se expone caché de fases previstas porque no se encontró función reutilizable de lectura. No se implementaron herramientas generales de reporte ni consultas ajenas a las solicitadas.
