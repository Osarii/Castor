# Cerebro · punto de conexión

## Revisión de errores del tester (2 de diciembre de 2026)

Se contrastaron QA-01–QA-08 con el código del árbol limpio recibido y las
regresiones existentes. Estado y resultados de esta revisión en
[errores-tester.md](errores-tester.md), al principio del archivo. Las
correcciones previas ya estaban presentes; no se modificó código ni ningún
enganche compartido o carpeta de B. Se conserva la carga diferida y no cambia
el comportamiento ni el costo de arranque.

Dudas conservadas: QA-04 necesita el error de la sesión afectada para explicar
la indisponibilidad de proyectos; los plazos y la recuperación local ya están
probados. QA-08 no demuestra que el puente sea la causa: sus tres operaciones
de lectura pueden informar vacío si el documento no contiene interfaz montada.
La app presenta encabezados incluso sin sesión o configuración; la falta de
proyectos no basta para explicar ese vacío. No hay herramientas `ui_*`
disponibles en esta sesión para repetir la captura. Se decidió no añadir
instrumentación al arranque ni alterar el puente basándose en una hipótesis.
Ambos bloqueos siguen pendientes de recorrido en Tauri/WebKit; esta revisión
no certifica los «Listo cuando» de extremo a extremo.

## A8 · cierre según el criterio del plan (2 de diciembre de 2026)

Estado vigente: cubierto «no insiste con un proveedor sin cuota» con controles
activados y ejecutor simulado para Claude, Codex y Gravity. Este cierre sustituye
la consideración de soporte monetario Codex/Gravity como implementación pendiente:
las ayudas locales no ofrecen un control verificable. No significa tope estricto
de factura ni certificación con sesiones reales.

- Investigación ejecutada, solo ayuda: `codex exec --help`, `codex --help` y
  `agy --help`. Ninguna documenta una opción ni clave de configuración para
  limitar dinero, tokens o turnos. `--config` de Codex y `--settings` de Gravity
  permiten ajustes genéricos, pero no documentan una clave de esos límites;
  no se inventó ninguna. `--print-timeout` de Gravity limita tiempo, no gasto.
  Codex imprimió una advertencia de permisos al intentar crear alias PATH;
  las dos ayudas se mostraron y finalizaron correctamente. No se inició modelo,
  consulta de cuota, autenticación ni servicio real.
- Cupos informa siempre: **tope en dinero: solo Claude (estimado); Codex y
  Gravity: solo tope de invocaciones**. El contador diario es compartido por los
  tres proveedores, con reserva atómica y renovación a las 00:00 UTC. Se conserva
  `--max-budget-usd` de Claude y su aceptación de estimación; no garantiza factura
  ni cubre servicios externos. Activar ese presupuesto sigue bloqueando misiones
  con Codex/Gravity antes del primer proveedor, como explica el formulario.
- El detector compartido reconoce el mensaje literal de Codex
  `ERROR: You’ve hit your usage limit. Upgrade to Pro (https://chatgpt.com/explore/pro), visit https://chatgpt.com/settings/usage to purchase more credits or try again at 10:06 PM.`
  con salida no cero. Se añadieron `429` y `quota` como palabras completas a las
  señales existentes `usage limit`, `rate limit` y `RESOURCE_EXHAUSTED`. Solo una
  salida fallida o un evento JSON marcado como error bloquea; respuestas exitosas
  que explican cuotas, errores comunes, `14290` y `quotations` no lo hacen.
- Las pruebas de motor cruzan las seis cadenas literales con los tres
  proveedores: guardan bloqueo sin fecha, no escalan ni vuelven al ejecutor y
  conservan una sola invocación. No se deduce una fecha absoluta de «10:06 PM»
  sin zona/fecha: requiere comprobar disponibilidad y confirmar manualmente.
- La prueba con `ProveedorMisionReal` e aislamiento simulado recorre cada
  proveedor: comando → señal → recibo con modelo/código real → precomprobación
  bloqueada → conciliación idempotente → tarea pausada en EsperandoAprobacion,
  intentos e intentos por agente devueltos a cero → aprobación explícita sin
  sustitución. Una nueva llamada sigue bloqueada mientras no se confirme cuota.
  Otras pruebas verifican por proveedor fallo común → modelo siguiente → éxito
  → modelo inicial, una llamada por turno y tope agotado por cualquiera de los
  tres que impide ejecutar a todos. Se conservan pruebas de reinicio y confirmación.
- Alcance: solo `fiber-rs/src/cerebro/cupos/`, texto en `Cupos.svelte` y este
  registro. Sin enganches compartidos, cambios IPC/configuración, dependencias,
  migraciones, temporizadores ni trabajo de arranque. Todo sigue apagado por
  defecto y el panel conserva su carga diferida.

Verificación de esta ronda, desde `prototipo/`:

- `cargo test --offline --manifest-path fiber-rs/Cargo.toml cerebro::cupos`:
  **19 correctas**; repetidas con `--lib` tras ajustar la prueba de misión mixta,
  también **19 correctas**.
- `bun test src`: **682 correctas, 0 fallos**; `bun run check`: **0 errores y
  0 avisos**, ningún archivo supera 950 líneas; `bun run build`: correcto.
- `cargo test --offline --manifest-path fiber-rs/Cargo.toml`: **419 correctas,
  14 fallos y 2 ignoradas**. Los fallos son listeners locales y `sandbox-exec`
  denegados (`Operation not permitted`), como en los registros previos. La prueba
  API indicada en el plan se repitió sola: mismo `API_BIND_FAILED` al abrir puerto.
  Cargo no continúa a integraciones tras esos fallos: ejecutadas aparte con
  `--test '*'`, **80 correctas en nueve suites**.
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`: **129 correctas
  y 7 fallos** por listeners denegados de Biblioteca, transporte y autenticación.
  No se alteraron esas pruebas ni las carpetas correspondientes.
- `git diff --check`: correcto. Sin instalaciones, cambios de rama ni operaciones
  Git de escritura; `CARGO_TARGET_DIR` se conservó.

No cubre: límites monetarios/tokens/turnos no documentados por Codex/Gravity,
factura estricta de Claude, cuotas reales ni cambios futuros de mensajes de los
CLIs. Pendientes de verificación fuera de esta sesión: interfaz en WebKit/Tauri,
Windows/Android físicos y mediciones de arranque, memoria, tamaño y fluidez.
No se lanzaron modelos ni se instalaron dependencias o usaron Node/Playwright.

## Resolución Goldfish (1 de diciembre de 2026)

Se revisó el árbol limpio recibido y los once hallazgos de `auditoria-goldfish.md`;
no había archivos `auditoria-goldfish-*.md` ni reparaciones sin guardar.
Resultado y evidencia actual: [auditoria-resuelta.md](auditoria-resuelta.md).

- Enganche compartido mínimo GF-03: `fiber-rs/src/objetivos_store.rs::BloqueoArchivo::adquirir`
  toma una guardia exclusiva OS con `File::try_lock` antes de crear/recuperar el
  candado PID. El archivo `<ruta-del-candado>.guard` permanece estable y vacío:
  no se borra ni se usa como indicador de ocupación. El descriptor libera la
  guardia al terminar la adquisición, también si el proceso muere. Esto serializa
  la lectura del PID muerto, borrado y creación para todas las instancias nuevas.
  Se conservan API, candados PID, `Drop`, errores `STORE_LOCKED` y reintentos
  existentes. `objetivos_store/bloqueo_tests.rs` reproduce procesos competidores
  y una recuperación en curso. Requiere std con `File::try_lock` (Rust ≥1.89;
  herramienta local 1.99.1); no se añadió dependencia ni cambió Cargo.
- GF-01: el candado de proyecto ahora abarca la lectura, validación y escritura
  de activación reforzada. La aprobación sigue ligada a commit y huella; no se
  cambian solicitudes, comandos, contratos ni segunda confirmación.
- GF-02: las respuestas visibles, mapas de acciones y contadores se derivan de
  la coincidencia de `proyectoId`. Las mutaciones capturan su proyecto al comenzar;
  una respuesta tardía no rellena ni recarga otro. Se conserva carga diferida,
  selectores y tokens. No se añaden sondeos, dependencias o trabajo de arranque.
- GF-04: IPv4 numéricas ambiguas se rechazan, en lugar de implementar otro parser
  URL. Las direcciones IP canónicas se comparan por valor, incluidas IPv4 mapeadas
  en IPv6; se bloquean comodines y link-local. No se demuestra bloqueo de DNS
  rebinding ni aislamiento efectivo del CLI con estas pruebas sin red.
- GF-05–08 y GF-10: el diseño explicita las raíces distintas, selección exacta
  de memoria, bytes de huella y respuestas L3, alternativas y descubrimiento A3.
- GF-09: entrega L3 limitada a 4 MiB y 256 archivos antes de leer cuerpos, con
  comprobación adicional de bytes leídos. Exceso devuelve `BIBLIOTECA_LIMITE` al
  comando y `revisar` al motor. No hay truncamiento, eliminación ni selección
  parcial. Decisión nocturna: cuatro elementos del tamaño máximo caben; quien
  exceda el agregado debe quitar instalados. El tope es preventivo, no deriva de
  una medición de hardware. No se agrega caché con invalidación nueva.
- GF-11 queda pendiente para B: `apps.md` promete patrones que el lector de
  manifiesto no admite. No se tocaron sus carpetas ni el contrato para resolver
  anticipadamente B4. Antes de conectarlo deben alinear promesa y validación.

Pendientes: recorrido WebKit/Tauri, Android/Windows reales, CLI y servicios
reales y mediciones de arranque, RSS, binario y fluidez. El coste repetido entre
enganches L4 sigue existiendo dentro del nuevo límite. No se certifica mejora
de esas métricas por tener pruebas o carga diferida. Los resultados de esta
ronda quedan en el informe; las secciones siguientes conservan su fecha histórica.

## Corrección tras repetición del tester (1 de diciembre de 2026)

El estado vigente de QA-01 a QA-07 está al principio de
[errores-tester.md](errores-tester.md). Esta ronda corrige el bloqueo de L1
por plantillas sin ruta, la fecha con zona duplicada y el vacío engañoso de
Tablero. QA-04 conserva pendiente su causa: se mejora el diagnóstico visible
y la recuperación sin consultar datos reales ni modificar autenticación.

- `biblioteca/esquema.rs` omite únicamente las plantillas sin `path`, fuera de
  las ocho categorías de L1. Conserva rutas explícitas validadas, seguridad,
  tipos, caché y respaldos. No fabrica rutas de contenido; no instala plantillas.
  La regresión cubre las ocho categorías juntas, la identidad del skill y
  errores de rutas/tipos. El comando Tauri existente utiliza este parser tanto
  para catálogo como para detalle; no necesita acciones ni contratos nuevos.
- `skills/rankingsModelo.ts` tolera la `Z` redundante tras un desplazamiento
  horario y presenta UTC explícito. Conserva fechas sin hora y el dato crudo
  en motor/caché/IPC; pruebas de fecha reportada y desplazamientos equivalentes.
- **Enganches compartidos mínimos avisados antes de editar:**
  `src/lib/shell/Arbol.svelte` reutiliza `cargarProyectos` del estado ya cargado
  para un reintento manual y muestra `proyectos.error.mensaje`;
  `src/lib/modulos/proyecto/Lista.svelte` muestra ese mismo diagnóstico en vez
  de atribuir todo error al servidor local. La prueba existente de carga en
  `src/lib/estado/proyectosCarga.test.ts` añade error tipado y recuperación.
  No se altera el cargador, transporte, sesión, datos ni firma del servicio.
- `src/lib/modulos/tablero/Tablero.svelte` diferencia fallo/vacío y no afirma
  disponer de datos previos con lista vacía; durante una carga no confirma
  ausencia de proyectos. `Tablero.test.ts` renderiza el componente real con
  Svelte SSR y lecturas aisladas, siguiendo el patrón ya usado en Internet.
  Sin navegador, red ni dependencias nuevas. Se conservan diseño, tokens,
  contadores, filtros y navegación.
- No se tocaron carpetas de B, `contratos/`, `App.svelte`, CSS, registros,
  dependencias ni configuración privada. Ningún proceso, consulta automática,
  temporizador o importación de paneles nuevos al arrancar. El filtrado del
  catálogo evita procesar entradas sin contenido resoluble. No se midieron
  arranque, memoria, tamaño del binario ni fluidez: no se certifican esas métricas.

Decisión nocturna: el bloqueo de proyectos no justifica sustituir el servicio,
crear proyectos de prueba en la cuenta ni leer sus credenciales. Se conserva
la causa como duda pendiente; el próximo recorrido podrá ver el diagnóstico
y reintentar desde Proyectos. Tampoco se declara completado el recorrido real
de A1–A8/L1–L5 solo por pasar pruebas locales.

Verificación final: ver el encabezado vigente de errores-tester.md.

## Corrección del informe del tester (1 de diciembre de 2026)

Se corrigieron los cinco casos contrastables del informe; su estado, evidencia
y límites se mantienen en [errores-tester.md](errores-tester.md). QA-03 tiene
compatibilidad probada para conteos oficiales, pendiente confirmar el JSON
completo de aquella sesión, que el lector web no pudo obtener. QA-04 no tiene
una traza que determine cuál de las esperas quedó pendiente en la app.

- Biblioteca adapta metadatos `source` de plugins y referencias de tendencias
  sin `path`, conservando validaciones, seguridad, límites y respaldo. Los
  conteos oficiales no convierten una colección mixta en enteramente oficial:
  tarjetas, detalle y filtros conservan esa distinción. Los campos opcionales
  nuevos de empresas aceptan cachés anteriores; no se cambian contratos de
  `contratos/`, permisos de instalación ni configuración de agentes.
- Cerebro solo acepta carpetas de proyectos presentes en la lista. Descarta
  selecciones obsoletas y muestra nombre/ruta antes de permitir análisis; no
  hay consultas adicionales. Cupos continúa disponible por PC.
- **Enganche compartido mínimo avisado:** `src/lib/estado/proyectos.svelte.ts`
  y su prueba nueva `proyectosCarga.test.ts`. Se acotan las lecturas existentes
  con el helper `conPlazo`, se incluye la espera de dispositivos en `finally`
  y se impide que una carga anterior sustituya otra nueva. No cambia la firma
  `cargarProyectos(): Promise<boolean>`, los servicios ni la navegación. Si falla
  el enlace opcional se conservan proyectos y se expone el error recuperable.
  No se tocó `App.svelte`, ningún archivo de B ni el transporte de cuenta.
- No hay nueva inicialización de Biblioteca/Cerebro ni activación por defecto.
  La carga compartida conserva las mismas llamadas: únicamente crea un plazo
  temporal durante cada espera existente y lo libera al terminar. Se reutiliza
  un helper ya instalado; no se agregaron dependencias, sondeos ni cachés.
  El helper no cancela IPC/red: el retorno tardío de proyectos/enlaces se
  descarta y no escribe estado. Dispositivos conserva su protección de sesión.
- Las regresiones de Biblioteca recorren consultas puras que ya consume el
  comando Tauri; sus servicios y acciones no precisaron cambios. No se
  duplicaron parsers en la interfaz ni se modificó el motor de misiones.

Decisión nocturna: conservar el error ante metadatos inválidos, sin aceptar
cualquier tipo ni adivinar URLs, componentes, cifras o permisos. No se ejecutan
instaladores externos ni se contactan servicios de cuenta. No se declara
superada la QA interactiva, ni los límites previos de A8/L4/L5.

Verificación: Bun **648 correctas**, check **0 errores/avisos**, builds de
escritorio/móvil correctos, Biblioteca **31 correctas** e integraciones Fiber
**71 correctas**. Fiber completo: **392 correctas, 13 fallos por permisos,
2 ignoradas**; Tauri: **113 correctas, 7 fallos de listeners denegados**.
La repetición aislada de API vuelve a fallar al enlazar el puerto. Detalle y
límites en el informe del tester; no se midieron rendimiento ni hardware.


## Optimización y pulido (1 de diciembre de 2026)

Se revisó y continuó la implementación recibida (`09698f33`). Esta ronda solo
toca interfaz y pruebas de las carpetas A; no cambia motor, comando nativo,
carpetas B, enganches compartidos ni contratos.

- Cerebro abre con las seis secciones cerradas: ninguna monta su vista ni
  consulta datos hasta abrirla. Las vistas comparten un grupo diferido para
  reducir fragmentos y compresión repetida; cargar el código del grupo no
  monta las otras vistas ni dispara sus consultas. El registro existente
  sigue cargando el panel bajo demanda. No hay nuevos temporizadores.
- Se mantiene el ciclo motor → comando → servicio → interfaz de A1–A8;
  no se agregan comprobaciones ni comportamiento a las tareas desactivadas.
  Preguntas e Impacto evitan una consulta posterior si la vista ya se desmontó.
  Una operación explícita iniciada antes del cierre puede terminar; no se
  agrega cancelación ficticia de comandos nativos ni se interrumpe una escritura.
- Se quitaron estilos repetidos de las seis vistas y se comparten únicamente
  bajo `.cerebro-panel`, cargados con el panel. Se conservan tokens de Grafito
  y rojo, controles de 44 px, foco, ajuste del texto, envoltura de rutas y
  formularios estrechos. Los errores tienen color y mensaje, el selector vacío
  explica cómo comenzar y las secciones presentan una descripción antes de abrir.
- El veredicto destaca el resultado y la fase, resume hallazgos y omisiones,
  muestra abiertos los grupos con `rompe` y permite desplegar los commits.
  Conserva la huella, la aceptación adicional y el comando de integración.
  Los botones responden a hover, pulsación, foco y bloqueo; los desplegables
  usan la acción nativa existente que respeta movimiento reducido.
- Biblioteca reutiliza las listas de instalados/reforzados que acaba de leer
  en vez de pedirlas otra vez al cambiar de sección. Actualizar, instalar,
  quitar y cambiar de proyecto conservan sus lecturas correspondientes.
- Las pruebas nuevas comprueban con el AST de Svelte la frontera diferida y
  el montaje condicionado al `details` abierto. No sustituyen una prueba
  interactiva: el servicio de inspección de escritorio/WebKit no estuvo disponible.

Tamaños, método y resultados: [optimizacion.md](optimizacion.md).
Se descartó dividir todas las vistas de Biblioteca porque la medición aumentaba
el total de JS/CSS y el gzip. No se incorporaron dependencias ni se cambiaron
registros, estilos globales o configuración del build.

### Dudas y límites conservados

El estado funcional de A1–A8/L1–L5 sigue siendo el de la quinta revisión de abajo.
No se declara completo A8 como tope estricto de factura, ni L4/L5 como pruebas
con sesiones reales: hacerlo exige evidencia que esta sesión no puede obtener
sin usar CLIs, credenciales o servicios reales. L5 sigue siendo incompatible
con MCPs en Codex/Gravity y la interfaz lo dice. No se inventaron tarifas,
instalaciones, cuotas, datos de catálogo ni resultados remotos.

No se verificaron renderizado en ambos temas/ventana angosta, teclado y lector
de pantalla en WebKit, Android físico, Windows, memoria, arranque en tiempo real,
fluidez ni FPS. Las ratios de tokens y los builds no certifican esas mediciones.
Las secciones se desmontan al cerrarlas; sus campos sin guardar no se persisten.


## Quinta revisión de recorridos (1 de diciembre de 2026)

Se continuó desde el intento anterior, con árbol limpio. Se siguieron vistas,
servicios, acciones nativas, llamadas del motor y pruebas; la presencia de un
archivo no se tomó como prueba de funcionamiento.

| Fila | Contraste con su «Listo cuando» |
| --- | --- |
| A1 | Memoria → `cerebro` → notas/almacén → `contexto/al_terminar`. La prueba de lectura entre tareas y las concurrentes siguen ejecutándose en la suite. |
| A2 | Lecciones de implementación, pruebas y auditoría → persistencia → prompt siguiente. Se mantienen redacción y exclusión de interrupciones, supervisor y auditor. |
| A3 | Preguntas → responder/cancelar → objetivo y cola → despertar del despacho → implementador. Las pruebas recorren pausa, reinicio, respuesta, continuación e identidad de la pregunta. |
| A4 | Directorio → acciones nativas → índice del commit y relaciones → selección del contexto del implementador. Se conserva la prueba que excluye archivos ajenos y al auditor. |
| A5 | Impacto → análisis local → comprobación del candidato y veredicto. Los consumidores de borrados producen `rompe`; relaciones ambiguas/incompletas producen `revisar`. |
| A6 | Seguridad → comando → extracción → caché OSV → compuerta del candidato. **Faltaba analizar dependencias cuando solo cambiaba un bloqueo; corregido en esta ronda**, también para dependencias transitivas. |
| A7 | Revisión de fase → Veredicto diferido → analizar/integrar → peor nivel de contratos. Se conserva aprobación ligada al candidato, destino y comprobaciones. |
| A8 | Cupos diferido → cuenta/configuración → comprobación de misión y reserva antes de cada CLI → pausa/escalera. El presupuesto existente limita una estimación de Claude; sigue faltando un tope estricto de factura y soporte monetario para Codex/Gravity. |
| L1 | Skills → catálogo/detalle/contenido → adaptador nativo → esquema/consulta/caché; categorías, autor, licencia o ausencia, seguridad y respaldo GitHub. |
| L2 | Rankings/empresas → servicios/acciones → consultas/caché; fuente y fecha visibles, alcance del dato y oficial/comunidad explícitos. |
| L3 | Preparar → revisar todos los archivos → aprobar commit/SHA-256 → instalar/actualizar/quitar por proyecto. Se mantienen consumo único, candado e integridad. |
| L4 | Mis instalados/Uso en agentes → aportes/contexto → implementador. La prueba usa el ejecutor de producción con aislamiento simulado para Claude/Codex/Gravity; sigue faltando comprobar sus sesiones reales. |
| L5 | Análisis de ejecución/conexiones → guardar apagado → doble confirmación → configuración MCP verificada del implementador Claude. Codex/Gravity continúan declarados incompatibles con MCP; falta probar el CLI real de Claude. |

### Corrección A6 y decisiones

- `seguridad/bloqueos.rs` extrae nombre real y versión de `bun.lock` de texto
  v1/v2 (incluidas comas finales), `Cargo.lock` canónico v3/v4 y bloqueos JSON
  npm v2/v3. Compara contra la base y reutiliza exactamente la validación de
  paquetes, detección de suplantaciones, respuestas OSV y hallazgos existentes.
  Los aliases no ocultan el nombre real ni las dependencias transitivas.
- Bloqueos no interpretables (incluidos Yarn, pnpm, uv, Poetry y Pipfile),
  versiones desconocidas, fuentes no resolubles y TOML complejo solicitan
  revisión. No se ejecuta ningún gestor. No se inventan versiones ni resultados
  de vulnerabilidades. Los límites de archivos/paquetes/red siguen vigentes.
- La regresión falló antes de editar: un cambio solo en `bun.lock` devolvía
  cero paquetes. Las pruebas nuevas recorren comando del panel, módulo activo
  e integración del candidato exacto con una respuesta OSV aislada vulnerable;
  también validan los bloqueos reales de este repositorio, aliases, escapes,
  archivos dañados y formatos no soportados. Con la función desactivada se
  conserva el recorrido sin comprobaciones.
- Solo se tocaron carpetas A y esta nota. No hizo falta ningún enganche
  compartido ni cambio de contrato, dependencia, registro o carpeta B. La
  interfaz únicamente aclara cobertura y límites en el panel diferido, con
  sus tokens y controles existentes. No se agregan tareas, cachés ni lecturas
  al arranque. No se midieron cambios de tamaño del binario ni hardware.
- Decisión nocturna: conservar explícitos los límites pendientes de A8/L4/L5;
  no sustituirlos por tarifas inventadas, sesiones simuladas presentadas como
  reales ni llamadas a servicios o credenciales prohibidas por esta tarea.

### Verificación de esta ronda

- `bun test src`: **641 correctas, 0 fallos**; `bun run check`: **0 errores,
  0 avisos**, 786 archivos revisados, máximo 902 líneas. Builds de escritorio
  y móvil correctos, con Cerebro, Cupos, Veredicto y Skills diferidos.
- `cargo test --offline --manifest-path fiber-rs/Cargo.toml`: **389 correctas,
  13 fallos de permisos y 2 ignoradas previas**. La línea base ejecutada antes
  de editar dio 386 correctas y los mismos 13 fallos. Las tres pruebas nuevas
  pasan; A6 suma **10 correctas**. El flujo API repetido aisladamente vuelve a
  fallar en `API_BIND_FAILED: Operation not permitted`, antes de la misión.
- Integraciones Fiber (`--test '*'`): **71 correctas en nueve suites**.
  Suite completa Tauri: **113 correctas y los mismos 7 fallos de listeners
  denegados** que antes de editar. No se omitieron ni debilitaron pruebas.
- Clippy de Fiber (`--offline --all-targets`): **0 errores**, 12 avisos fuera
  de los archivos modificados.
- `git diff --check`: correcto. Sin instalaciones, descargas, servicios reales,
  migraciones, Node, Playwright, Chromium, Electron ni operaciones Git de
  escritura en el árbol. Se conservó `CARGO_TARGET_DIR`.

No se verificaron sesiones reales L4/L5, OSV ni fuentes remotas del catálogo,
renderizado/teclado en WebKit, Windows/Android físicos ni métricas de arranque,
memoria, tamaño del binario y fluidez. No se garantiza un tope estricto de
facturación con la estimación monetaria disponible de Claude. Estos límites
impiden declarar todo el plan completo.

## Cuarta revisión de recorridos (1 de diciembre de 2026)

Se continuó el intento anterior desde un árbol limpio. Se contrastaron de nuevo
las trece filas con vistas, servicios, comando nativo, motor, llamadas del
proveedor, integración y pruebas. Esta ronda solo toca Biblioteca del motor y
esta nota; no cambia carpetas B, compartidos, contratos, dependencias ni arranque.

| Fila | Recorrido y «Listo cuando» contrastados |
| --- | --- |
| A1 | `Memoria` → servicio → `cerebro` → almacén/notas → contexto y fin de tarea. Las pruebas cubren lectura de otra tarea, concurrencia, redacción, alcance y desactivación. |
| A2 | `lecciones` está llamado por implementación, pruebas y auditoría del proveedor real. Las pruebas verifican el fallo en el siguiente prompt, sin confundir cancelación/cuota con errores del código. |
| A3 | `Preguntas` → responder/cancelar → objetivos/cola → despertar → implementador. Cubiertas pausa, identidad, reinicio, respuesta y continuación sin consumo de reintentos por esperar. |
| A4 | `Directorio` → calcular/desactivar → índice del commit → selección de archivos y relaciones → contexto del implementador. Se mantienen caché, límites y exclusión del auditor. |
| A5 | `Impacto` → análisis del árbol/candidato → registro de módulos → compuerta de misión/integración. Borrados con consumidores producen `rompe`; referencias sin resolver producen `revisar`. |
| A6 | `Seguridad` → IPC → análisis de cambios → consulta OSV explícita nativa → caché → candidato. Las pruebas cubren secretos, suplantaciones, respuesta vulnerable y comprobaciones incompletas. No se consultó OSV real. |
| A7 | Revisión de fase → `Veredicto` diferido → analizar/integrar → peor nivel de contratos → aprobación ligada al candidato, destino y resultados. Sin otro veredicto paralelo. |
| A8 | `Cupos` diferido → guardar/consultar/confirmar → precomprobación de misión → reserva antes de CLI → espera/escalera. Sigue pendiente un tope monetario estricto y soporte monetario para Codex/Gravity: el control disponible es una estimación de Claude, declarada como tal. |
| L1 | `Skills` → catálogo/detalle/archivo → IPC → adaptador nativo → esquema/consulta/caché. Categorías, contenido, autor, licencia o ausencia, revisión de terceros y respaldo GitHub están conectados. |
| L2 | Rankings/empresas → servicios → acciones nativas → consulta/caché. Fuente, fecha, alcance de cifras y oficial/comunidad se muestran sin inventar datos ni logotipos. |
| L3 | Preparar → revisar archivos → aprobar commit/SHA-256 → instalación/actualización/borrado por proyecto. Se conservan candado, consumo único, integridad y escritura atómica. |
| L4 | Mis instalados/Uso en agentes → estado → contexto/aportes → proveedor del implementador. Probado con aislamiento de prueba para Claude/Codex/Gravity; la interfaz declara que faltan sesiones reales. Supervisor/auditor quedan excluidos. |
| L5 | Analizar ejecución/conexiones → guardar apagado → doble confirmación → MCP del implementador Claude. **Corregido:** además del original instalado se compara byte por byte la configuración preparada que leerá el CLI. Codex/Gravity siguen explícitamente incompatibles con MCP; falta prueba real de Claude. |

### Corrección L5 y alcance

`ruta_mcp_config_activo` comprobaba los SHA-256 de los originales instalados,
pero aceptaba cualquier archivo regular en la ruta de la copia. La nueva prueba
reprodujo el fallo antes de corregirlo: cambiar el host por otro del mismo tamaño
seguía devolviendo la ruta para ejecutarla. Ahora la función compara la copia con
la configuración generada desde los elementos activos y aprobados; también
rechaza contenido vacío o con bytes añadidos. Un error no muestra ese contenido.

Se reutilizan los aportes calculados en esa misma llamada, sin otro análisis,
almacén ni descarga. La lectura tiene un límite de longitud aprobada más un byte,
por lo que un archivo agrandado no provoca una lectura sin cota. La función se
invoca solo al preparar un implementador; sin MCP activo no abre la copia ni
crea archivos. La desactivación y los recorridos existentes continúan cubiertos.
La regresión vive en un módulo de pruebas separado para no agrandar el archivo
de pruebas de L5 que ya ronda las 900 líneas.

### Verificación de esta ronda

- `bun test src`: **641 correctas, 0 fallos**.
- `bun run check`: **0 errores y 0 avisos**; 785 archivos, máximo 902 líneas.
- `bun run build` y `bun run build:movil`: correctos; se conservan los chunks
  diferidos de Cerebro, Cupos, Veredicto y Skills. No se cambió el frontend.
- Biblioteca: **28 pruebas correctas**, incluida la regresión nueva. Cerebro:
  **63 correctas**. La regresión falló antes de la corrección y pasa después.
- `cargo test --offline --manifest-path fiber-rs/Cargo.toml`: **386 correctas,
  13 fallos de permisos y 2 ignoradas previas**. Antes de editar: 385 correctas
  y los mismos 13 fallos. No hay fallos nuevos. Repetir el flujo API aislado
  vuelve a fallar en `API_BIND_FAILED: Operation not permitted`.
- Integraciones Fiber (`--test '*'`): **71 correctas en nueve suites**.
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`: **113 correctas,
  7 fallos por listeners denegados**, iguales a la línea base de esta ronda.
- `git diff --check`: correcto. Sin dependencias nuevas, instalaciones,
  descargas, Node, Playwright, Chromium, Electron, servicios reales, migraciones
  ni operaciones Git de escritura en el árbol. Se conservó `CARGO_TARGET_DIR`.

No se pudo verificar renderizado/teclado en WebKit, Windows/Android físicos,
sesiones reales L4/L5 ni métricas de arranque, memoria, binario y fluidez. No se
certifican hardware ni facturación mediante pruebas simuladas. A8 conserva un
riesgo explícito de sobrepasar la estimación monetaria de Claude; no se inventan
tarifas ni soporte para otros CLIs para presentarlo como un tope estricto. Las
sesiones reales no se ejecutaron por la prohibición de usar servicios reales.

## Tercera revisión de recorridos (1 de diciembre de 2026)

Se continuó desde el árbol limpio del intento anterior. El plan sigue mandando:
la tabla siguiente contrasta código, llamadas y pruebas, sin certificar sesiones
reales por la mera existencia de archivos. Esta ronda modifica exclusivamente
`fiber-rs/src/cerebro/` y esta nota: **ningún compartido, contrato ni carpeta B**.

| Fila | Recorrido contrastado y resultado de esta ronda |
| --- | --- |
| A1 | Memoria → servicio → `cerebro` nativo → almacén/notas → `Modulo::contexto/al_terminar`. Se conservan entrega entre tareas, separación por proyecto, concurrencia y redacción; pruebas existentes de entrega y lectura. |
| A2 | Memoria/lecciones → proveedor real en implementación, pruebas y auditoría → persistencia → siguiente prompt. **Corregido:** cuota y cancelación ya no se registran como fallos del código en pruebas/auditoría; se reutiliza la misma clasificación de implementación. La prueba confirma que no cambia el archivo y que un error real del auditor sí llega al contexto siguiente. |
| A3 | Preguntas → responder/cancelar → objetivos y cola → despertar del despacho → nuevo implementador. Se conservan pausa, identidad de pregunta, respuesta persistente y continuación sin gastar reintentos por espera. |
| A4 | Directorio → calcular/estado/desactivar → índice del commit → selección del vecindario → preparación del implementador. Se conservan límites, caché y exclusión del auditor. No se agregan recorridos de disco al inicio. |
| A5 | Impacto → acción nativa → análisis local/candidato → comprobaciones del motor y veredicto previo a integrar. **Corregido:** las referencias sin resolver ahora producen `revisar`; antes se contaban pero podían dejar un `bien` al borrar un símbolo usado por un alias no resuelto. La prueba recorre análisis, comando del panel y registro de módulos. Los borrados con consumidores identificados siguen dando `rompe`. |
| A6 | Seguridad → IPC → análisis de cambios → consulta OSV nativa explícita → caché → comprobación del candidato. Se conservan `rompe` para secretos, suplantaciones y respuesta vulnerable, y revisión ante consulta ausente/caducada. No se contactó OSV. |
| A7 | FasesResumen → importación diferida de Veredicto → analizar/integrar → peor nivel del registro → huella del candidato/destino/aprobación. Impacto parcial llega por ese mismo registro, sin otro veredicto ni contrato. |
| A8 | Cupos diferido → guardar/consultar/confirmar → reserva atómica antes de misión y CLI → espera o escalera del siguiente turno. **Corregido:** reemplazar modelo se detiene ante el delimitador del prompt; Gravity perdía el prompt `--model` y `--output-format`. La prueba conserva los argumentos completos en Claude, Codex y Gravity con cinco prompts que parecen opciones. El presupuesto monetario continúa siendo estimado y exclusivo de Claude; no se inventó soporte de facturación para otros proveedores. |
| L1 | Skills → catálogo/detalle/archivo → servicios IPC → `biblioteca` nativa → esquema/consulta/caché del motor. Se conservan categorías, autor, licencia o ausencia, seguridad de terceros y respaldo GitHub mediante Tauri. |
| L2 | Rankings y empresas → servicio → acciones nativas → consultas/caché del motor. Se conservan fuente, fecha, alcance de instalaciones del catálogo y distinción oficial/comunidad sin logotipos ni cifras inventadas. |
| L3 | Preparar → revisar todos los archivos → aprobar commit/SHA-256 → instalar/actualizar/quitar por proyecto. Se conservan aprobación de uso único, candado, integridad y escritura atómica, sin instaladores. |
| L4 | Mis instalados/Uso en agentes → estado → aportes/contexto → implementador del proveedor real con ejecutor aislado de prueba. Se mantiene exclusión de auditor/supervisor y advertencia de pruebas simuladas. No se ejecutaron sesiones reales de los tres proveedores. |
| L5 | MCP/plugin → análisis de ejecución y conexiones → guardar apagado → segunda confirmación → configuración MCP del implementador de Claude. Se mantienen integridad y bloqueo de hooks/ajustes/mods. La interfaz declara la incompatibilidad MCP en Codex/Gravity; falta comprobar el CLI real de Claude. |

### Decisiones y límites

- Las tres regresiones se reprodujeron en rojo antes de corregirlas. No se
  cambiaron las pruebas de permisos para ocultar fallos del entorno.
- A5 es conservador: el analizador léxico no puede distinguir siempre un alias
  local de una dependencia externa. Cualquier referencia sin resolver exige
  revisión y lo explica en el hallazgo visible. Puede detener más candidatos
  **si la persona activó Impacto**; con la función apagada no cambia el flujo.
- No se añadieron dependencias, tareas residentes, lecturas al arrancar,
  migraciones ni almacenamiento nuevo. Se conservan interfaz, tokens y chunks
  diferidos. Las correcciones usan los servicios y comandos existentes.
- No se garantiza el cierre total del plan: A8 sigue sin un límite estricto de
  factura ni presupuesto monetario compatible con Codex/Gravity. L4/L5 conservan
  pruebas de transporte simulado, no certificación de sesiones reales. No se
  eluden esas limitaciones ejecutando servicios, descargando o usando llaveros.

### Verificación de la tercera revisión

- `bun test src`: **641 correctas, 0 fallos**.
- `bun run check`: **0 errores, 0 avisos**; máximo 899 líneas, ningún archivo
  supera 950. Repetido después de las correcciones Rust.
- `bun run build` y `bun run build:movil`: correctos. Se conserva la carga
  diferida de Cerebro, Cupos, Veredicto y Skills; no se modificó código frontend.
- `cargo test --offline --manifest-path fiber-rs/Cargo.toml`: **385 correctas,
  13 fallos de permisos y 2 ignoradas preexistentes**. La ejecución previa a los
  cambios dio 382 correctas y los mismos 13 fallos. Las tres pruebas nuevas
  pasan; no quedan fallos nuevos. La API repetida aparte sigue fallando en
  `API_BIND_FAILED`, antes de iniciar la misión.
- Integraciones Fiber (`cargo test --offline --manifest-path fiber-rs/Cargo.toml
  --test '*'`): **71 correctas, 0 fallos en nueve suites**.
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`: **113 correctas,
  7 fallos de listeners denegados**, iguales a los documentados anteriormente.
  Fiber falla por listeners/`sandbox-exec` denegados (`Operation not permitted`);
  no se alteraron ni saltaron esas comprobaciones.
- `git diff --check`: correcto. Sin instalaciones, descargas, Node, Playwright,
  Electron, Chromium, servicios reales, migraciones ni operaciones Git de
  escritura en el árbol de trabajo. Se conservó `CARGO_TARGET_DIR`.
- `cargo clippy --offline --all-targets` en ambos crates: **sin errores**,
  12 avisos en Fiber y 29 en Tauri, en archivos ajenos a las correcciones.

No se verificaron renderizado/teclado/lector de pantalla en WebKit/Tauri,
Windows/Android físicos ni sesiones reales L4/L5. Tampoco se midieron arranque,
memoria, binario o fluidez: los builds no prueban esas métricas. Riesgo explícito:
Impacto activo exige revisión ante referencias sin resolver, incluso externas.

## Segunda revisión de A1–A8 y L1–L5 (1 de diciembre de 2026)

El árbol estaba limpio al empezar: el intento anterior ya estaba guardado. Se
volvieron a seguir los recorridos desde las vistas y servicios hasta los comandos,
los enganches del proveedor y las comprobaciones de integración. Esta revisión
prevalece sobre el cierre anterior en lo relativo a A8 y sus verificaciones.

| Fila | Contraste con el código y «Listo cuando» |
| --- | --- |
| A1 | `Memoria` → `listar/activar/borrar` → almacén y notas → `Modulo::contexto/al_terminar`; entrega entre tareas, concurrencia, redacción y separación por proyecto cubiertas por pruebas. |
| A2 | `lecciones::{implementacion,pruebas,auditoria}` está llamado por el proveedor de producción; los fallos llegan al siguiente prompt del implementador. No se registran esperas por cuota, preguntas ni cancelaciones como fallos. |
| A3 | `Preguntas` → `responder/cancelar_pregunta` → almacén de objetivos → despertar del despacho. Las pruebas recorren pausa, persistencia, respuesta, continuación y pregunta repetida sin consumir reintentos por esperar. |
| A4 | `Directorio` → acciones del índice → vecindario del commit → preparación del implementador. Se verifica la selección de archivos relacionados y que el auditor no recibe ese contexto. |
| A5 | `Impacto` → análisis del candidato → comprobación de misión y de integración exacta; borrar un archivo o símbolo usado produce `rompe`, y un análisis incompleto no da `bien`. |
| A6 | `Seguridad` → adaptador OSV nativo → caché del motor → candidato exacto. Secretos, suplantaciones y vulnerabilidades conocidas producen `rompe`; el fallo o caducidad de la consulta requiere revisión. No se consultó OSV real. |
| A7 | `FasesResumen` importa `Veredicto` al revisar → analizar/integrar → peor nivel del registro; la aprobación se liga al candidato, destino y hallazgos. Biblioteca participa también en la vía automática. |
| A8 | Se confirmó el guardia antes de la misión y de cada CLI, con reserva atómica, bloqueo por cuenta y escalera sin repetir la llamada. **Faltaba dinero:** se añadió presupuesto estimado en USD para Claude, con interfaz, validación, persistencia y pruebas. Codex/Gravity quedan bloqueados mientras ese presupuesto está activo. Sigue pendiente un tope monetario compatible con esos proveedores y un límite estricto de facturación. |
| L1 | `Skills` → catálogo/detalle → IPC → adaptador nativo y esquema del motor. Las ocho categorías muestran contenido, autor, licencia o su ausencia y revisión de terceros; GitHub de respaldo también pasa por Tauri. |
| L2 | Rankings/empresas → servicio → acciones nativas → consultas y caché del motor. Las listas muestran fuente, fecha y alcance; las empresas distinguen oficial/comunidad sin inventar componentes. |
| L3 | Preparar → revisar todos los archivos → aprobar commit/SHA-256 → instalar/actualizar/quitar por proyecto. El candado protege propuesta, manifiesto, escritura y consumo único. No se ejecutan instaladores. |
| L4 | Instalados → estado de uso → archivos y contexto → proveedor real del implementador. La suite aislada pasa por Claude, Codex y Gravity y excluye auditor/supervisor. La pantalla declara que falta verificar las sesiones reales; no se certifican aquí. |
| L5 | Preparar MCP/plugin → mostrar ejecución/conexiones → guardar apagado → confirmación reforzada → configuración MCP de Claude aislado. Codex/Gravity no activan MCPs y la interfaz lo indica. Falta el recorrido con el CLI real de Claude. |

### A8: presupuesto agregado y límites explícitos

- Cambios solo en carpetas A (`cerebro/cupos` del motor y `modulos/cerebro` de
  interfaz). No se tocaron compartidos, contratos fijos, registro ni carpetas B.
  El comando `cerebro` y `guardarCupos` ya transportan la configuración completa;
  no necesitan otro enganche nativo ni otra ruta de ejecución.
- `gasto.rs` mantiene centavos enteros; `gasto.ts` valida importes decimales sin
  redondeos de coma flotante. `Gasto.svelte` conserva tokens, etiquetas, foco y
  bloqueo del formulario existente. Se importa dentro del chunk diferido Cupos.
- El campo opcional `config.gasto` acepta presupuesto diario y por invocación,
  más aceptación explícita de la estimación. El estado anterior sigue leyendo
  con gasto desactivado y `reservado_centavos = 0`, sin migraciones ni escrituras
  al arrancar. Se conserva versión 1 por ser una ampliación optativa del almacén
  propio; no cambia ningún tipo de `contratos/`.
- La reserva y el contador usan el mismo candado/archivo atómico existente. Se
  reserva el menor valor entre máximo por invocación y saldo diario antes de
  lanzar el CLI; no se devuelve dinero reservado aunque el proceso falle. Al
  cambiar reglas, desactivar o reiniciar se conserva la reserva del día. Solo
  avanzar al próximo día UTC la renueva; retroceder el reloj no la devuelve.
- Se inserta `--max-budget-usd` antes de `-p`, preservando prompt, aislamiento y
  modelos. El resultado `error_max_budget_usd` pausa con el mecanismo existente
  `CEREBRO_CUPOS_ESPERA`, conserva el recibo real y no escala a un modelo más caro.
  No se reintenta ni se cambia de proveedor. Una misión mixta se detiene antes
  del supervisor si algún participante es incompatible con el presupuesto.
- Decisión nocturna: no inventar tarifas ni convertir tokens/invocaciones en
  dinero. El [límite documentado por Claude](https://code.claude.com/docs/en/cli-reference)
  se basa en su estimación de API, puede sobrepasarse y requiere Claude Code
  2.1.217 o posterior para el comportamiento de corte indicado. La interfaz pide
  aceptar esa limitación y aclara que no cubre MCPs/servicios externos ni detiene
  llamadas ya iniciadas. Un presupuesto reservado **no es un cobro observado**.
  No se promete un tope estricto de factura ni soporte monetario para los otros
  dos CLIs. No se consultaron precios, sesiones o servicios reales.

### Verificación de esta segunda revisión

- `bun test src`: **641 correctas, 0 fallos** (dos nuevas pruebas de dinero).
- `bun run check`: **0 errores, 0 avisos**; 784 archivos, máximo 899 líneas.
- `bun run build` y `bun run build:movil`: correctos. El presupuesto permanece
  dentro de Cupos diferido; no hay dependencias, temporizadores, sondeos o
  inicializadores nuevos. Detector mecánico de los dos componentes: sin hallazgos.
- `cargo test --offline --manifest-path fiber-rs/Cargo.toml`: **382 correctas,
  13 fallos de entorno, 2 ignoradas preexistentes**. La línea base ejecutada antes
  de editar tenía 376 correctas y los mismos 13 fallos: listeners denegados y
  `sandbox-exec: sandbox_apply: Operation not permitted`.
- Las seis pruebas Rust nuevas cubren concurrencia, saldo final, fallo al iniciar,
  proveedores incompatibles, precomprobación de misión mixta, cambio de reglas,
  renovación UTC/reloj atrasado, lectura de datos anteriores, validación y
  preservación de argumentos. Una usa el proveedor de producción con aislamiento
  de prueba y comprueba recibos y ausencia de escalada al llegar al límite.
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`: **113 correctas,
  7 fallos por listeners denegados**, iguales a la línea base documentada.
- Suites de integración Fiber ejecutadas aparte (`--test '*'`): **71 correctas
  en nueve suites**. Repetir aisladamente el flujo API conocido vuelve a fallar
  en `API_BIND_FAILED`, antes de ejecutar la misión. `git diff --check`: correcto.
- No se ejecutaron instalaciones, descargas de dependencias, proveedores reales,
  Playwright, Chromium, Electron, Node ni operaciones Git de escritura.

Pendiente: repetir pruebas Rust con permisos de listeners/aislamiento; sesiones
reales L4 y MCP real L5; renderizado, teclado y lector de pantalla en WebKit/Tauri,
Windows/Android físicos y mediciones de arranque/memoria/binario/fluidez. El build
y el detector no certifican estos puntos. A8 conserva una limitación funcional:
presupuesto monetario solo estimado en Claude; faltan soporte en Codex/Gravity y
un tope estricto de facturación que los adaptadores actuales puedan garantizar.

## Cierre de recorridos A1–A8 y L1–L5 (1 de diciembre de 2026)

Esta revisión continúa el trabajo parcial encontrado al comenzar. El estado de abajo
prevalece sobre las descripciones históricas de Fase 0. Se siguieron interfaz,
servicio, comando nativo, motor y sus llamadas; no se usó la existencia de archivos
como prueba de funcionamiento. No se modificaron carpetas de Persona B.

| Fila | Recorrido contrastado contra «Listo cuando» |
| --- | --- |
| A1 | `Memoria.svelte` → servicio de Cerebro → `cerebro(listar/activar/desactivar/borrar)` → `almacen.rs` y `notas.rs` → preparación y fin de misión. Las pruebas entregan notas de una tarea a otra, incluidas escrituras concurrentes, y excluyen proyectos/archivos ajenos. Optativo por proyecto. |
| A2 | Memoria presenta las lecciones del motor. `ProveedorMisionReal` registra fallos de implementación, pruebas y auditoría; `lecciones.rs` redacta, acota y entrega evidencia al siguiente implementador. Se completó el enganche que faltaba para implementación (salida no nula y errores del proveedor/comprobaciones). Preguntas, esperas por cuota y cancelaciones no se convierten en lecciones. Las pruebas comprueban el siguiente prompt y la separación del auditor. |
| A3 | `Preguntas.svelte` → `cerebro(preguntas/responder/cancelar_pregunta)` → evidencia/conciliación del objetivo → cola del operador → despacho nativo. Las pruebas recorren detención, reinicio, respuesta y una nueva pregunta, sin gastar un reintento por esperar. La descripción del canal se entrega con la memoria habilitada; no se agrega una instrucción a proyectos que no la usan. |
| A4 | `Directorio.svelte` → acciones `directorio_*` → índice del commit y selección de relaciones → `Modulo::contexto` del implementador. Prueba con el proveedor de producción y aislamiento de prueba: recibe el vecindario pertinente, sin archivos ajenos ni contexto del auditor. Cálculo explícito, límites y caché por commit. |
| A5 | `Impacto.svelte` → `impacto_*` → análisis del candidato → comprobaciones de misión e integración. Las pruebas borran archivos/símbolos usados y obtienen `rompe`; el análisis parcial requiere revisión. Es un análisis estático acotado, con limitaciones visibles. |
| A6 | `Seguridad.svelte` → `seguridad_*` → cambios/secretos/paquetes → consulta OSV únicamente en el adaptador nativo → caché y comprobaciones del candidato exacto. Las pruebas obtienen `rompe` por secreto, suplantación de nombres y vulnerabilidad informada; una respuesta ausente o caducada requiere revisión. No se consultó OSV real. |
| A7 | Botón existente de revisión de fase → importación diferida de `Veredicto.svelte` → `veredicto_analizar/integrar` → peor nivel de `contratos/` → comprobación del candidato y aprobación ligada a su huella. Se completó el contexto de Biblioteca tanto en la pantalla como en la integración sin aprobación. Prueba nueva: dañar instalados invalida una revisión anterior, aparece como `revisar` y bloquea el camino automático sin cambiar HEAD. |
| A8 | `Cupos.svelte` diferido → `cupos_*` → cuenta/cuota nativa y control antes de misión y de cada invocación. Pruebas de bloqueo por perfil/proveedor, reserva atómica, espera sin sustitución, reinicio y escalera sin repetir una llamada. Decisión conservada: el tope mide invocaciones por día UTC, no dinero; no se inventan precios ni equivalencias monetarias. Las escaleras y la memoria de cuotas empiezan apagadas. |
| L1 | `Skills.svelte` → catálogo/detalle → servicios IPC → `biblioteca` nativa → esquema, consultas y caché del motor. Las ocho categorías muestran contenido, autor, licencia (o ausencia) y revisión de terceros. Se cerró la salida heredada que aún podía consultar GitHub con `fetch` desde la interfaz: producción usa siempre el adaptador nativo; sin Tauri informa que requiere el motor local. |
| L2 | Rankings y empresas → `rankingsServicio.ts` → acciones nativas → `rankings.rs`/`empresas.rs`. Las cuatro listas y las empresas muestran fuente/fecha/alcance del dato; distinguen oficial/comunidad y ausencia de componentes. Pruebas de filtros, respaldo de caché y datos parciales, sin inventar cifras. |
| L3 | Catálogo o Mis instalados → preparar propuesta fijada a commit → mostrar todos los archivos → aprobación de SHA-256 → instalar/actualizar/quitar en datos del proyecto. Se completó la protección de escrituras concurrentes y de manifiestos dañados; las propuestas se consumen una sola vez incluso entre hilos. Se reutiliza el reemplazo atómico existente, incluido Windows, en lugar de borrar el destino antes de renombrar. |
| L4 | Mis instalados → estado de uso → contexto y archivos aportados → implementador del ejecutor real. Las pruebas aisladas cubren Claude, Codex y Gravity; el auditor y supervisor no reciben las instrucciones ni permisos del catálogo. Un fallo de lectura o integridad ahora requiere revisión antes de invocar, en vez de omitirse silenciosamente. Falta ejecución con las tres sesiones reales; la interfaz ya informa esa limitación. |
| L5 | MCPs y plugins → contenido y análisis de ejecución/conexiones → aprobación para guardar apagado → segunda confirmación para activar → configuración MCP del implementador de Claude aislado. Las pruebas cubren actualización apagada, integridad, hooks/ajustes/mods bloqueados y ausencia de MCPs en Codex, Gravity y auditor. Se completó el mismo bloqueo de escritura en aprobación/activación/desactivación/borrado. Falta el CLI real de Claude. |

### Cambios de conexión y decisiones nocturnas

- Compartidos mínimos: `proveedor_real.rs` completa el registro de fallos de
  implementación en el enganche A2 existente; `fases_integracion.rs` transporta
  proyecto/datos hasta las dos rutas de comprobación; `contratos/motor.rs`
  consulta la activación de Biblioteca del proyecto actual. No cambia `Tarea`,
  `Modulo`, los ejemplos JSON, los registros ni los contratos entre A y B.
- `biblioteca::comprobaciones_activas` no materializa una copia si el proyecto
  no tiene manifiestos de instalados, aunque otro proyecto use Biblioteca.
  Los errores del almacén conservan la comprobación y producen revisión.
- Se mantiene el patrón de aislamiento de fallos del registro: la preparación
  fallida no entrega archivos/instrucciones parciales ni se trata como éxito.
- El candado de Biblioteca abarca lectura de propuesta, lectura del manifiesto,
  cambio de contenido, escritura atómica y consumo de propuesta. Se libera el
  archivo antes del cerrojo de hilo para evitar rechazos espurios del siguiente
  hilo. No hay un trabajador ni un candado persistente nuevo al arrancar.
- El comando nativo de Biblioteca respeta `ORCHESTOR_DATA_DIR`/`CASTOR_DATA_DIR`,
  igual que el motor: con raíz configurada usa `<raíz>/biblioteca`; sin ella
  conserva `<app_data_dir>/biblioteca`, hermana del `fiber` predeterminado.
  No se migran ni borran datos de una raíz anterior.
- No se añadieron dependencias, inicializadores, sondeos, efectos, recursos
  visuales ni cambios de tokens. Se conserva el texto de Memoria actualizado
  para explicar las lecciones de implementación. Sin instalaciones, descargas,
  credenciales, servicios reales ni operaciones Git de escritura sobre este árbol.

### Verificación de esta revisión

- `bun test src`: **639 correctas, 0 fallos**.
- `bun run check`: **0 errores, 0 avisos**; 779 archivos, máximo 899 líneas.
- `bun run build` y `bun run build:movil`: correctos. El build de escritorio
  mantiene los chunks diferidos de Cerebro, Cupos, Veredicto y Skills.
- `cargo test --offline --manifest-path fiber-rs/Cargo.toml`: **376 correctas,
  13 fallos de entorno y dos ignoradas preexistentes**. Coinciden con la línea
  base: listeners locales y `sandbox-exec` denegados. Repetir aisladamente la
  API vuelve a dar `API_BIND_FAILED` antes de ejecutar una misión.
- Cerebro: **54 correctas**; las cuatro pruebas nuevas de persistencia de
  Biblioteca también pasan. Cubren concurrencia, propuesta de uso único,
  manifiesto dañado conservado, candado de otra instancia y proyectos sin uso.
- Las nueve suites de integración de Fiber, ejecutadas aparte porque Cargo se
  detiene tras los fallos unitarios, pasan: **71 correctas, 0 fallos**.
- Tauri: la suite completa, repetida después del ajuste de carpeta de Biblioteca,
  mantiene los **113 éxitos y siete fallos por listeners denegados** documentados
  en la unión. No se alteraron ni omitieron pruebas por permisos.
- `cargo clippy --offline --all-targets` de ambos crates: **sin errores**;
  12 avisos en Fiber y 29 en Tauri. `git diff --check`: correcto.

Pendiente de verificación permitida por el entorno: repetir las pruebas de
listeners/aislamiento fuera de este sandbox; sesiones reales de Claude, Codex
y Gravity, MCP real de Claude, OSV y fuentes del catálogo; renderizado/foco/
lector de pantalla en Tauri/WebKit y Windows/Android reales; mediciones de
arranque, memoria, binario y fluidez en hardware. No se ejecutó Playwright,
Chromium, Electron ni Node. El build no certifica esos recorridos ni mediciones.

## Unión de Cerebro y Biblioteca (1 de diciembre de 2026)

- Se conservan las decisiones y verificaciones de A1–A8 junto con los enganches L4/L5. La unión automática de `agents.rs`, `proveedor_real.rs` y `contratos/motor.rs` mantiene tanto el ámbito de Cerebro y su control de cupos como el contexto de proyecto/datos de Biblioteca; no cambia los tipos ni ejemplos del contrato.
- Única resolución de código compartido: `src-tauri/src/auth_github.rs`, dentro de pruebas. Se conserva el subproceso aislado de Cerebro y las comprobaciones acotadas de liberación/cierre del puerto de Biblioteca. Solo se reintenta `AddrInUse`, durante un máximo de dos segundos; otros errores siguen fallando. No se modifica la autenticación de producción. Decisión nocturna: mantener ambas defensas frente a descriptores heredados durante pruebas paralelas.
- No se modifican carpetas de Persona B, dependencias, arranque, tokens ni registro de módulos. Cerebro y Skills conservan sus entradas `import()` en el registro; los cambios de esta resolución no agregan código de producción.
- Verificación de la unión: `bun test src` pasa con **638 pruebas**, `bun run check` sin errores ni avisos, compilaciones web de escritorio y móvil correctas. Ningún archivo supera 950 líneas (máximo: 899). Búsqueda global, incluidos archivos ocultos e ignorados salvo Git, dependencias y productos de compilación: sin marcas de conflicto. `git diff --check` correcto.
- `cargo test --offline` de Fiber: **370 correctas, 13 fallos de entorno y dos ignoradas preexistentes**. Los fallos coinciden con la línea base: listeners denegados y `sandbox-exec: sandbox_apply: Operation not permitted`. El flujo API repetido aisladamente vuelve a fallar en `API_BIND_FAILED`, antes de ejecutar la misión. Las nueve suites de integración, ejecutadas aparte porque Cargo se detiene tras los fallos unitarios, pasan: **71 pruebas**. Pasan las pruebas de Cerebro, Biblioteca, contratos y los ejecutores simulados de Claude/Codex/Gravity, incluida la ausencia de aportes cuando no hay instalados y la separación del auditor.
- `cargo test --offline` de Tauri: **113 correctas y siete fallos** al abrir listeners locales: OAuth, transporte y cinco pruebas nuevas de Biblioteca (dos de instalación, dos de transporte/red y una de aprobación reforzada). Las de Biblioteca fallan en `TcpListener::bind("127.0.0.1:0")`, antes de descargar o analizar respuestas. No se omiten ni se debilitan pruebas. Clippy `--offline --all-targets`: ambos crates sin errores; 12 avisos en Fiber y 29 en Tauri, fuera de esta resolución.
- Pendiente: repetir las pruebas que requieren listeners/aislamiento en una sesión que los permita; proveedores reales, renderizado/accesibilidad en Tauri/WebKit, Windows/Android reales y mediciones de rendimiento en hardware. No se ejecutaron instalaciones, descargas, servicios reales, Node ni Playwright. Se conservó `CARGO_TARGET_DIR`; no se agregaron dependencias ni operaciones Git de escritura en este árbol.
- El índice de Git seguirá mostrando los dos archivos como no resueltos hasta que el script haga `git add`: se quitaron las marcas del contenido sin modificar el índice, según la instrucción de no ejecutar operaciones Git de escritura.

## A8 · cupos, tope y escalera (1 de diciembre de 2026)

- **Cerebro → Abrir cupos y modelos** configura las misiones de todos los proyectos de esta PC. La vista, su modelo puro y sus servicios están en el módulo Cerebro; `Cupos.svelte` se importa únicamente al abrir esta sección del panel ya registrado y diferido. No hay inicializadores, observadores, sondeos ni temporizadores nuevos. Se conservan Grafito y rojo, los tokens vigentes, texto ajustable, controles de 44 px, foco visible y estados de carga/error/vacío. No se reemplaza el escritorio ni se modifica ninguna carpeta de B.
- **Todo lo que cambia la conducta comienza desactivado:** recordar cuotas, tope diario y escaleras. Consultar el estado ausente o ejecutar misiones sin activación no crea archivos; se conservan las solicitudes y salidas habituales. Los controles cubren supervisor, implementador/reparación, auditor y redactor de plantillas. No abarcan el chat del asistente ni terminales manuales. No hay consultas de cuota ni procesos adicionales al arrancar la app. La comprobación se realiza bajo demanda al iniciar una misión y justo antes de cada invocación.
- Motor separado en `fiber-rs/src/cerebro/cupos/`: estado/configuración y conciliación, almacén, señales y control de invocaciones. Acciones del comando existente: `cupos_estado`, `cupos_guardar` con `{config:{recordar,diario,escalera}}` y `cupos_confirmar` con `{clave,confirmado:true}`. `diario:null` desactiva el tope; `escalera:{}` conserva los modelos habituales. El adaptador Tauri de Cerebro agrega `cupos_cuenta` y `cupos_consultar` con `{proveedor,cuenta}`. La identificación y las lecturas de disco se ejecutan en `spawn_blocking`; configurar o confirmar nunca despierta agentes.
- Cuotas agotadas: se reconoce una señal de error del CLI (también JSON de error con salida cero) y se guarda el proveedor y la identidad SHA-256 de su perfil real. No se guardan nombres/rutas de perfiles, credenciales, prompts ni respuestas. Los alias `agy`/`antigravity` comparten identidad; las cuentas y proveedores distintos permanecen independientes. Se aceptan fechas Unix explícitas (`resetsAt`, `reset_at`, `resets_at`) o `retry_after` en segundos; no se adivinan fechas ni zonas horarias a partir de prosa. Sin fecha fiable, el bloqueo es indefinido hasta confirmar disponibilidad. Errores concurrentes conservan el plazo más largo; una fecha desconocida prevalece. Las invocaciones que ya estaban en curso no se cancelan.
- **Reutilización de Cuotas:** el listado usa su servicio existente; consultar llama a su comando nativo `cuota_cuenta`, con la caché y los plazos existentes, y presenta sus ventanas con el modelo existente. No hay segundo cliente ni protocolo. Solo Tauri entrega lecturas al motor: IPC no acepta un resultado de cuota aportado por la interfaz. Una lectura anterior al bloqueo, fallida o incompleta no libera la cuenta. Se exige disponibilidad en ambas ventanas para liberarla automáticamente mediante la consulta; una ventana agotada basta para bloquear, aunque la otra no pueda leerse. Se conserva el límite de caché de cinco minutos y se informa si es necesario esperar una lectura más reciente.
- **Decisión nocturna de reanudación:** no se crea un trabajador ni una reanudación automática. La tarea queda en espera del operador y se continúa con el botón existente **Continuar fase · gastará cuota del agente**. Antes de preparar una misión normal se comprueban las cuentas de todos sus roles: una implementadora bloqueada impide gastar primero en el supervisor disponible. Cada invocación vuelve a comprobar cuota/tope para cubrir carreras y cambios durante una misión. Al alcanzar la fecha de reinicio informada puede volver a intentarse; si el proveedor sigue agotado, el nuevo error lo bloquea otra vez. Sin fecha, Cuotas debe confirmar disponibilidad, o la persona debe marcar **Comprobé que esta cuenta volvió a tener cuota** y confirmarlo expresamente. Claude/Gravity todavía no ofrecen una lectura compatible en Cuotas; se indica esa limitación y se usa la confirmación humana. Confirmar no ejecuta ni reanuda tareas por sí mismo.
- Tope **de invocaciones, no de dinero**, global por PC y día UTC (00:00). Entre 1 y 1000000, opcional. Cuenta las reservas efectivamente autorizadas por este control mientras alguna regla está activa, incluso si el proceso no llega a arrancar; no reconstruye consumo anterior ni el de otras aplicaciones. La reserva usa bloqueo de hilo y de archivo y reemplazo atómico, sin retener el bloqueo durante el CLI. La comprobación previa de misión no reserva: la reserva por invocación impide sobrepasar el tope con misiones paralelas. Un reloj que retrocede no devuelve presupuesto. Cambiar/desactivar reglas no borra el contador del día.
- Escalera opcional por proveedor: entre dos y ocho identificadores distintos, en el orden de menor a mayor costo indicado por la persona, sin modelos ni precios precargados. Sustituye el modelo del rol conservando esfuerzo, permisos, instrucciones y resto de argumentos. El peldaño se conserva por perfil y rol (reparación comparte implementador); un fallo no nulo del CLI avanza para el **próximo turno autorizado**, y un proceso exitoso devuelve ese rol al modelo económico. No repite la ejecución dentro de la llamada, no cambia de proveedor, no escala por cuota, sesión o cancelación, y no interpreta un FAIL de auditoría o pruebas como una comparación de precios/calidad. Cambiar la lista reinicia sus peldaños. La elección explícita de escalera prevalece sobre el modelo fijado en el manifiesto; se explica antes de guardar.
- Esperas de cuota/tope: conservan la identidad de la misión y la variante, devuelven al presupuesto del objetivo solo las reservas sin recibo real, y no consumen reintentos ni disparan sustitución automática. Una conciliación repetida no devuelve presupuesto dos veces. No ocultan cambios de HEAD, cancelaciones ni convierten la misión en verificada; la prueba de aceptación no se marca como fallida por una misión detenida antes de poder ejecutarla. El guardia también se aplica al volver a autorizar: no basta confirmar una tarea para saltarse un bloqueo.
- Persistencia local en `<datos>/cerebro/cupos/estado.json`, `version:1`, máximo 128 KiB y 128 perfiles con estado; hasta cuatro peldaños por perfil. Reutiliza `BloqueoArchivo`, la lectura acotada y el reemplazo atómico existentes. Rechaza enlaces en la carpeta, documento y bloqueo; conserva documentos dañados y detiene la misión con un mensaje de espera si no puede comprobar/guardar el control. Activar no lee ni modifica llaveros ni archivos de credenciales. Cambiar credenciales conservando el mismo perfil conserva también su bloqueo hasta confirmar disponibilidad.
- **Enganches compartidos mínimos, avisados durante el trabajo:** una llamada en `agents.rs` antes de preparar la misión; `proveedor_real.rs`/`proveedor_real/invocacion.rs` concentran los recibos en la invocación común para capturar el modelo efectivo y no duplicarlos, incluyendo al redactor sin agregarle el seguimiento de diffs; tres líneas en `autonomia/intento.rs` concilian la espera y conservan la aceptación pendiente. Se adaptan dos llamadas de pruebas existentes al argumento mutable. Sin cambios de contratos, esquemas compartidos, registro, dependencias, permisos, configuración ni carpetas de Persona B.
- Límites y dudas resueltas: la detección de errores de proveedor es heurística y acotada (últimas 2048 líneas por canal para JSON; texto de salida no nula como respaldo), no una API universal de cuotas. Una fecha expresada solo en texto requiere comprobación humana. El orden económico lo establece la persona; no se consultan tarifas ni se promete un límite monetario. Las plantillas comprueban al auditor al iniciar y al redactor cuando realmente lo necesitan. Estas decisiones evitan consultas extra, reintentos ocultos y ejecución innecesaria de modelos.

### Verificación de A8

- `bun test src`: **616 correctas, cero fallos**; dos pruebas nuevas del modelo puro. `bun run check`: cero errores/avisos, ningún archivo supera 950 líneas. Compilaciones de escritorio y móvil correctas. Cupos queda en un fragmento diferido de **8607 bytes JS (3638 gzip)** y 1,57 kB CSS; no se arrastra a la app móvil. Detector de diseño sin hallazgos en las dos vistas tocadas. `git diff --check`: correcto.
- Diez pruebas nuevas de motor en verde: configuración/comando, ausencia de escrituras con controles apagados, reservas concurrentes (dos procesos autorizados de ocho solicitudes), cambio de día/reloj hacia atrás, bloqueo por cuenta/proveedor, fechas conocidas y desconocidas, lecturas fallidas/incompletas/anteriores al bloqueo, confirmación explícita, escalera por rol sin reejecución y con esfuerzo conservado, errores de sesión, respuesta normal sobre cuotas, JSON de error con salida cero y al final de una salida larga, almacén dañado/enlaces y desactivación durante una invocación. El recorrido usa el proveedor real con aislamiento de prueba: comando → bloqueo → recibo con modelo/código real → ninguna nueva invocación → conciliación idempotente → aprobación existente sin sustitución. Verifica también el redactor y que el ejecutor completo frena antes de preparar o lanzar otros roles. Las respuestas de proveedor solo se simulan dentro de pruebas; no hay datos de demostración en la interfaz.
- Prueba nativa nueva en verde: consultar/configurar no despierta agentes, no escribe al consultar un estado ausente y conserva validación de la confirmación. Pasan las tres pruebas de Cerebro en Tauri. Las **nueve suites de integración de Fiber: 71 correctas**, ejecutadas aparte después de los fallos unitarios de entorno.
- Suites completas finales con `cargo test --offline`: Fiber **347 correctas, 13 fallos y dos ignoradas preexistentes**; Tauri **106 correctas y dos fallos**. Coinciden con la línea base: listeners denegados y `sandbox-exec: Operation not permitted`. La API repetida aisladamente vuelve a fallar en `API_BIND_FAILED`, antes de ejecutar la misión. No se omiten ni debilitan pruebas. Clippy `--offline --all-targets` de ambos crates sin errores ni avisos nuevos (tres avisos ajenos a A8 en Fiber; once en Tauri).
- Pendiente: cuotas/CLIs reales (sin contactar servicios durante esta tarea), renderizado y accesibilidad en Tauri/WebKit, Windows/Android reales y mediciones comparativas de arranque, memoria, tamaño nativo y fluidez en hardware. No se ejecutaron Node, Playwright, Chromium ni Electron; no hubo instalaciones, descargas, migraciones, modificaciones de credenciales, servicios reales ni operaciones Git de escritura en este árbol. Se conservó `CARGO_TARGET_DIR`; los repositorios de pruebas solo viven en carpetas temporales.

## A7 · veredicto único (1 de diciembre de 2026)

- En **Fases → Integrar fase** se abre una revisión dentro del detalle existente. Muestra **Puedes traerlo**, **Revisa esto antes** o **No lo traigas** según el peor nivel calculado por `contratos::veredicto`; la interfaz no recalcula ni rebaja el nivel. Los hallazgos quedan plegados y agrupados por `origen`, con mensaje, archivo y línea cuando existen. Se conservan los tokens Grafito y rojo, foco visible, texto ajustable y `plegable` para movimiento reducido. No es otro panel del escritorio: usa el acceso ya registrado de fases y un `import()` exclusivo al pulsar Integrar.
- Motor en `fiber-rs/src/cerebro/veredicto/`; modelo puro, interfaz y servicios separados en el módulo Cerebro. Acciones del comando existente: `veredicto_analizar` con `{id,tarea}` y `veredicto_integrar` con `{id,tarea,huella,confirmado:true,aceptar_rompe}`. Tauri conserva `spawn_blocking` y usa el cerrojo de Objetivos al integrar. Revisar no inicia agentes ni consume cuota, no consulta la red ni ejecuta comandos del proyecto; solo ejecuta las comprobaciones locales que la persona ya habilitó. No activa A5/A6 implícitamente.
- El candidato es el commit exacto de la rama verificada, comprobado en la copia temporal existente de los contratos, nunca el árbol editable. Las pruebas y la auditoría son las de la verificación previa de la fase; se dice expresamente que esta revisión no las vuelve a ejecutar ni arranca la aplicación. Impacto/Seguridad desactivados y áreas todavía sin comprobaciones se enumeran como **no ejecutadas**. Un fallo del módulo mantiene su hallazgo `revisar`; un fallo que impide preparar el candidato muestra error y no ofrece integrar. Un informe vacío solo significa ausencia de hallazgos en lo comprobado.
- Confirmar vuelve a ejecutar las mismas comprobaciones bajo la compuerta serial. La huella SHA-256 incluye el informe, identidad Git del proyecto, objetivo, tarea, revisión del plan, base, candidato, HEAD y rama destino. Si cambian, hay que volver a revisar. No se persisten aprobaciones ni informes. Se comprueban otra vez HEAD, rama candidata y limpieza local al terminar el análisis. Se conservan las validaciones previas, los conflictos y su recuperación, la actualización del objetivo y la limpieza de la rama existentes.
- Con `rompe`, la casilla **Entiendo los hallazgos «rompe» y acepto integrar con ese riesgo** comienza desmarcada y habilita una acción distinta: **Integrar de todos modos con rompe**. El motor exige `aceptar_rompe:true` además de `confirmado:true` y la huella vigente. Sin ambos no hay fusión. `.quimera/` sigue siendo un rechazo incondicional, incluso con aceptación; tampoco se eluden cambios locales, fases no verificadas ni candidatos modificados después de verificarse.
- **Enganches compartidos mínimos, avisados durante el trabajo:** `contratos/motor.rs` extrae `hallazgos_integracion` de la comprobación existente y ofrece la lista de áreas sin comprobación; `comprobar_integracion` conserva firma y conducta, delegando y exigiendo `bien`. No se cambia ningún tipo, trait, esquema JSON ni ejemplo de los contratos. `fases_integracion.rs` conserva su entrada original y agrega una entrada interna con aprobación revisada; la entrada original sigue deteniéndose ante `revisar`/`rompe`. `persistente/FasesResumen.svelte` sustituye únicamente la confirmación genérica por la carga diferida de la revisión de Cerebro. Ninguna carpeta de B se modifica.
- Decisiones nocturnas: `revisar` puede integrarse por decisión humana; `rompe` solo con la aceptación reforzada solicitada. La confirmación heredada de una base serial (`confirmarIntegracion`, sin fusión de rama de fase) conserva su contrato. Los módulos de B futuros deben informar comprobaciones parciales o fallidas mediante `Hallazgo`, según el contrato vigente. No se añaden MCPs, dependencias, cachés, migraciones, sondeos ni tareas de arranque. La comprobación temporal se limpia con el mecanismo existente; un programa externo que modifique Git durante la fusión sigue fuera del cerrojo del proceso.

### Verificación de A7

- `bun test src`: **614 correctas, cero fallos**. `bun run check`: cero errores/avisos; ningún archivo supera 950 líneas. Compilaciones de escritorio y móvil correctas; `Veredicto` queda en fragmento diferido (4,62 kB JS, 2,03 kB gzip, y 1,61 kB CSS). No es una medición comparativa de arranque ni del tamaño del binario nativo.
- Dos pruebas nuevas del modelo puro cubren los tres títulos, agrupación por origen sin perder hallazgos y aceptación distinta de `rompe`. Cuatro pruebas del motor pasan: comando → informe → integración real en repositorios temporales, niveles `bien`/`revisar`/`rompe`, ninguna escritura en Cerebro sin activarlo, confirmación ausente, invalidación por candidato/destino/rama/configuración/revisión, fallo del almacén y rechazo de `.quimera/`. Prueba nativa adicional: las acciones se delegan sin despertar agentes y rechazan parámetros incompletos.
- Detector de diseño: sin hallazgos en la vista nueva; una advertencia por el borde lateral preexistente de la línea de fases, que se conserva. `git diff --check`: correcto.
- Suites completas con `cargo test --offline`: Fiber **337 correctas, 13 fallos y dos ignoradas**; Tauri **105 correctas y dos fallos**. Son los fallos de la línea base: listeners denegados y `sandbox-exec: Operation not permitted`. La API repetida aisladamente vuelve a fallar en `API_BIND_FAILED`, antes de ejecutar la misión. No se debilitaron ni omitieron pruebas. Clippy `--offline --all-targets` de ambos crates: sin errores; cuatro avisos existentes en Fiber y once en Tauri, fuera de A7.
- Las nueve suites de integración Fiber, ejecutadas aparte porque Cargo se detiene tras los fallos unitarios: **71 correctas**. Pendiente: renderizado, teclado/lector de pantalla en Tauri/WebKit, Windows o Android reales y mediciones de arranque, memoria, tamaño nativo y fluidez en hardware. No se ejecutaron Node, Playwright, Chromium ni Electron, no se instalaron/descargaron dependencias, no se cambió `CARGO_TARGET_DIR` y no se contactaron servicios reales. Sin operaciones Git de escritura en este árbol; las pruebas Git usan únicamente carpetas temporales.

## A6 · secretos y dependencias (1 de diciembre de 2026)

- Motor en `fiber-rs/src/cerebro/seguridad/`: lectura del cambio, manifiestos, almacén y coordinación separados. Adaptador OSV en `src-tauri/src/cerebro/seguridad.rs`; interfaz, modelo puro y servicio dentro de Cerebro, que ya se carga diferido desde el registro. **Sin cambios compartidos ni carpetas de B**: se reutilizan el comando `cerebro`, el trait `Modulo` y el enganche de integración de A5. Solo se amplía la visibilidad interna de `directorio::lectura::comun` para reutilizar su identificación segura del proyecto.
- Uso: elegir un proyecto en Cerebro y abrir **Secretos y dependencias**. **Analizar sin red** compara HEAD con el árbol local, incluidos archivos nuevos y cambios en el índice. **Analizar y consultar OSV** hace además una consulta nativa explícita. Ninguna acción de análisis activa las comprobaciones. **Activar comprobación** habilita el análisis de candidatos de agentes y del commit exacto antes de integrar; **Desactivar comprobación** conserva A1/A4/A5. Abrir el panel solo consulta la activación; no analiza, no usa la red ni escribe datos. No hay sondeos, procesos residentes, inicializadores, nuevas dependencias ni cambios de permisos.
- Acciones del motor: `seguridad_estado`, `seguridad_activar`, `seguridad_desactivar`, `seguridad_analizar`, con `{repo}`. `seguridad_consultar` solo existe en el adaptador Tauri, fuera del hilo de la ventana. No se acepta inyección de respuestas OSV por IPC. Los hallazgos usan `cerebro.seguridad` y los contratos vigentes calculan el peor nivel: secretos, vulnerabilidades o posibles suplantaciones dan **`rompe`**; comprobaciones incompletas dan **`revisar`**. Ambos detienen el avance automático mediante el mecanismo existente.
- Secretos: se comprueban exclusivamente líneas agregadas respecto de la base, sin denunciar secretos antiguos intactos o líneas retiradas. Se reutilizan `secretos::contiene` y el saneador existente del proveedor (claves registradas y sus codificaciones, prefijos de proveedores, JWT, Bearer, claves privadas y valores sensibles del entorno). Se agregan patrones locales de credenciales literales y claves AWS. Se informa la primera ubicación detectada por archivo, nunca el valor, fragmento de código ni parche; una ruta sospechosa tampoco se muestra. Los atributos Git no pueden ocultar líneas (`--text`, sin textconv ni diff externo). Es heurístico: falsos positivos y secretos desconocidos siguen siendo posibles.
- Dependencias directas: se comparan las declaraciones de antes/después de `package.json` (producción, desarrollo, opcionales y pares), `Cargo.toml` (incluidos encabezados de workspace y target) y `requirements*.txt`. Solo se consultan versiones exactas: semver completo en npm, literales `'=1.2.3'` en tablas simples de Cargo y `==` en Python. Rangos, alias, tablas TOML detalladas/inline, dependencias locales/Git, extras, marcadores o inclusiones no resolubles quedan como **`revisar`**; no se inventa una versión a partir de un rango ni se ejecuta el gestor de paquetes. La interfaz muestra `Sin versión exacta`, sin conservar especificadores potencialmente privados. No se recorren transitivas ni archivos de bloqueo. Un manifiesto parcialmente entendido nunca se presenta como comprobación completa.
- Lista local y acotada de nombres populares para npm, crates.io y PyPI; detecta sustitución, inserción, eliminación o transposición adyacente de una letra. La normalización de separadores solo se aplica a PyPI. Es una señal de posible suplantación, no una certificación de intención ni un ranking consultado en vivo; nombres legítimos parecidos también bloquean para revisión humana. Los nombres sospechosos se detectan aun cuando la versión sea un rango.
- OSV: un POST a `https://api.osv.dev/v1/querybatch`, con `reqwest` existente, sin redirecciones ni reintentos. Envía **solo ecosistema, nombre y versión**, sin repositorio, rutas, código, claves, manifiestos ni valores de configuración. Los datos se validan y se descartan metadatos con secretos antes de preparar la consulta. Conexión de cuatro segundos, plazo total de doce, respuesta máxima de 256 KiB. La respuesta debe corresponder en cantidad a las consultas y tener objetos/identificadores válidos; HTTP fallido, JSON inválido, respuesta parcial o falta de red descartan los resultados de esa consulta, incluso los anteriores, dejando **`revisar`**, nunca `bien` por el error. La interfaz asocia cada resultado consultable con su nombre, versión y ecosistema.
- Decisión nocturna: Fiber **no abre conexiones**. Reutiliza respuestas OSV consultadas explícitamente desde Tauri para el mismo nombre/ecosistema/versión durante menos de 24 horas. Una dependencia distinta, una versión nueva, falta de respuesta o fecha caducada/futura requieren revisión. El análisis sin red puede reutilizar una respuesta reciente válida; no afirma haber consultado OSV durante ese análisis. Tras reiniciar tampoco se consulta automáticamente. Si el candidato necesita otra versión, hay que consultar ese cambio desde Cerebro o revisarlo manualmente; no se amplían los contratos para disparar red desde el motor.
- Almacenamiento: `<datos>/cerebro/seguridad/<hash-del-git-común>.json`, `version: 1`, activación independiente y hasta 100 respuestas (metadatos, indicador de vulnerabilidad y fecha; sin código ni texto de OSV). Hasta 128 KiB, bloqueo de archivo y reemplazo atómico existentes; rechaza enlaces y conserva documentos dañados. Corrupción o fallo de lectura producen `revisar`. No se crean archivos mientras no se active o consulte expresamente.
- Límites locales: 256 archivos cambiados, 256 KiB por archivo, 4 MiB acumulados, ocho segundos para las lecturas Git, parches de hasta 1 MiB y lista de rutas hasta 256 KiB. Git conserva las restricciones de A4, incluidos protocolos y descargas diferidas deshabilitados. Se rechazan enlaces, archivos binarios y lecturas incompletas; no se convierten en un informe vacío exitoso. Los archivos seguidos en carpetas de salida también se comprueban. Solo se excluyen `.git` y `.quimera` (reservada y no integrable por los contratos).

### Verificación de A6

- `bun test src`: **612 correctas**, cero fallos. `bun run check`: cero errores/avisos y ningún archivo mayor de 950 líneas. `bun run build`: correcto; Cerebro conserva su fragmento diferido. Se corrigió el desplegable para usar `plegable`, conforme a la prueba del inventario de movimiento.
- Pruebas de Cerebro en Fiber: **38 correctas**, incluidas siete nuevas de A6. Cubren activación/desactivación sin A4, cero escrituras antes del uso, líneas agregadas frente a secretos antiguos, ubicación y ausencia del valor en JSON, patrones de credenciales, atributos Git, carpetas de salida, tres ecosistemas, rangos y nombres parecidos, OSV simulado vulnerable/limpio/ausente/caducado y versiones diferentes, candidato exacto antes de integrar aunque el árbol local esté reparado, almacén corrupto, enlaces y límites. Tauri: **dos pruebas de Cerebro correctas**, incluida la nueva de construcción mínima de consulta y respuestas OSV simuladas válidas, vulnerables, parciales o malformadas; sin HTTP real.
- Suites completas ejecutadas: Fiber **331 correctas, 13 fallos, dos ignoradas** en la ejecución inicial (antes de agregar las dos últimas pruebas, que pasaron en la suite específica); Tauri **104 correctas y dos fallos**. Los fallos coinciden con la línea base: listeners denegados y `sandbox-exec: Operation not permitted`. Se repitió la API aisladamente: mismo fallo al enlazar loopback. No se omitieron ni debilitaron pruebas. Las nueve suites de integración Fiber pasan aparte: **71 correctas**.
- `cargo clippy --offline --all-targets` de ambos crates: cero errores; cuatro avisos previos de Fiber y once de Tauri, fuera de A6. `git diff --check`: correcto. Todos los comandos Cargo se ejecutaron con `--offline` y se conservó `CARGO_TARGET_DIR`.
- Pendiente: consulta OSV real (prohibida en esta tarea), renderizado y teclado/lector de pantalla en Tauri/WebKit, Windows y Android reales, medición comparativa de arranque, memoria, tamaño y fluidez en hardware. No se ejecutaron Node, Playwright, Chromium ni Electron; no hubo instalaciones, descargas, operaciones Git de escritura en este árbol ni contacto con servicios reales. Las fixtures Git solo usan carpetas temporales.

## A5 · impacto (1 de diciembre de 2026)

- Motor en `fiber-rs/src/cerebro/impacto/`: lectura del candidato, símbolos/firmas y coordinación separados. Usa la lectura Git, el analizador léxico y la resolución de relaciones de A4; no incorpora dependencias, modelos, red ni ejecución de código del proyecto. El comando Tauri `cerebro` existente delega las acciones desde su `spawn_blocking`; no necesita cambios nativos, registros ni contratos nuevos. `Impacto.svelte`, modelo puro `impacto.ts` y servicio están dentro del panel Cerebro ya diferido. No se tocan carpetas de Persona B.
- Uso: **Analizar cambios locales** compara HEAD con el árbol editable (también archivos nuevos) y no activa nada. Para las tareas: calcular/activar primero A4 y después **Activar comprobación** en Impacto. Abrir el panel solo consulta configuración; **Actualizar estado** permite refrescarla tras cambiar A4, sin sondeos. Desactivar Impacto conserva A4; desactivar A4 también desactiva Impacto. No hay migración al arrancar, temporizadores, observadores, informes persistidos ni procesos residentes.
- Acciones `impacto_estado`, `impacto_activar`, `impacto_desactivar`, `impacto_analizar`, con `{repo}`. El análisis admite opcionalmente `base_commit` como SHA completo; la interfaz usa HEAD, mientras el motor usa siempre `Tarea.base_commit` y `Tarea.copia`. La activación se guarda como campo opcional `impacto` (predeterminado `false`) en el JSON versionado de A4: mismo bloqueo, validación de enlaces y reemplazo atómico. Se leen los documentos anteriores sin activación implícita; un JSON dañado se conserva y el enganche devuelve `revisar`.
- `Modulo::comprobar` informa `cerebro.impacto`. Un archivo o símbolo borrado con consumidores locales todavía presentes produce **`rompe`**; cambiar firma, visibilidad o estructura produce **`revisar`**, incluso sin consumidores identificados. Un borrado sin usos identificados queda como hallazgo informativo `bien`, con aviso expreso de que no demuestra ausencia de usos. Los consumidores que desaparecieron o quitaron su referencia no se cuentan. Un renombrado se trata como borrado más alta: si actualiza los imports no se bloquea por el nombre anterior. El peor nivel y la detención automática siguen perteneciendo a los contratos existentes, sin anticipar la pantalla A7.
- Se comparan declaraciones de funciones, flechas, variables con anotación o literales básicos, clases y estructuras de módulo (`interface`, `type`, `struct`, `enum`, `trait`), en TypeScript/Svelte, Rust y Python. Se normalizan espacios y comentarios; cambios solo en el cuerpo de una función no se presentan como cambios de firma. Se reconocen lifetimes de Rust y usos en expresiones del marcado Svelte. Las relaciones del candidato se resuelven contra la unión de rutas antes/después: un import a un archivo borrado sigue siendo visible. La comprobación no depende del alcance declarado para descubrir consumidores fuera de los archivos cambiados.
- Límites: los de A4 por árbol (256 archivos, 64 KiB por fuente, 4 MiB acumulados); ocho segundos por comprobación, hasta 1024 símbolos por archivo, 8192 símbolos del candidato, 2048 relaciones, 256 cambios y 16 consumidores mostrados por cambio. Se calculan relaciones solo del candidato: las de la base no hacen falta para identificar los usos que sobreviven. El informe incluye cuántas referencias del candidato no se resolvieron, incluidas externas, y el total de consumidores en el mensaje. Las fuentes/símbolos/relaciones omitidos por límites o ambigüedad producen `revisar`; errores de lectura nunca se convierten en éxito vacío. Un archivo omitido que todavía existe no se confunde con un borrado. Solo se leen archivos regulares, con validación de rutas y rechazo de enlaces; no se recorren dependencias ni salidas de compilación. El Git endurecido de A4 conserva plazos/captura acotados y la prohibición de protocolos y descarga diferida. Firmas y cuerpos no se guardan; nombres, rutas, mensajes y errores se redactan antes de devolverlos.
- **Enganches compartidos mínimos, avisados durante la tarea:** una condición en `contratos/motor.rs` consulta `cerebro::comprobaciones_activas(repo)` antes de materializar el candidato. No crea un worktree por tener A4 activado: solo cuando Impacto se activó expresamente (o hay un error que debe pasar por `comprobar` y dar `revisar`). Se conserva el indicador público `ACTIVO`, ahora `true`, como capacidad del módulo. Una línea en `fases_integracion.rs::integrar_fase` abre `cerebro::ambito(Some(data))`, que ya existía para las misiones; sin ella, la integración manual no tenía la carpeta de datos y no ejecutaba el chequeo. No cambia ninguna firma, esquema de contrato ni ejemplo.
- Decisiones nocturnas y límites semánticos: es análisis léxico aproximado, no un compilador. Los usos de símbolos se atribuyen por nombre y relación local: homónimos pueden producir falsos positivos; reexportaciones, exportaciones por defecto renombradas y usos indirectos pueden escapar. No se resuelven despacho de métodos, módulos Rust inline, macros, reflexión, imports calculados, aliases personalizados, tipos inferidos complejos, compatibilidad del cuerpo de clases, consumidores fuera del repositorio ni lenguajes no admitidos. El panel expone estas limitaciones, el commit base y estados de carga/error/vacío; usa tokens vigentes y la acción plegable del proyecto. No se declara compatibilidad completa por un informe sin hallazgos. No se agregan herramientas MCP ni consultas automáticas: quedan fuera de A5.

### Verificación de A5

- `bun test src`: **611 correctas**, 0 fallos. `bun run check`: 0 errores y avisos; ningún archivo supera 950 líneas. Builds de escritorio y móvil correctos; Cerebro permanece en un fragmento diferido. Detector de diseño sobre `Impacto.svelte` y `Panel.svelte`: sin hallazgos.
- `cargo test --offline --manifest-path fiber-rs/Cargo.toml cerebro:: --lib`: **31 correctas**, siete nuevas de A5. Cubren comando → informe → hallazgo del contrato, A4 activo sin A5, configuración independiente/desactivación, aliases de imports con nombre, consumidores Rust/Python/Svelte, archivos nuevos, renombrados, cambios de cuerpo frente a firma, estructuras y uniones de tipos, retorno estructural, flechas multilínea, lifetimes, enlaces, límites, almacén dañado y redacción. Se comprueba el commit candidato exacto aunque el árbol editable esté reparado; otra prueba entra por `integrar_fase` sin ámbito de prueba y exige bloqueo antes de cualquier fusión, conservación de HEAD y restauración del ámbito al salir. Los repositorios Git de prueba viven solo en carpetas temporales.
- Suite completa Fiber: **326 correctas, 13 fallos, 2 ignoradas** preexistentes. Completa Tauri: **103 correctas y 2 fallos**. Coinciden con `linea-base.md`: listeners locales denegados y `sandbox-exec: Operation not permitted`. El flujo API se repitió aislado y falla antes de la misión al abrir el listener. No se debilitaron ni omitieron pruebas. Las nueve suites de integración Fiber pasan aparte: **71 correctas**, también tras el ajuste de integración manual.
- `cargo clippy --offline --all-targets` de ambos crates: sin errores, cuatro avisos existentes de Fiber y once de Tauri, fuera de A5. `git diff --check`: correcto.
- Pendiente: renderizado, teclado/lector de pantalla en Tauri/WebKit y dispositivos Windows/Android reales; medición comparativa de arranque, memoria, binario y fluidez en hardware. No se ejecutaron Node, Playwright, Chromium ni Electron, no se instalaron/descargaron dependencias, no se cambió `CARGO_TARGET_DIR` y no se contactaron servicios reales. Sin operaciones Git de escritura sobre este árbol de trabajo.

## A4 · directorio inteligente (1 de diciembre de 2026)

- Motor en `fiber-rs/src/cerebro/directorio/`: almacenamiento/contexto, lectura Git y relaciones separados. El panel diferido existente incorpora `Directorio.svelte`, con modelo puro `directorio.ts` y servicios en `servicio.ts`. Reutiliza el comando Tauri `cerebro`, ya ejecutado en `spawn_blocking`, y el enganche `Modulo::contexto`; no modifica registros, contratos ni carpetas de B. `ACTIVO` sigue en `false`: A4 aporta información, sin comprobaciones del candidato ni worktrees adicionales.
- Uso explícito: en Cerebro, elegir proyecto y pulsar **Calcular y activar**. Abrir el panel solo consulta el estado guardado; no calcula ni activa. Activación independiente de la memoria A1. Desactivar conserva el índice y deja de calcular/entregar contexto. Sin temporizadores, sondeos, procesos persistentes, red, dependencias ni tareas al arrancar. Si nunca se usó A4 no se identifica el repositorio desde este enganche: solo se comprueba la existencia de su subcarpeta de datos.
- Acciones: `directorio_estado`, `directorio_calcular`, `directorio_desactivar`, con `{repo}`. Calcular lee `HEAD`; el motor siempre usa `Tarea.base_commit`. El índice se guarda por SHA y proyecto (SHA-256 de la ruta Git común canónica, también para worktrees), en `<datos>/cerebro/directorio/<proyecto>.json`, `version: 1`. Hasta tres commits, 512 KiB por índice y 2 MiB por documento; bloqueo existente y reemplazo atómico. Un acierto de caché no vuelve a leer fuentes. No se persisten cuerpos de código, objetivos ni texto de imports. Las rutas con secretos registrados se omiten antes de persistir; contexto y errores vuelven a pasar por `secretos::redactar`.
- Lee únicamente blobs regulares del commit: no sigue enlaces del árbol editable, no ejecuta resolutores, compiladores ni código del proyecto. Límite de árbol Git de 2 MiB; hasta 256 archivos `.ts`, `.tsx`, `.svelte`, `.rs`, `.py`, 64 KiB por fuente, 4 MiB acumulados, 2048 relaciones y ocho segundos de cálculo. Excluye `.git`, `.quimera`, dependencias y salidas habituales. Git recibe SHA/objetos validados, entorno limpio, hooks/fsmonitor/reemplazos desactivados, captura y plazo acotados. Git fallido, árbol excedido o almacén inválido produce error; desde el enganche se convierte en `revisar` mediante el contrato vigente. No se presenta como éxito vacío y no se pisa un JSON dañado. Un límite de fuentes/relaciones/análisis deja un índice **parcial**, visible en panel y contexto.
- **Único cambio compartido, avisado durante la tarea:** `fiber-rs/src/proceso.rs` admite `ejecutar_con_entrada` con entrada opcional por tubería; `ejecutar` conserva su firma y delega con `None`, manteniendo cierre, errores, captura y plazos. Permite leer todos los blobs en **un solo `git cat-file --batch`**; la primera versión experimental agotaba el plazo al lanzar un proceso por archivo y fue reemplazada. Una prueba transfiere 128 KiB (más que la tubería) y comprueba también truncado sin bloqueo. Ningún otro consumidor requiere cambios.
- Relaciones estáticas aproximadas: imports TypeScript (incluidos `type`, dinámicos con literal y reexportaciones), scripts de Svelte, `mod` y árboles de `use` Rust (`crate`, `self`, `super`), imports Python y relativos de paquetes. Se ignoran comentarios y cadenas ordinarias; recursión de grupos Rust limitada a 32. Se resuelven extensiones/índices locales y `$lib/`, `@/` convencionales. Dependencias externas, aliases personalizados, rutas por atributos/macros, módulos Rust dentro de bloques inline, `sys.path` y referencias calculadas pueden no resolverse: no es un compilador ni prueba de ausencia de usos. La pantalla lo explica y muestra referencias sin resolver; A5 no se implementa aquí.
- Contexto: máximo un bloque de directorio, hasta 3700 bytes de texto redactado más origen/título (<4 KiB). Reutiliza el envoltorio de información no confiable solo del implementador. Prioriza rutas exactas mencionadas por tarea/objetivo; en alcance amplio busca nombres del objetivo, y para alcances delimitados usa sus coincidencias, hasta 32 semillas y relaciones directas entrantes/salientes. No rellena con archivos arbitrarios si no identifica relacionados. El límite existente de memoria (12 KiB) deja sitio bajo el total de 16 KiB. El directorio informa rutas y relaciones, no entrega cuerpos ni amplía permisos. La vista muestra árbol plegable por carpetas, búsqueda y navegación por relaciones en ambos sentidos, con estados vacíos/error/carga, foco visible y tokens vigentes.
- Decisiones nocturnas: se indexa el commit, no cambios locales sin commit; los índices parciales se reutilizan para evitar recalcular indefinidamente. Actualizar consulta el HEAD actual. Una nueva base se calcula en el siguiente turno solo si se activó A4. No se infiere semántica con modelos ni se modifican instrucciones del auditor. No se necesita cambiar ningún contrato compartido.
- Los protocolos Git y la descarga diferida de objetos están desactivados expresamente (`GIT_ALLOW_PROTOCOL` vacío, `GIT_NO_LAZY_FETCH=1`): un clon parcial con objetos faltantes debe fallar localmente, sin consultar remotos.

### Verificación de A4

- `bun test src`: **610 correctas**, 0 fallos. `bun run check`: 0 errores y avisos, ningún archivo pasa de 950 líneas. Builds de escritorio y móvil correctos. Detector de diseño sobre los dos componentes cambiados: sin hallazgos.
- `cargo test --offline --manifest-path fiber-rs/Cargo.toml cerebro:: --lib`: **24 correctas**. Incluye seis nuevas de A4: comando → índice → contexto del contrato; prompt del proveedor real con ejecutor inyectado, sin agentes externos; archivos ajenos excluidos; activación independiente y desactivación; caché por commit/evicción; cambios sin commit excluidos; analizadores de los tres lenguajes, comentarios, grupos profundos, Unicode, tamaños, plazo, enlaces, secretos y almacén corrupto con `revisar` y conservación del original. La prueba de tubería del capturador compartido pasa en la suite completa.
- La suite completa Fiber da **319 correctas, 13 fallos y 2 ignoradas**, reproduciendo los fallos de permisos de `linea-base.md` (listeners y `sandbox-exec`); la completa Tauri da **103 correctas y 2 fallos** de listeners conocidos (`auth_github` y `quimera::transporte`). No se debilitan ni desactivan pruebas. Las nueve suites de integración Fiber pasan aparte: **71 correctas**.
- `cargo clippy --offline --all-targets`: sin errores; cuatro avisos existentes en Fiber y once en Tauri, fuera de los archivos de A4. `git diff --check`: correcto.
- Pendiente: inspección renderizada y teclado/lector de pantalla en Tauri/WebKit, Windows y Android reales; mediciones comparativas de arranque, memoria, binario y fluidez en hardware. El build confirma el panel separado del arranque, no una medición de rendimiento real. No se usaron Node, Playwright, Chromium ni Electron; no se instalaron/descargaron dependencias ni se cambió `CARGO_TARGET_DIR`. Sin servicios reales ni operaciones Git de escritura sobre este árbol; las fixtures Git viven únicamente en directorios temporales de prueba.

## Comprobaciones tras mp-a3 (1 de diciembre de 2026)

- Causa del fallo intermitente de API: la prueba esperaba 40 ms antes de leer el SSE, que devuelve una instantánea. El hilo podía seguir en `RUNNING`. Ahora espera el estado terminal con plazo monotónico de 5 segundos y exige `VERIFIED` antes de consultar SSE; conserva todas las aserciones HTTP y SSE. Solo cambia código de prueba, sin coste en producción.
- `bun test src`: 609 correctas. `bun run check`: 0 errores y avisos, ningún archivo supera 950 líneas. `bun run build`: correcto. Sin instalación de dependencias.
- `cargo test --offline` de Fiber: 312 correctas, 13 fallos del entorno, 2 ignoradas existentes. La API falla al enlazar loopback (`Operation not permitted`), antes de alcanzar la espera corregida; el resto coincide con las restricciones de listeners y `sandbox-exec` de la línea base. Reproducción individual: misma denegación del listener.
- `cargo test --offline` de Tauri: 103 correctas, 2 fallos de listeners ya documentados (`auth_github` y `quimera::transporte`). No se desactivaron ni modificaron esas pruebas.
- Integraciones de Fiber ejecutadas aparte (`cargo test --offline --test '*'`): 71 correctas en nueve suites. `git diff --check`: correcto.
- Pendiente verificar el flujo API corregido en una ejecución que permita loopback. Decisión nocturna: conservar el contrato actual de instantánea SSE y sincronizar la prueba con la finalización real, sin cambiar el servidor ni aumentar una espera fija.

## A3 · preguntar si se atasca

Se continuó el intento parcial encontrado en este árbol. El implementador puede escribir `.quimera/pregunta.md` (archivo regular, UTF-8, de 1 a 2048 bytes, sin NUL) y terminar su turno con código 0. El proveedor recoge y redacta la pregunta, después de las comprobaciones existentes de secretos y módulos y de comprobar cancelación. También comprueba el alcance antes de devolver la pregunta: salir por este camino no permite saltarse la validación normal del orquestador. No se ejecutan pruebas ni auditoría mientras espera; tampoco se registra una lección de fallo. Un archivo inválido conserva el error y las validaciones habituales: no se convierte en una pregunta válida.

- Responsabilidad propia: `fiber-rs/src/cerebro/preguntas.rs` y sus pruebas; acciones `preguntas`, `responder`, `cancelar_pregunta` en el comando Cerebro existente; adaptador nativo `src-tauri/src/cerebro/`; componentes, modelo puro y servicio en `src/lib/modulos/cerebro/`. Sin comandos registrados nuevos, dependencias, contratos ni carpetas de B.
- La evidencia terminal es `BLOCKED` con motivo `CEREBRO_PREGUNTA`; la tarea persistente queda `EsperandoAprobacion` y el objetivo informa `EsperandoOperador`. Se conserva el identificador de misión como identidad de la pregunta. No aumenta fallos, estancamiento ni intentos por agente; se libera únicamente la reserva de invocaciones que no se usó. **Las llamadas ya realizadas para planificar o preguntar conservan su coste real**. Esperar, listar o reiniciar no llama a ningún proveedor ni reserva cuota adicional. Cancelar también conserva el gasto real y libera la reserva no usada.
- Se reutilizan los JSON versionados y el bloqueo/guardado atómico de objetivos y sus resultados. No se crea otro almacén ni se modifica su esquema. La recuperación existente reconoce la evidencia de pregunta antes de tratarla como fallo; una segunda recuperación no vuelve a conciliarla. Si la app se interrumpe antes de persistir evidencia final y confirmar terminación, conserva la recuperación incierta existente: no inventa una pregunta ni reintenta automáticamente.
- El panel Cerebro, ya registrado y diferido, muestra primero las preguntas del proyecto local seleccionado. Consulta al abrir y con «Actualizar preguntas», sin sondeos, eventos de arranque ni procesos de fondo. Respuesta de hasta 900 caracteres Unicode, foco visible, etiquetas, estados de carga/error/vacío y confirmación para cancelar la tarea; usa los tokens de Grafito y rojo. Borra del estado local los borradores de preguntas que ya no están pendientes. El adaptador nativo sigue ejecutando disco en `spawn_blocking`.
- «Responder y continuar» es la autorización humana explícita para el siguiente turno: persiste pregunta y respuesta en la cola de notas del operador, dirigidas a la tarea y priorizadas para que ambas lleguen juntas aun con notas anteriores. Libera el almacén y despierta el trabajador existente; respeta presupuestos, horario y límites de despacho. Si falla iniciar el hilo, la respuesta se conserva, el objetivo queda pausado y el error indica continuar desde Tareas. La cancelación descarta la tarea y conserva el historial. Objetivos cancelados/vencidos y respuestas repetidas o de otra misión/proyecto se rechazan sin alterar datos.
- Cada pregunta repetida lleva otra misión: una respuesta a la anterior no responde a la nueva. Antes de cada invocación del implementador se elimina únicamente su archivo de pregunta anterior; nunca se lee fuera del worktree ni se aceptan enlaces. Se usa `secretos::redactar` y el saneador existente antes de persistir pregunta/respuesta. La pregunta redactada se acota también a 2048 caracteres para que la expansión de etiquetas de secretos no ocupe todo el turno. `.quimera/` conserva las exclusiones existentes de alcance, diffs, auditor y publicación.
- Enganches compartidos mínimos avisados en la tarea: `proveedor_real.rs` prepara/recoge el archivo; `mission_orchestration.rs` distingue la espera del fallo; `autonomia/intento.rs` concilia sin fallo y omite solo la prueba de aceptación durante la espera; `autonomia/mutaciones.rs` impide saltarse la pregunta con «Aprobar»; `objetivo_reinicio.rs` recupera la espera. `src-tauri/src/objetivos/despacho.rs` coordina la salida del trabajador con la autorización de responder mediante el cerrojo existente: si una tarea pasa a pendiente durante el último paso, vuelve al bucle; si termina, retira su identidad activa bajo el mismo cerrojo. Así una respuesta no pierde el despertar entre la última lectura y la salida del hilo. No se alteran `Modulo`, ejemplos, registros, `lib.rs`, configuración ni dependencias.
- Decisiones nocturnas: pedir ayuda no depende de activar la memoria de A1; escribir el archivo es el uso explícito. Con memoria activada el canal se explica también al implementador; el panel explica el protocolo en ambos casos. Las notas de tipo `pregunta` siguen siendo notas y no pausan. La respuesta no amplía permisos ni cambia modelos o archivos protegidos. Las fases concurrentes conservan la limpieza de su copia no verificada; al continuar reciben pregunta y respuesta sobre la base vigente, sin integrar trabajo sin pruebas.

### Verificación de A3 (1 de diciembre de 2026)

- `bun test src`: **609 correctas**, 0 fallos. `bun run check`: 0 errores, 0 avisos; ningún archivo supera 950 líneas. Builds de escritorio y móvil correctos, Cerebro permanece diferido. Detector de diseño: sin hallazgos en los tres componentes tocados.
- `cargo test --offline --manifest-path fiber-rs/Cargo.toml cerebro:: --lib`: **18 correctas**, incluidas siete de preguntas. Cubren motor real con aislamiento inyectado (sin proveedores reales), evidencia → reinicio → pregunta visible por comando → respuesta en prompt → pruebas y auditoría → tarea verificada; espera sin nuevos despachos/cuota; preguntas repetidas y respuestas antiguas; cancelación del objetivo/fase/pregunta; Unicode, límites, enlaces, secretos y prioridad junto a notas anteriores. Recuperar dos veces no devuelve reserva dos veces. Preguntar con cambios fuera de alcance se rechaza.
- `cargo test --offline --manifest-path src-tauri/Cargo.toml cerebro:: --lib`: **1 correcta**, con almacén temporal real y despertar inyectado: respuesta lista antes del despacho, bloqueo liberado, reenvío rechazado y conservación/pausa si falla iniciar el hilo. No se ejecutan agentes reales.
- Suites completas Rust: Fiber **312 correctas, 13 fallos, 2 ignoradas**; Tauri **103 correctas, 2 fallos**. Reproducen los **13 fallos de permisos de Fiber y 2 de Tauri** documentados en `linea-base.md` (listeners locales y `sandbox-exec: Operation not permitted`); no se omiten ni debilitan pruebas. El flujo API se repitió aislado y falla al abrir su listener. Las nueve suites de integración de Fiber pasan: **71 correctas**.
- `cargo clippy --offline --all-targets` de ambos crates: sin errores; 4 avisos de Fiber y 11 de Tauri, en código ajeno a A3, coincidentes con el informe anterior. `git diff --check`: correcto.
- Pendiente comprobar renderizado y teclado en Tauri/WebKit, Windows y Android reales, proveedores reales y rendimiento de arranque/memoria/binario/fluidez en hardware. No se ejecutaron Playwright, Node, Chromium ni Electron; no se instalaron o descargaron dependencias, no se cambió `CARGO_TARGET_DIR`, no se contactaron servicios reales y no se hicieron operaciones Git de escritura en este árbol.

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

## Notas de enganches compartidos (L4)

- Cambio mínimo y sin romper contratos en `contratos/motor.rs`, `proveedor_real.rs` y `agents.rs`: se añadió `ContextoModulo` por hilo (`contexto_actual` / `con_contexto` con restauración RAII) y `ProveedorMisionReal::con_contexto_modulos(proyecto_id, datos_dir)` para que los módulos (`Modulo::archivos`, `Modulo::contexto`, `Modulo::comprobar`) conozcan el `proyecto_id` y la carpeta de datos activa sin alterar `Tarea`, `Modulo` ni los JSON de `contratos/ejemplos/`.
- `EjecutorAgentes::ejecutar` pasa ese contexto en las llamadas de preparación y comprobación, nunca al supervisor ni al auditor. Si no hay elementos instalados, no cambia ningún comportamiento ni crea `.quimera/`.
- L4 quedó probado con el ejecutor simulado (`Aislamiento` falso) para **Claude**, **Codex** y **Gravity** (`antigravity`), verificando `.quimera/aportes/biblioteca/`, saneamiento de `tools` y `model` en agentes del catálogo y aislamiento total del auditor. **Pendiente:** prueba de extremo a extremo con los tres agentes reales (CLI instalados y con sesión activa).

## Notas de enganches compartidos (L5)

- Cambio mínimo (7 líneas) y sin romper contratos en `prototipo/fiber-rs/src/proveedor_real.rs` dentro de `ProveedorMisionReal::implementar`: consulta `crate::biblioteca::ruta_mcp_config_activo(&tarea.copia, &asignacion.agent)?` bajo el `ContextoModulo` existente y, solo si devuelve `Some(ruta)`, inserta `--mcp-config <ruta>` antes de `-p` conservando `--strict-mcp-config`, `--disallowedTools Bash` y el aislamiento.
- Nunca se llama en `supervisar`, `auditar` ni `redactar`. Si el proyecto no tiene MCPs/plugins activados (apagados por defecto), devuelve `Ok(None)` y no modifica ningún argumento ni crea `.quimera/`.
- `ruta_mcp_config_activo` solo habilita servidores MCP en el implementador de **Claude** dentro de `ContenedorEstricto`/`ProyectoPrivado`. En **Codex** (`ModoAislamiento::NativoDelAgente` en macOS sin `sandbox-exec` envolvente ni flag estricto por archivo sin tocar `~/.codex`) y **Gravity** (`~/.gemini` y `TokenRestringidoAgy` en Windows sin AppContainer) devuelve siempre `Ok(None)` por seguridad. **Pendiente:** prueba con el CLI real de Claude.
