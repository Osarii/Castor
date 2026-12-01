# Cerebro · punto de conexión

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
