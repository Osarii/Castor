# Cerebro · punto de conexión

## A2 · lecciones automáticas de los fallos

Con la memoria del proyecto activada, cada fallo de pruebas (incluidos errores de ejecución) y cada rechazo, reparación o error de auditoría deja una lección local. Se registra **antes** de volver al orquestador: una reparación interna también recibe la lección del ciclo anterior. No se llama a modelos para deducirla. Se identifica la etapa y se resume la evidencia observada; no se presenta una causa raíz inventada como certeza.

- Implementación propia: `fiber-rs/src/cerebro/lecciones.rs`. Reutiliza el almacén atómico de A1, el comando Tauri `cerebro` (`listar`, `borrar`, `activar`), su servicio y su panel ya registrados y diferidos. No requiere cambios en el adaptador Tauri ni acciones nuevas.
- Enganche compartido mínimo avisado durante la tarea: **ocho líneas en `fiber-rs/src/proveedor_real.rs`**, envolviendo el resultado de `correr_pruebas` y `auditar` para entregarlo a Cerebro. Se conservan sus validaciones y resultados; no se modifica `Modulo`, `ResultadoTarea`, los ejemplos, el auditor, registros, dependencias ni carpetas de B. Los errores del almacén detienen el avance con un hallazgo `revisar` de `cerebro.lecciones` mediante `exigir_bien`; se conserva el JSON dañado.
- El dato sigue siendo una nota `leccion`, ahora con `caduca` opcional (segundos Unix). Las notas anteriores se leen igual; las notas entregadas por agentes no pueden fijar caducidad automática. Solo las lecciones del motor llevan ese campo.
- Se aplica `secretos::redactar` y el saneador de diagnósticos existente **antes** de resumir, además de redactar tarea y rutas. Se conserva inicio y final de salidas largas, con marca de resumen y cortes UTF-8 seguros. Hasta 1600 bytes de texto, 16 rutas y 700 bytes de rutas; siguen vigentes los límites de nota, archivo y contexto de A1.
- ID por SHA-256 del texto redactado y rutas ordenadas: el mismo fallo no se duplica entre reintentos ni escrituras concurrentes. Una repetición renueva tarea y vencimiento. Hasta 64 lecciones automáticas: la siguiente reemplaza la primera automática del almacén, nunca una nota manual. Sigue rigiendo el límite total de 200 notas; si las manuales llenan el almacén, se informa que hace falta borrar notas, sin perderlas.
- Caducidad de 30 días desde el último fallo equivalente. Se excluyen las vencidas al leer (panel, MCP y contexto); la siguiente escritura las elimina del JSON. Sin temporizador, sondeo ni limpieza de fondo. El panel se actualiza al pedirlo y muestra fecha de vencimiento y «Olvidar lección», con confirmación; usa el borrado existente. Un fallo nuevo posterior puede volver a enseñar una lección olvidada.
- El mismo identificador de tarea recibe sus lecciones en el siguiente prompt; otras tareas las reciben si coinciden sus archivos o alcance. Sin archivos se consideran de proyecto, igual que A1. No se entregan al auditor. La selección prioriza lecciones recientes antes de notas manuales, mantiene el máximo de 12 KiB de contexto y los límites de contratos; no modifica invocaciones que ya estén en vuelo.
- Duda resuelta sin consulta nocturna: A2 usa la activación optativa de memoria de A1. Desactivada no captura ni entrega lecciones; no se crea un almacén al fallar en proyectos que nunca la activaron. No se agregan operaciones al arranque, importaciones estáticas del panel, procesos, red ni consultas a servicios reales. `ACTIVO` continúa en `false` porque no se agregan comprobaciones del candidato.

### Verificación de A2 (30 de noviembre de 2026)

- `bun test src`: **608 correctas**, 0 fallos. `bun run check`: 0 errores, 0 avisos, ningún archivo supera 950 líneas. `bun run build`: correcto; el panel conserva su fragmento diferido. Detector de diseño sobre `Memoria.svelte`: sin hallazgos.
- `cargo test --offline --manifest-path fiber-rs/Cargo.toml cerebro:: --lib`: **11 correctas**. Cubren captura con memoria desactivada, fallos de pruebas y auditoría, deduplicación entre reintentos y concurrente, llegada al contexto, caducidad, borrado por comando, Unicode, secretos, límites, notas manuales conservadas y JSON corrupto. Una prueba recorre el proveedor real con aislamiento inyectado: fallo de pruebas → almacén → prompt del reintento; rechazo del auditor → lección, sin enviar memoria al auditor ni usar proveedores reales.
- Suite completa de Fiber: **305 correctas, 13 fallos, 2 ignoradas**. Son los 13 fallos de permisos ya enumerados en `linea-base.md`: listeners locales y `sandbox-exec`. La API se repitió sola y vuelve a fallar con `API_BIND_FAILED: Operation not permitted`.
- Suite completa Tauri: **102 correctas, 2 fallos** conocidos (`auth_github::tests::cancelacion_y_plazo_liberan_listener` y `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`), ambos por listeners no permitidos. No se alteraron ni omitieron esas pruebas.
- Integraciones de Fiber (`cargo test --offline --manifest-path fiber-rs/Cargo.toml --test '*'`): **71 correctas**, 0 fallos, nueve suites. Se ejecutaron aparte porque Cargo detiene el recorrido completo al fallar las pruebas de biblioteca por permisos.
- Pendiente: comprobación visual en Tauri/WebKit, Windows y Android reales; mediciones de arranque, memoria, tamaño del binario y fluidez en hardware. No se ejecutó Playwright, Chromium ni Electron; no se instalaron dependencias, no se modificó `CARGO_TARGET_DIR`, no se contactaron servicios reales ni se hicieron operaciones Git de escritura en este árbol.

A1 implementa memoria colaborativa optativa por proyecto. No hay procesos, almacenes ni consultas nuevos al arrancar.

| Extensión | Archivo propio |
| --- | --- |
| Acciones Tauri `cerebro(accion, datos)` | `prototipo/src-tauri/src/cerebro/mod.rs` |
| Despacho local del motor | `prototipo/fiber-rs/src/cerebro/mod.rs`, función `comando` |
| Enganches `Modulo` | `prototipo/fiber-rs/src/cerebro/mod.rs`, `impl Modulo for Cerebro` |
| Panel diferido | `prototipo/src/lib/modulos/cerebro/Panel.svelte` |
| Lógica pura | `prototipo/src/lib/modulos/cerebro/modelo.ts` |
| Servicio del panel / IPC | `prototipo/src/lib/modulos/cerebro/servicio.ts` → `prototipo/src/lib/servicios/cerebro.ts` |
| Herramientas MCP `cerebro_*` | `prototipo/fiber-rs/src/cerebro/mcp.rs` |

`ACTIVO` queda en `false`: A1 solo entrega contexto y recoge notas; no tiene comprobaciones del candidato que justifiquen materializar otro worktree antes de integrar. Al agregar comprobaciones en A4–A7 habrá que activarlo. No se cambia el registro compartido ni se importa Apps o Biblioteca.

Los datos van en `<datos del motor>/cerebro/`, en JSON con `version: 1`. La raíz es `ORCHESTOR_DATA_DIR`, o `CASTOR_DATA_DIR`, o `<app_data_dir>/fiber` (la misma raíz de las misiones). IPC y MCP usan la misma subcarpeta `cerebro/`. Se redactan notas, rutas, identificadores de tarea, lectura y errores con `secretos::redactar`. Solo activar crea el almacén; listar un proyecto nuevo no escribe nada.

`contexto` recibe las rutas autorizadas de la asignación; `comprobar` recibe los archivos cambiados. Los aportes declaran `<área>/<archivo>` relativo a `.quimera/aportes/`, como indica el contrato. Se validan rutas y enlaces antes de escribir. Los límites cuentan bytes UTF-8 de origen, título y texto: 4 KiB por bloque y 16 KiB acumulados. Un exceso se omite con hallazgo `revisar`, que detiene el avance para revisión. La información se añade como datos JSON únicamente al implementador.

Los hallazgos de los módulos no se envían al auditor. Se consultan antes de probar, al finalizar y antes de integrar; cualquier nivel distinto de `bien` impide continuar automáticamente. Fase 0 no agrega la pantalla A7 ni una aprobación nueva. `al_terminar` recibe también los resultados fallidos y sus propios fallos quedan como `revisar`.

Los ejemplos y pruebas del contrato están en `prototipo/fiber-rs/src/contratos/`. Cambiar ese contrato requiere acuerdo de ambos.

## A1 · protocolo y decisiones

- En Cerebro se elige un proyecto local y se activa su memoria. Desactivarla conserva las notas y deja de entregarlas o recogerlas. Se decidió hacerla optativa para conservar el comportamiento de proyectos que no usan la función.
- El agente recibe la descripción del canal opcional como información del módulo, dentro del envoltorio existente de datos no confiables. Deja `.quimera/notas.json` en su copia: `{"version":1,"notas":[{"tipo":"decision","texto":"Motivo de la elección","archivos":["src/panel.ts"]}]}`. Tipos: `avance`, `comentario`, `pregunta`, `leccion`, `decision`. Las preguntas son notas; detener/reanudar corresponde a A3.
- Se recoge al terminar incluso una misión fallida. El motor fija el identificador de tarea, redacta y calcula un ID por contenido para no duplicar una entrega repetida. No guarda resúmenes automáticamente ni inventa notas. El original se elimina solo después de persistir; una entrada inválida se conserva y produce `revisar` mediante el aislamiento de fallos existente.
- Cada archivo de memoria se identifica por SHA-256 de la ruta canónica del directorio Git común: las copias aisladas del mismo proyecto comparten notas; repositorios diferentes quedan separados. No se sincronizan datos entre PC.
- Las siguientes invocaciones (también de tareas paralelas) leen la última instantánea atómica. Reciben notas de otras tareas que mencionen archivos de su alcance, más las notas sin archivos, consideradas de proyecto. Una invocación ya enviada no se modifica en vuelo; las notas aún no entregadas por una tarea en curso se recogen cuando termina, como pide A1.
- Hasta 16 notas y 32 KiB por entrega; 2 KiB de texto y 3000 bytes JSON por nota; 16 rutas relativas de hasta 512 bytes. Hasta 200 notas y 512 KiB por proyecto. Se rechazan versiones/campos desconocidos, rutas inválidas, enlaces y archivos grandes antes de leerlos completos. No se descartan notas antiguas silenciosamente: al llenarse se pide borrarlas desde el panel.
- El contexto selecciona las más recientes, hasta 12 KiB incluyendo margen de metadatos, por debajo de los límites del contrato. El panel filtra por tipo, texto, tarea y archivo; borrar pide confirmación y la siguiente invocación ya no recibe esa nota. Actualización manual, sin sondeos.
- Se reutilizan `BloqueoArchivo` y `JsonObjetivosStore::escribir_atomico`, con un cerrojo en proceso para entregas concurrentes. Ante otra instancia escribiendo, se informa el bloqueo; no se sobreescribe un JSON corrupto.
- Enganches compartidos mínimos autorizados para A1: una línea en `agents.rs::ejecutar` abre un ámbito por hilo con el directorio ya disponible; una aserción en `contratos/tests.rs` reconoce `cerebro_listar` en lugar de exigir un catálogo MCP vacío. El ámbito se restaura al salir incluso ante errores; no se cambia `Tarea`, `Modulo`, registros, motor de Apps, dependencias ni arranque. Duda resuelta: el contrato no transporta datos, por eso el ámbito evita agregar un campo obligatorio o una raíz global mutable que cruce instancias.
- MCP publica únicamente `cerebro_listar`; activar y borrar quedan en el panel humano. El componente y su servicio conservan la importación diferida del registro. Tokens de Grafito y rojo, controles con foco y estados vacíos/error/carga; sin recursos ni efectos nuevos.

## Verificación de A1

Comprobado el 30 de noviembre de 2026, sin instalar ni descargar dependencias:

| Comprobación | Resultado |
| --- | --- |
| `bun test src` | 607 correctas, 0 fallos |
| `bun run check` | 0 errores, 0 avisos; ningún archivo sobre 950 líneas |
| `bun run build` y `bun run build:movil` | Correctos; Cerebro se conserva en un chunk diferido |
| Detector de diseño del panel | Sin hallazgos |
| `cargo test --offline --manifest-path fiber-rs/Cargo.toml` | 301 correctas, 13 fallos del entorno, 2 ignoradas; las 7 pruebas de Cerebro y la aserción de contrato pasan |
| `cargo test --offline --manifest-path src-tauri/Cargo.toml` | 102 correctas, 2 fallos del entorno |
| `git diff --check` | Correcto |

Las pruebas propias cubren entrega entre tareas, fallo, redacción, filtros de alcance, borrado, desactivación, concurrencia, ámbitos por hilo, límites de contexto, duplicados, conservación ante errores y enlaces. Los fallos de Cargo coinciden con los documentados en [línea base](linea-base.md): listeners denegados (`Operation not permitted`) y `sandbox-exec: sandbox_apply: Operation not permitted`. Se repitió el flujo API conocido; vuelve a fallar al abrir su listener, antes de ejecutar la misión. La expectativa obsoleta de catálogo MCP vacío se corrigió y ya pasa. No se omiten ni debilitan las pruebas de aislamiento.

No se ejecutaron agentes reales, servicios externos, migraciones, Playwright, Chromium ni Electron. Pendiente comprobar renderizado/foco con WebKit/Tauri y Android real, recorrido con proveedores reales y rendimiento de arranque/memoria/fluidez en hardware; el build y el detector no certifican esos puntos. No se hicieron commits ni operaciones Git de escritura en este repositorio; las pruebas inicializan únicamente repositorios temporales.
