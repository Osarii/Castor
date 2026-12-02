# Resolución de auditoría Goldfish · Persona A

Fecha: 1 de diciembre de 2026.
Status: resolved (alcance de Persona A; GF-11 pendiente para Persona B).
**Estado: diez correcciones aplicadas y verificadas localmente, con las
restricciones de Cargo y hardware que se detallan abajo.**

**Target:** `docs/equipo/diseno-mi-parte.md`, archivo completo, y código citado
por `docs/equipo/auditoria-goldfish.md`. Manda `docs/plan-equipo.md`.
No se encontraron archivos `auditoria-goldfish-*.md`. El árbol recibido estaba
limpio; se continuó la implementación existente, sin sustituirla.

Se aplicó `egm-resolve` con la autorización expresa de resolver sin preguntas:
se verificaron los once hallazgos, conservando su gravedad. Todos son reales;
no hay rebatidos, ESCALATE por evidencia inaccesible ni Nit descartados.
**10 PROPOSE FIX aplicados, 1 PROPOSE FIX pendiente para B.** No se lanzó otra
ronda Goldfish ni se declara convergencia o cumplimiento completo del plan.
Este archivo es el informe anotado solicitado, en lugar de duplicarlo en
`goldfish_review_report.md`. No se modificó la auditoría original.

## Hallazgos y resolución

### GF-01 · Major · Corregido · PROPOSE FIX

**Origen:** codigo_seguridad. **Discrepancia:** la confirmación de V1 podía
activar V2 si una actualización se intercalaba antes del cerrojo. **Motivo:**
el análisis y hashes de V1 no autorizan la ejecución de otra versión.

**Evidencia/cambio:** `biblioteca/reforzado.rs::activar_reforzado` ahora toma
`bloquear_proyecto` antes de `leer_reforzado`, y conserva la guardia hasta después
de guardar. Actualizar y quitar usan ese mismo bloqueo. Comando nativo,
solicitud, segunda confirmación y entrega al implementador conservan contratos.
**Pruebas:** `reforzado_auditoria_tests::activacion_espera_el_cerrojo_antes_de_leer_la_version`
comprueba que no puede leer ni rechazar una versión mientras otro escritor tiene
el cerrojo; `reforzado_tests::ciclo_completo_apagado_por_defecto_doble_confirmacion_actualizacion_e_integridad`
incluye rechazo de la confirmación V1 tras instalar V2 y verifica que V2 sigue apagada.

### GF-02 · Major · Corregido · PROPOSE FIX

**Origen:** codigo_logica_concurrencia. **Discrepancia:** filas de P seguían
activas mientras cargaba Q y sus manejadores operaban sobre Q. **Motivo:**
coincidir en el ID de elemento no identifica proyecto ni versión.

**Evidencia/cambio:** `skills/proyectoRespuesta.ts::respuestaDelProyecto` solo
admite respuestas del proyecto seleccionado. `Skills.svelte` usa esas respuestas
en filas, mapas de acciones y contadores; rechaza actualizar/quitar/desactivar
si no existe la fila vigente. Las mutaciones capturan el proyecto antes de esperar
IPC y no muestran éxito ni recargan otro al terminar. Las cargas descartan
resultados tardíos y cambiar a ningún proyecto también invalida los turnos.
**Prueba:** `proyectoRespuesta.test.ts` recorre P → Q y retorno, mismo ID con
versiones distintas, ausencia de proyecto y espera sin datos. Es regresión de la
lógica pura usada por la vista; no equivale a reproducir clics en WebKit.

### GF-03 · Major · Corregido · PROPOSE FIX

**Origen:** codigo_logica_concurrencia. **Discrepancia:** dos procesos que habían
leído el PID muerto podían borrar sucesivamente el candado nuevo. **Motivo:**
los Mutex de A y el reemplazo atómico no excluyen otros procesos.

**Evidencia/cambio compartido mínimo:** `objetivos_store.rs::BloqueoArchivo::adquirir`
abre un archivo estable `.guard` y toma `File::try_lock` durante toda la adquisición
y recuperación PID. Nunca borra esa guardia; su existencia no significa ocupado
y el SO libera el bloqueo al cerrar o morir. Conserva API y errores de consumidores:
memoria, cupos, seguridad, Biblioteca y Objetivos. Registrado en `cerebro.md`.
**Pruebas:** `objetivos_store/bloqueo_tests.rs` usa procesos reales locales: una
guardia ocupada impide tocar el PID muerto; dos recuperadores no entran juntos;
la liberación permite adquirir de nuevo. El PID huérfano proviene de un hijo
terminado, no de un número supuesto. Se conservan las pruebas de reservas e
instalaciones concurrentes existentes.

### GF-04 · Nit · Corregido · PROPOSE FIX

**Origen:** codigo_seguridad. **Discrepancia:** representaciones numéricas distintas
de la misma IP eludían la lista textual. **Motivo:** la normalización del cliente
puede convertirlas en link-local o metadatos aunque el análisis muestre otro host.

**Evidencia/cambio:** `reforzado_politica.rs::validar_url_mcp_remota` rechaza IPv4
numéricas sin forma decimal canónica y compara valores IP, incluidas mapeadas
IPv6, para bloquear link-local y comodines. Usa std, sin parser/dependencia nuevo.
**Prueba:** `reforzado_auditoria_tests::urls_numericas_ambiguas_y_metadatos_mapeados_se_rechazan_sin_red`
cubre decimal entero, hexadecimal, octal, abreviadas, mapeadas/expandida y URLs
HTTPS/locales permitidas. No demuestra SSRF, bloqueo de DNS rebinding ni red del CLI.

### GF-05 · Major · Corregido · PROPOSE FIX

**Origen:** tres revisores documentales, consolidado. **Discrepancia:** el diseño
ubicaba siempre Biblioteca dentro de `fiber/`. **Motivo:** diagnóstico y respaldo
podían buscar los datos en la raíz equivocada.

**Evidencia/cambio:** sección Datos del diseño distingue `<datos>` de `<biblioteca>`:
`src-tauri/biblioteca/mod.rs::carpeta_datos` usa `<variable>/biblioteca` con
ORCHESTOR/CASTOR y `<app_data_dir>/biblioteca` sin variables. Cerebro conserva
`fiber/`. No se mueven datos. `aportes_tests::limites_utf8_integridad_comando_y_limpieza_de_aportes`
ya prueba la resolución desde `fiber/`, su hermana Biblioteca y raíz explícita.

### GF-06 · Major · Corregido · PROPOSE FIX

**Origen:** codebase_details. **Discrepancia:** selección de memoria insuficiente
para reproducir el contexto observable. **Motivo:** excluir propias, priorizar
lecciones y cortar en vez de saltar cambia qué recibe el implementador.

**Evidencia/cambio documental:** A1 describe `notas.rs::relacionada/contexto`:
manuales propias excluidas, propias con caducidad admitidas, notas con caducidad
antes de manuales, orden inverso de inserción, reserva 1024 + JSON UTF-8 + 128
por nota y corte al exceder 12 KiB sin buscar notas menores. No cambia algoritmo.
**Prueba adicional:** `cerebro/tests::seleccion_prioriza_lecciones_excluye_manuales_propias_y_corta_sin_saltar`;
se conservan las de alcance, caducidad y entrega entre tareas.

### GF-07 · Major · Corregido · PROPOSE FIX

**Origen:** codebase_details. **Discrepancia:** faltaba representación de huella
y respuestas L3. **Motivo:** implementaciones plausibles podían ser incompatibles.

**Evidencia/cambio documental:** L3 especifica bytes UTF-8, prefijo versión/commit,
LF, tabulaciones, orden de rutas, tamaños decimales y hash hexadecimal, además
de campos camelCase de archivos, propuestas, instalados, listado, detalle y
envoltorios de quitar/descartar; contrastados con `instalacion_tipos.rs` y despacho.
**Prueba nueva:** `instalacion_tests::huella_publica_v1_usa_utf8_lf_rutas_ordenadas_y_bytes_decimales`
usa vector fijo calculado independientemente con Bun. Las pruebas existentes
recorren motor, comando y validadores TypeScript sin cambiar el formato.

### GF-08 · Major · Corregido · PROPOSE FIX

**Origen:** design_critic. **Discrepancia:** faltaba comparar alternativas según
el estándar asignado. **Motivo:** no permitía evaluar decisiones y costes.

**Cambio documental:** tabla retrospectiva compara análisis léxico/semántico,
entrega completa/fragmentos/selección, preparación repetida/caché, JSON/servicio
y fragmentación de vistas. Se explican descartes y límites, sin atribuir al equipo
decisiones verbales ni rediseñar la app. La comparación de fragmentos cita la
medición ya registrada en `optimizacion.md`; las otras razones se justifican por
el código y requisitos del plan. No requiere una prueba nueva de comportamiento.

### GF-09 · Major · Corregido con límite explícito · PROPOSE FIX

**Origen:** design_critic. **Discrepancia:** hasta unos 100 MiB/3200 archivos L3
por preparación, repetida por enganches y tareas, sin límite agregado operativo.
**Motivo:** los 8 KiB del prompt no acotaban lectura, saneamiento ni acumulación.

**Evidencia/cambio:** `aportes.rs::preparar_entrega_proyecto` limita L3 a 4 MiB/
256 archivos; suma metadatos antes de leer cuerpos y comprueba los bytes leídos.
El exceso devuelve error, visible por `estado_agentes` y convertido a `revisar`
por `Modulo::comprobar`, sin entrega parcial ni pérdida de instalados. La pantalla
existente permite quitar elementos para recuperar. No cambia el contrato ni añade
caché o selección. El diseño evalúa alternativas, coste previo y coste que queda.
**Prueba:** `aportes_tests::entrega_agregada_se_limita_antes_de_abrir_contenidos_y_llega_al_comando`
cubre frontera inclusiva, exceso por bytes/archivos incluso con una ruta ausente,
comando, hallazgos y recuperación al reducir el conjunto. Las pruebas previas
conservan entrega al implementador y exclusión de auditor para los tres proveedores.
**Límite:** no es tope de RSS ni certifica rendimiento. Persisten lecturas repetidas,
copias transitorias y multiplicación por concurrencia; medirlas queda pendiente.

### GF-10 · Nit · Corregido · PROPOSE FIX

**Origen:** implementation_readiness. **Discrepancia:** no se diferenciaba recoger
preguntas de enseñar el protocolo con memoria apagada. **Motivo:** A3 podía parecer
autodescubrible sin A1. A3 ahora explica que `notas::contexto` solo lo anuncia con
memoria activa; `proveedor_real` recoge preguntas de todas formas. No se activa
memoria ni se agregan instrucciones al recorrido apagado. Las pruebas A3 existentes
se conservan; el cambio es documental.

### GF-11 · Nit · Pendiente para Persona B · PROPOSE FIX sin aplicar

**Origen:** codigo_conexion_b. **Discrepancia:** `apps.md` promete patrones, pero
`contratos/manifiesto.rs::validar` usa `ruta_relativa_valida`, que rechaza
`pruebas/**`; `contratos/registro.rs` acepta patrones con `patron_valido`.
**Motivo:** B4 no puede conectar esa promesa sin alinearla. Confirmado al seguir
ambos validadores y sus llamadores; no hay B4 operativo actualmente.
**Acción propuesta a B:** decidir rutas concretas o patrones del manifiesto,
alinear documentación/validador y añadir caso `pruebas/**` al conectar B4.
No se cambian `apps.md`, carpetas B ni ejemplos/contratos sin acuerdo.

## Comprobaciones de cierre

Ejecutado desde `prototipo/`, con las dependencias locales existentes:

| Comprobación | Resultado final |
| --- | --- |
| `bun test src` | **652 correctas, 0 fallos**, 139 archivos. |
| `bun run check` | **0 errores y 0 avisos**; 799 archivos, máximo 913 líneas, ninguno sobre 950. |
| `bun run build` | Correcto; Skills y Cerebro conservan sus fragmentos diferidos. |
| `bun run build:movil` | Correcto; no equivale a ejecutar Android. |
| `cargo test --offline --manifest-path fiber-rs/Cargo.toml` | **400 correctas, 13 fallos de permisos, 2 ignoradas previas**. Todas las regresiones nuevas pasan. |
| `cargo test --offline --manifest-path fiber-rs/Cargo.toml --test '*'` | **71 correctas en nueve suites**, ejecutadas aparte porque la suite de biblioteca con fallos detiene el comando completo. |
| Guardia multiproceso aislada (`--lib objetivos_store::bloqueo_tests -- --nocapture`) | **2 correctas**, procesos reales locales; se repitió para diagnosticar la prueba nueva. |
| API repetida sola, como exige el plan | Falla nuevamente en `API_BIND_FAILED: Operation not permitted` al abrir `127.0.0.1:0`, antes de ejecutar una misión. |
| `cargo test --offline --manifest-path src-tauri/Cargo.toml` | **113 correctas, 7 fallos de listeners denegados**, coincidentes con el historial de QA. |
| Detector de interfaz sobre `Skills.svelte` | Sin hallazgos (`[]`). No es inspección renderizada. |
| `git diff --check` | Correcto. |

Los 13 fallos Fiber son la API local, siete pruebas macOS, dos de aislamiento
privado, MCP UI, preparación y auditor real. Fallan por listeners denegados o
`sandbox-exec: sandbox_apply: Operation not permitted`, como en `linea-base.md`.
Los siete de Tauri son dos de instalación Biblioteca, dos de red Biblioteca,
uno de reforzados, transporte Quimera y autenticación GitHub. Todos fallan al
abrir listeners locales; no se consultan GitHub ni otros servicios reales.
No se omiten ni se debilitan esas pruebas para declarar verde el resultado.

La primera pasada encontró además defectos de la **prueba nueva**, ya corregidos:
el lector del padre cerraba antes de tiempo la salida del hijo y un PID supuesto
no representaba un proceso muerto en esta plataforma. La pasada final y la
ejecución aislada multiproceso pasan; no se atribuyen esos errores al entorno.

No se repitió clippy ni se verificó una instalación desde cero. No se instalaron
ni descargaron dependencias; se usaron Bun y Cargo offline, conservando
`CARGO_TARGET_DIR`. No se usaron servicios
reales, credenciales, migraciones, Node, Playwright, Chromium, Electron ni Git
de escritura. Las pruebas solo crean datos y repositorios temporales locales.

## Pendientes y riesgo conocido

GF-11 corresponde a B. Se mantienen QA-04, sesiones reales L4/L5, cuotas/OSV,
WebKit/Tauri, Windows y Android físicos, teclado/lector de pantalla y mediciones
de arranque, memoria, tamaño nativo y fluidez. Los «Listo cuando» pendientes del
plan no se declaran completos por esta resolución.

La guardia agrega un archivo vacío estable y operaciones de abrir/bloquear solo
al adquirir candados existentes. Usa std disponible desde Rust 1.89, inferior al
mínimo 1.90 del escritorio/móvil. Para la exclusión corregida todas las instancias
que compartan datos deben usar esta versión; no se certifica interoperabilidad
con procesos antiguos que ignoren `.guard`. Sin escrituras no se crean guardias.
Los topes L4 son preventivos; no se certifica que el tamaño total ni el rendimiento
del binario mejoren. No se midió aislamiento/red efectiva de los agentes reales.
