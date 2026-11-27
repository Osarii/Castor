# Servidor MCP de Quimera

`castor-mcp` expone objetivos y resultados de Fiber por MCP sobre stdio. Compílalo desde `prototipo/fiber-rs` con `cargo build --bin castor-mcp`. Regístralo en Codex:

```sh
CASTOR_DATA_DIR=/ruta/a/datos codex mcp add castor -- /ruta/al/target/debug/castor-mcp
```

El servidor acepta `CASTOR_DATA_DIR` o `ORCHESTOR_DATA_DIR`; si faltan, termina con un error en stderr. El MCP puede usar una carpeta de datos distinta de la app: mientras la app tenga abierta su carpeta, configura `CASTOR_DATA_DIR` a otra carpeta para el MCP.

El ejecutor predeterminado es `fail_closed`. Para habilitar ejecución real configura `CASTOR_MCP_EJECUTOR=real`, `CASTOR_MCP_PERMITIR_ESCRITURA=1` y `CASTOR_MCP_REPOS_PERMITIDOS=/ruta/absoluta/al/repo` (varias rutas separadas por `:` en macOS/Linux o `;` en Windows). Sin la confirmación de escritura, el servidor informa en `initialize` y `tools/list` que baja a `fail_closed`. En modo real no se puede crear un objetivo cuyo repo resuelto esté fuera de esas rutas. El motor conserva sus límites, aislamiento y compuertas. Ejecutar agentes consume sus cuotas. `objetivo_continuar` y `tarea_aprobar` requieren `confirmado: true`. Las capturas usan su permiso independiente `CASTOR_MCP_PERMITIR_CAPTURA=1`.

## Herramientas

| Herramienta | Argumentos | Uso |
|---|---|---|
| `objetivos_listar` | ninguno | Estado de objetivos y tareas |
| `objetivo_estado` | `id` UUID | Estado y detalle de un objetivo |
| `objetivo_esperar` | `id`, `timeout_s` opcional (1–120, predeterminado 30) | Espera un avance de la ejecución o devuelve el estado al vencer el plazo |
| `fase_resultado` | `run_id` UUID | Estado, reason, archivos cambiados, diffs y capturas |
| `actividad_corrida` | `mision`, `desde` opcional | Eventos de actividad desde el índice indicado |
| `objetivo_crear` | argumentos de `NuevoObjetivo` (`solicitud_id`, `titulo`, `tareas`; política opcional) | Crea un objetivo pausado |
| `objetivo_continuar` | `id`, `confirmado: true` | Reanuda y puede consumir cuota |
| `objetivo_pausar` | `id` | Pausa |
| `objetivo_cancelar` | `id` | Cancela |
| `tarea_aprobar` | `id`, `tarea`, `confirmado: true` | Aprueba una tarea y puede consumir cuota |
| `integracion_confirmar` | `id`, `tarea`, `base_commit` opcional | Sin `base_commit`, integra la rama de una fase verificada; con él, confirma el SHA integrado a mano |
| `fase_cancelar` | `id`, `tarea` | Cancela solo esa fase en curso |
| `fase_reejecutar` | `id`, `tarea`, `confirmado: true` | Tras un conflicto, descarta la rama y ejecuta la fase sobre el HEAD actual |
| `tarea_recuperar_ultima` | `id`, `tarea` | Revisa el checkpoint y recupera una entrega parcial/fallida si las compuertas deterministas pasan; requiere `CASTOR_MCP_PERMITIR_ESCRITURA=1` |
| `captura_pantalla` | `objetivo`, `espera_ms` opcional, `ancho`/`alto` opcional, `etiqueta` opcional | Captura una ventana concreta de macOS o una URL local y devuelve PNG como bloque `image`; requiere `CASTOR_MCP_PERMITIR_CAPTURA=1` |
| `ui_snapshot` | ninguno | Lee título, URL y referencias de elementos interactivos de la ventana de Quimera; requiere `CASTOR_MCP_PERMITIR_UI=1`. Las refs se asocian al DOM y duran mientras exista el elemento. |
| `ui_click` | `ref` | Desplaza y activa un elemento visible del snapshot. Si la referencia ya no existe o no está visible, solicita ejecutar otro `ui_snapshot`. |
| `ui_escribir` | `ref`, `texto`, `enviar` opcional | Escribe en inputs, textareas o contenido editable y dispara `input`/`change` (texto máximo 10000 bytes). Si la referencia ya no existe o no está visible, solicita ejecutar otro `ui_snapshot`. |
| `ui_tecla` | `tecla` | Envía una tecla o combinación (por ejemplo, `Control+n`, `⌘K`, `Shift+Tab`, `Alt+ArrowLeft`). Admite letras, dígitos, F1–F12, flechas, Enter, Tab, Escape, Backspace, Delete, Home, End, PageUp, PageDown y espacio. Alias: `ESC`→`Escape`, `Ctrl`→`Control`, `Cmd`/`Command`/`⌘`→`Meta`, `Return`→`Enter`, `Del`→`Delete`, `Space`→espacio. Máximo cuatro modificadores distintos; no admite modificadores repetidos. La normalización se implementa por separado en fiber-rs y src-tauri con las mismas reglas. |
| `ui_esperar` | `texto`, `timeout_ms` opcional (1–30000, predeterminado 5000) | Espera hasta que aparezca texto visible |
| `ui_texto` | ninguno | Lee el texto visible (máximo 128 KiB de respuesta MCP) |

`ui_tecla` construye eventos `keydown`, `keypress` y `keyup` con `key`, `code`, `keyCode`, `which`, modificadores, `location:0`, `cancelable:true` y `composed:true`, despachados directamente una vez desde `window` para alcanzar `svelte:window` en WKWebView sin depender del elemento que tenga foco. Las letras son teclas permitidas aunque un atajo concreto no esté asignado; una entrada fuera de la lista de teclas o los límites de modificadores devuelve un error descriptivo. Los eventos sintéticos tienen `isTrusted === false`; si un atajo futuro exige eventos confiables, el navegador no permite falsificarlos con `dispatchEvent`. Las acciones de referencia capturan errores JavaScript y devuelven un mensaje que solicita ejecutar `ui_snapshot` de nuevo.

Las seis herramientas UI requieren `CASTOR_MCP_PERMITIR_UI=1`. Leen `$CASTOR_DATA_DIR/ui-bridge.json` (`{"puerto":N,"token":"..."}`) y envían solicitudes HTTP solo a `127.0.0.1`, con token Bearer. El puente existe únicamente en builds debug de la app cuando `CASTOR_UI_BRIDGE=1`. Sin archivo de configuración, token correcto o permiso, las herramientas devuelven un error claro. Las conexiones tienen límites de tiempo y las respuestas se limitan a 128 KiB.

`captura_pantalla` acepta objetivos como `{"tipo":"ventana","app":"Quimera"}` o `{"tipo":"url","url":"http://localhost:5173/","ancho":1280,"alto":800}`. Las URLs solo admiten `http`/`https` con host `localhost`, `127.0.0.1` o `[::1]`; `ancho` va de 320 a 3840, `alto` de 240 a 2400, `espera_ms` de 0 a 10000 y `etiqueta` solo admite `[a-z0-9_-]` hasta 40 caracteres. Se usa Chrome o Brave instalado en `/Applications`, en modo headless con perfil temporal y límite de 30 segundos. Las imágenes se guardan en `capturas-mcp/` dentro de la carpeta de datos, con permisos de directorio 0700; se conservan las 50 más recientes y PNG mayores de 5 MiB se devuelven solo como ruta.

En macOS, la captura de ventana intenta traer la app al frente con System Events y luego obtiene `kCGWindowNumber` mediante JXA (CoreGraphics), filtra por nombre exacto del propietario y ventanas visibles de nivel normal, y elige la de mayor área. Después ejecuta `/usr/sbin/screencapture -l <windowID> -o -x`; nunca captura toda la pantalla. La activación requiere permiso de Accesibilidad y la captura requiere Grabación de pantalla; si falta alguno, el error indica el permiso correspondiente en Ajustes del Sistema > Privacidad y seguridad.

Ejemplos de uso desde Codex:

```text
Usa captura_pantalla con objetivo {"tipo":"url","url":"http://127.0.0.1:5173/","ancho":1280,"alto":800}, etiqueta "inicio".
Usa captura_pantalla con objetivo {"tipo":"ventana","app":"Quimera"}, espera_ms 500.
Usa tarea_recuperar_ultima con el id del objetivo y tarea "principal" (requiere escritura habilitada).
```

Los IDs `before_capture_id` y `after_capture_id` de `fase_resultado` se muestran si existen, pero `captura_fase` no está disponible: `fiber-rs` no tiene una ruta de lectura reutilizable al almacén de imágenes del módulo Diseño y los IDs guardados no señalan archivos accesibles aquí.

En modo real, Codex puede seguir este ciclo: crea el objetivo pausado con `objetivo_crear`; revisa su plan con `objetivo_estado`; llama `objetivo_continuar` con `confirmado:true`; recibe una respuesta inmediata con el aviso de ejecución y espera un cambio con `objetivo_esperar`; lee `fase_resultado` y los diffs filtrados; aprueba la tarea siguiente con `tarea_aprobar` y `confirmado:true`; revisa la integración y confirma el SHA base con `integracion_confirmar`. Las acciones de continuación, aprobación y recuperación avisan que pueden ejecutar en segundo plano y consumir cuota. Para detener consumo, llama `objetivo_cancelar`; al cerrar stdin el MCP solicita cancelación de las misiones activas y espera el cierre de los trabajadores. `notifications/cancelled` interrumpe la espera del cliente.

`objetivo_esperar` admite `timeout_s` de 1 a 120 (predeterminado 30). La cancelación enviada con `notifications/cancelled` deja de esperar sin detener la misión; para detener una misión usa `objetivo_cancelar`.

Las consultas leen JSON/JSONL directamente y no adquieren el lock exclusivo del almacén. El almacén escribe JSON mediante reemplazo atómico; por tanto se observa el documento anterior o el nuevo completo. Las escrituras delegan el intento de lock a `autonomia::comando`, cuyo lock `create_new` falla rápido si la app u otro trabajador lo tiene abierto. `CASTOR_MCP_EJECUTOR` permite mantener `fail_closed` como configuración segura.

Mensajes JSON-RPC se intercambian una línea por mensaje. La entrada está limitada a 256 KiB. No se expone caché de fases previstas porque no se encontró función reutilizable de lectura. No se implementaron herramientas generales de reporte ni consultas ajenas a las solicitadas.

## Fases a la vez

El MCP usa el mismo límite global que la app: `concurrencia_fases.json` (un número de 1 a 4) en la carpeta de datos; sin archivo es 1. Además el objetivo necesita `politica.concurrencia_maxima_fases` mayor que 1 y modo no supervisado. En macOS respeta también `permitir_llavero_claude.json` (`true`) de esa carpeta, el ajuste que permite a Claude leer el llavero dentro del sandbox.
