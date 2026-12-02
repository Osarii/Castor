# Verificación local posterior a la última QA · Persona A · 2 de diciembre de 2026

Se recibió el árbol limpio, con las correcciones anteriores incorporadas. Se
contrastaron nuevamente los ocho errores con código y pruebas existentes.
No se encontró un defecto nuevo demostrable: solo se actualiza este informe,
sin cambios en código, carpetas de B, enganches compartidos ni arranque.

| Error | Estado de esta verificación |
| --- | --- |
| QA-01 | **Corrección conservada y regresiones verdes.** El parser admite `source.repo` y omite plantillas sin `path`, validando las rutas explícitas. El comando Tauri usa ese parser para catálogo y detalle; no se repitió el detalle remoto en la app. |
| QA-02 | **Corrección conservada y regresión verde.** Las tendencias sin `path` resuelven categoría/nombre y mantienen la asociación al catálogo en las cuatro listas. |
| QA-03 | **Corrección conservada y regresión verde.** Conteo oficial, empresas mixtas y los tres filtros funcionan con entradas locales; los conteos inválidos se rechazan. Falta la respuesta completa de la sesión afectada. |
| QA-04 | **Recuperación local probada; bloqueo funcional pendiente.** Las cuatro lecturas tienen plazo, la carga finaliza y las respuestas antiguas no reemplazan las nuevas. Pasan los casos de reintento, salida de sesión y diagnóstico `sin_token`; Arbol muestra el error recibido y ofrece reintentar. Sin la traza afectada no se atribuye una causa a la indisponibilidad de proyectos. |
| QA-05 | **Corrección conservada y regresión verde.** Cerebro exige un proyecto vigente, identifica nombre/ruta y no obtiene repositorio de un chat sin proyecto. Las secciones por repositorio permanecen diferidas y condicionadas a esa selección. |
| QA-06 | **Corrección conservada y regresión SSR verde.** Tablero distingue error, carga pendiente, reintento y vacío confirmado. |
| QA-07 | **Corrección conservada y regresión verde.** Se normaliza la zona duplicada del valor reportado y se presenta fecha/hora en UTC. |
| QA-08 | **Pendiente, sin causa demostrada.** El puente evalúa el webview `main`; snapshot filtra controles visibles y texto/espera leen `body.innerText`. La app contiene encabezados incluso durante carga o configuración pendiente: la ausencia de proyectos no explica por sí sola una superficie totalmente vacía. No hay herramientas `ui_snapshot`, `ui_texto` ni `ui_esperar` disponibles aquí para repetir la captura. No se alteró el puente basándose en una hipótesis. |

Comprobaciones ejecutadas desde `prototipo/`, con dependencias presentes:

- `bun test src`: **682 correctas, 0 fallos**, 146 archivos; salida 0.
- `bun run check`: **0 errores, 0 avisos**, 819 archivos, máximo 939 líneas;
  salida 0.
- `cargo test --offline --manifest-path fiber-rs/Cargo.toml biblioteca::formato_tester_tests`:
  **4 correctas**, salida 0. Son las regresiones de QA-01–QA-03, no la suite
  completa del crate.
- `git diff --check`: correcto.

No se modificó Rust ni se repitieron suites Cargo completas o builds. No se
usaron servicios reales, credenciales, agentes, instalaciones, descargas,
Node, Playwright, Electron ni Chromium. Se conservó `CARGO_TARGET_DIR` y no
hubo operaciones Git de escritura.

**Pendiente:** diagnóstico de QA-04, superficie utilizable de QA-08 y recorrido
funcional en Tauri/WebKit. No se certifican los «Listo cuando» que requieren
ese recorrido, proveedores reales o hardware. Tampoco se midieron arranque,
memoria, tamaño o fluidez; al no cambiar código no se introduce costo nuevo.

---

# Repetición de QA por MCP · Persona A · 2 de diciembre de 2026

Esta es la última ronda interactiva del archivo. Se conserva debajo el
historial de QA y revisiones, sin dar sus resultados por repetidos hoy.
Se leyó el plan y se consultaron las notas del equipo. Árbol limpio al
comenzar; único archivo editado: `docs/equipo/errores-tester.md`.

## QA-08 · Alta para QA · Superficie MCP vacía, reproducido

- **Pasos:** con la app de desarrollo abierta, ejecutar `ui_snapshot`,
  `ui_texto` y `ui_esperar({texto:"Añadir panel",timeout_ms:5000})`.
  Repetir después `ui_snapshot` y `ui_texto`.
- **Esperado:** obtener texto y referencias de controles visibles para abrir
  Cerebro, el veredicto, Skills y plugins y las demás vistas.
- **Obtenido:** ambos snapshots devolvieron exactamente
  `{"elementos":[],"ok":true,"titulo":"Quimera","url":"http://127.0.0.1:5199/"}`;
  ambas lecturas devolvieron `{"ok":true,"texto":""}`. La espera devolvió
  `{"encontrado":false,"ok":true}`.
- **Gravedad:** alta como bloqueo del recorrido completo. El servidor MCP
  responde; no se informa como caído. No hay evidencia para atribuir el
  vacío al montaje de la app, al puente, al servidor de desarrollo o a la
  sesión. Tampoco demuestra que falten proyectos.
- **Decisión:** no ejecutar `ui_click` ni `ui_escribir` sin referencias
  válidas. No inventar controles ni reiniciar, recargar, abrir o cerrar la
  app. Se conservó el estado recibido y no se intentaron vías alternativas.

## Qué no se pudo probar

- **Cerebro:** apertura y desplegables; preguntas, memoria, lecciones,
  directorio, impacto, secretos/dependencias y cupos/modelos. Ningún
  «Listo cuando» de A1–A8 queda certificado por esta ronda.
- **Veredicto A7:** acceso desde una fase existente, los tres niveles,
  grupos de hallazgos, omisiones, commits, huella y aceptación adicional.
  No se crearon misiones ni se integraron cambios para obtener una fase.
- **Catálogo:** Todos, Skills, Agentes, Comandos, MCPs, Plugins, Ajustes,
  Hooks y Mods; búsqueda, detalle, archivos, autor, licencia y seguridad.
- **Rankings:** Top del día, Top de la semana, En subida, Más instalados
  y Por empresa; filtros Todas/Oficiales/Comunidad, fuente, fecha, cifras
  y detalles. Tampoco se pudieron abrir Mis instalados, MCPs y plugins
  ni Explorar GitHub. L1–L5 quedan sin validación interactiva nueva.
- **Resto de la app:** navegación, respuesta de controles y carga de
  proyectos. QA-01–QA-07 no se reprodujeron ni se declararon corregidos.
- **Excluido por consigna:** modo/agentes reales, instalaciones de terceros,
  activación de MCPs/plugins, cambios de sesión, consultas de cuota,
  actualización de cuentas, sincronización y subidas. No se pulsó ningún
  botón «Actualizar», «Consultar cuota» o «Actualizar cuentas»; no se cambió
  el fondo ni se crearon o borraron proyectos.
- **Sin evidencia:** apariencia, tokens, foco y accesibilidad, carga
  diferida efectiva, ausencia de efectos antes del uso, arranque, memoria,
  tamaño y fluidez, Windows y Android físico. Los checks locales no
  sustituyen estas verificaciones de la app abierta.

## Comprobaciones locales de esta repetición

Desde `prototipo/`, con las dependencias ya presentes y prefijo `rtk`:

| Comando | Resultado |
| --- | --- |
| `bun test src` | Salida 0; 682 correctas, 0 fallos, 146 archivos. |
| `bun run check` | Salida 0; 0 errores y 0 avisos; 819 archivos revisados, máximo 939 líneas, ninguno sobre 950. |

No se compiló ni se ejecutó Cargo: no se tocó Rust y la consigna prohíbe
compilar. No se instalaron ni descargaron dependencias, no se usaron Node,
Playwright, Electron o Chromium, ni se alteraron código, carpetas de B,
enganches compartidos, contratos, configuración MCP, `CARGO_TARGET_DIR`,
credenciales o servicios reales. Sin operaciones Git de escritura.

**Pendiente:** repetir el recorrido cuando el MCP exponga texto y controles.
La duda sobre la causa de QA-08 permanece abierta; esta ronda reproduce el
bloqueo y no aprueba funcionalmente Cerebro, Biblioteca ni el resto de la app.

---

# Revisión de código de los errores · Persona A · 2 de diciembre de 2026

Esta revisión es posterior a la QA por MCP conservada abajo. Se recibió un
árbol limpio: las correcciones anteriores ya estaban incorporadas. Se revisó
cada error contra su implementación y sus pruebas; no se encontraron nuevos
defectos demostrables que justificaran cambiar el comportamiento. No se
modificó código, carpetas de B, enganches compartidos, contratos ni arranque.
Las pruebas usan datos locales de prueba, no respuestas actuales del catálogo
ni proyectos de una cuenta real.

| Error | Estado verificado en el código recibido |
| --- | --- |
| QA-01 | **Corrección previa conservada.** `fiber-rs/src/biblioteca/esquema.rs::parsear_catalogo` admite `source.repo` en plugins y omite plantillas sin `path`; sigue rechazando rutas explícitas inseguras y tipos inválidos. Las regresiones de `formato_tester_tests.rs` cubren ambos errores y las ocho categorías. El catálogo y el detalle pasan por este parser desde el comando Biblioteca. Falta repetir el detalle en Tauri con la respuesta completa que provocó el fallo. |
| QA-02 | **Corrección previa conservada.** `esquema_rankings.rs` resuelve tendencias sin `path`; `formato_tester_tests.rs` comprueba las cuatro listas y su asociación con el catálogo. El servicio de rankings conserva los comandos existentes. La QA interactiva favorable anterior no se presenta como repetida hoy. |
| QA-03 | **Corrección previa conservada.** `esquema_rankings.rs::parsear_empresas` acepta el conteo oficial; la regresión verifica empresa mixta en los tres filtros y rechaza conteos inválidos, sin inventar componentes. Pendiente contrastar la respuesta remota completa de la sesión afectada. |
| QA-04 | **Recuperación y diagnóstico comprobados; bloqueo funcional pendiente.** `estado/proyectos.svelte.ts::cargarProyectos` acota las cuatro lecturas, descarta respuestas viejas y finaliza la carga en `finally`. `proyectosCarga.test.ts` ejercita plazos, reintento, salida de sesión, error `sin_token` y cargas superpuestas. Arbol muestra el mensaje recibido y permite reintentar. No hay traza de la sesión afectada para atribuir una causa al error de servicio; no se consultaron proyectos ni credenciales reales. |
| QA-05 | **Corrección previa conservada.** `cerebro/Panel.svelte` selecciona solo proyectos vigentes e identifica nombre/ruta; `modelo.ts::repositorioProyecto` impide usar el contexto de chat sin proyecto. Su regresión cubre selección ausente y prioridades de carpeta. Las secciones por repositorio siguen condicionadas a `repo`, con importación diferida; Cupos mantiene su alcance por PC. |
| QA-06 | **Corrección previa conservada.** `tablero/Tablero.svelte` distingue error, carga pendiente y vacío confirmado. `Tablero.test.ts` renderiza el componente real y comprueba esos estados; ya no afirma ausencia confirmada de proyectos tras fallar su carga. |
| QA-07 | **Corrección previa conservada.** `skills/rankingsModelo.ts::formatearFechaDato` normaliza la zona duplicada antes de convertir la fecha y presenta UTC. `rankings.test.ts` cubre el valor exacto informado, otra zona horaria, fecha sin hora y texto desconocido. |
| QA-08 | **Pendiente; causa no demostrada.** `src-tauri/src/ui_bridge` consulta exclusivamente el webview `main`. Snapshot filtra controles visibles; texto y espera leen `document.body.innerText`. Por ello las tres respuestas vacías no permiten distinguir un montaje fallido de una superficie sin contenido representable. `App.svelte` tiene texto y encabezados también en configuración pendiente, carga de sesión y login: la ausencia de proyectos por sí sola no explica una captura completamente vacía. `data-oculta` solo pausa animaciones, no oculta la interfaz. En esta sesión no están disponibles las herramientas `ui_snapshot`, `ui_texto` ni `ui_esperar` para reproducirlo. Se conserva el bloqueo y no se cambia el puente ni se inventan controles. |

No se ejecutaron agentes, servicios reales, instalaciones, descargas,
Playwright, Node, Electron ni Chromium. No se modificaron la sesión de la app,
la configuración MCP, `CARGO_TARGET_DIR` ni Git. La consigna vigente autoriza
los checks Cargo; la prohibición de compilar mencionada en informes anteriores
corresponde a aquellas rondas de QA, no a esta revisión.

## Comprobaciones de esta revisión

- `bun test src`: **682 correctas, 0 fallos**, 146 archivos; salida 0.
- `bun run check`: **0 errores y 0 avisos**, 819 archivos, máximo 939 líneas;
  salida 0.
- `cargo test --offline --manifest-path fiber-rs/Cargo.toml`:
  **424 correctas, 14 fallos y 2 ignoradas**, salida 101. Los 13 casos
  enumerados en `linea-base.md` siguen fallando por listeners o `sandbox-exec`
  denegados. Además falla `isolation::macos::tests::modo_nativo_conserva_seatbelt_entorno_limpio_y_timeout`
  al exigir el marcador en stdout (recibe salida vacía); no estaba enumerado
  en aquella línea base. Usa el mismo aislador macOS, pero su diagnóstico no
  imprime stderr: no se lo presenta como un fallo previamente documentado.
- Regresiones Fiber `biblioteca::formato_tester_tests`: **4 correctas**,
  salida 0; cubren QA-01–QA-03 sin red.
- Integraciones Fiber (`cargo test --offline --manifest-path
  fiber-rs/Cargo.toml --test '*'`): **80 correctas en nueve suites**, salida 0.
  Se ejecutaron aparte porque los fallos unitarios detienen el comando completo.
- Prueba API de Fiber repetida sola: falla antes de la misión con
  `API_BIND_FAILED: Operation not permitted` al enlazar `127.0.0.1:0`.
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`:
  **129 correctas, 7 fallos**, salida 101. Los siete fallan con
  `PermissionDenied: Operation not permitted` al abrir listeners: dos de red,
  dos de instalación y uno de aprobación reforzada de Biblioteca, transporte
  Quimera y cancelación/plazo de autenticación GitHub. No se debilitaron las
  pruebas para sortear el sandbox anfitrión.
- `git diff --check`: correcto. No se ejecutaron builds: solo cambió
  documentación; no se midieron arranque, memoria, tamaño ni fluidez.

**Pendiente funcional:** recuperar una superficie MCP utilizable (QA-08),
obtener el diagnóstico de la carga de proyectos afectada (QA-04) y repetir
los recorridos pendientes. Esta revisión de código no certifica los «Listo
cuando» que requieren agentes reales, aprobaciones, servicios o hardware.

---

# QA por MCP · Persona A · 2 de diciembre de 2026

Esta es la ronda más reciente. El historial de abajo se conserva, pero sus
recorridos y correcciones no se dan por verificados nuevamente. Se consultaron
`docs/plan-equipo.md` y las notas de `docs/equipo/`. Árbol limpio al comenzar.
Único archivo editado en esta ronda: `docs/equipo/errores-tester.md`.

## QA-08 · Alta como bloqueo de QA · MCP devuelve una superficie sin controles

- **Pasos:** con la app de desarrollo ya abierta, llamar a `ui_snapshot`;
  leer `ui_texto`; ejecutar `ui_esperar` con texto «Cerebro» y plazo de
  15.000 ms; repetir `ui_snapshot` y `ui_texto`.
- **Esperado:** el MCP permite leer los controles de la app y sus referencias
  para abrir Cerebro, el veredicto y Skills y plugins, y recorrer las demás
  vistas sin activar servicios ni agentes.
- **Obtenido:** los dos snapshots responden
  `{"elementos":[],"ok":true,"titulo":"Quimera","url":"http://127.0.0.1:5199/"}`.
  Las dos lecturas de texto responden `{"ok":true,"texto":""}`.
  La espera responde `{"encontrado":false,"ok":true}`.
- **Gravedad e impacto:** alta para la validación: bloquea todo el recorrido
  solicitado. El transporte MCP sí responde; no se informa como servidor
  caído. Estas respuestas no permiten decidir si la interfaz está vacía,
  no terminó de cargar o la captura MCP no la representa. No se atribuye
  una causa al código, a la sesión o al servidor de desarrollo.
- **Decisión:** sin referencias válidas no se ejecutaron `ui_click` ni
  `ui_escribir`. No se inventaron referencias ni se recargó, abrió o cerró
  la app para intentar recuperar el recorrido. No se usaron herramientas
  alternativas para saltarse las restricciones.

## Qué no se pudo probar

- Cerebro completo: preguntas, memoria, lecciones, directorio, impacto,
  seguridad y cupos/modelos. No se cambiaron reglas ni se consultaron cuotas.
- Veredicto A7: acceso a una fase, los tres niveles, hallazgos y aceptación.
  No se creó ni ejecutó una misión para obtener ese estado.
- Skills y plugins: Todos, Skills, Agentes, Comandos, MCPs, Plugins, Ajustes,
  Hooks y Mods; búsqueda, contenido, autor, licencia y revisión de seguridad.
- Rankings: Top del día, Top de la semana, En subida, Más instalados y Por
  empresa; sus filtros, detalles, fuente y fecha. Tampoco Mis instalados,
  MCPs y plugins ni el respaldo Explorar GitHub.
- Respuesta de las demás vistas, recuperación de proyectos y reproducción
  de QA-01 a QA-07. No se declaran corregidos ni reproducidos por esta ronda.
- Instalación/actualización de terceros, activación de MCPs/plugins y uso de
  agentes reales: excluidos expresamente. También quedan sin verificar
  apariencia, tokens, accesibilidad, Android/Windows, carga diferida y
  rendimiento; los textos/snapshots vacíos no aportan evidencia de ello.

## Comprobaciones locales

Desde `prototipo/`, con las dependencias presentes y prefijo `rtk`:

| Comando | Resultado de esta ronda |
| --- | --- |
| `bun test src` | Salida 0; 682 correctas, 0 fallos, 146 archivos. |
| `bun run check` | Salida 0; 0 errores y 0 avisos. 819 archivos revisados, máximo 939 líneas, ninguno sobre 950. |

No se ejecutó build ni Cargo: está prohibido compilar y no se tocó Rust.
Los checks verdes no certifican la app abierta ni los «Listo cuando».
No hubo cambios de código, agentes/modo real, instalaciones, descargas,
activaciones, cambios de sesión o fondo, consultas de cuota, pulsaciones de
Actualizar/Consultar cuota/Actualizar cuentas, borrados, sincronización ni
subidas. No se usaron Node, Playwright, Electron o Chromium; no se modificaron
configuración MCP, `CARGO_TARGET_DIR`, carpetas de B ni servicios reales.
No se hicieron operaciones Git de escritura. La app se dejó como estaba.

**Pendiente:** repetir el recorrido cuando la superficie UI del MCP exponga
texto y controles. Esta ronda aporta un bloqueo reproducido y checks locales;
no una aprobación funcional de Cerebro o Biblioteca.

---

# Corrección tras repetición de QA · Persona A · 1 de diciembre de 2026

Estado más reciente de **código**. La repetición interactiva y el historial
siguen abajo; no se presentan como un recorrido posterior a estos cambios.
Árbol limpio al comenzar; no había cambios parciales que continuar.

| Error | Verificación y estado |
| --- | --- |
| QA-01 | **Corregido el bloqueo por `templates`, con regresión.** El parser recorría las once secciones y exigía `path` a todas. El [generador público](https://raw.githubusercontent.com/davila7/claude-code-templates/main/scripts/generate_components_json.py) publica plantillas sin ese campo (directorios bajo `cli-tool/templates`, distintos de los componentes). Se omiten esas entradas adicionales, fuera de las ocho categorías de L1, sin inventar rutas ni relajar las categorías instalables. Una ruta explícita de plantilla sigue validándose. La prueba carga juntas las ocho categorías y plantillas sin ruta, comprueba identidad del skill y rechaza rutas inseguras, nulas o de tipo incorrecto y skills sin ruta. El mismo parser alimenta catálogo, detalle y asociación desde rankings por el comando existente. Pendiente repetir el detalle real en Tauri con la respuesta completa de aquella sesión. |
| QA-02 | **No reproducido en la última QA; sin cambio nuevo.** Conservadas la corrección anterior y las regresiones de las cuatro consultas, identificadores y asociación al catálogo. |
| QA-03 | **No reproducido en la última QA; sin cambio nuevo.** Se conserva el tratamiento probado de empresas mixtas, conteos y filtros. El recorrido favorable del tester figura abajo. |
| QA-04 | **Mejorado diagnóstico y recuperación; causa del bloqueo pendiente.** Se siguió la cadena carga → servicios Tauri → `quimera::comandos::listar_proyectos` → cliente HTTP autenticado. El error ya llega con tipo/mensaje, pero Arbol lo ocultaba y Trabajo siempre sugería fallo de conexión, incluso ante falta de token. Ahora ambas superficies muestran el mensaje recibido y la barra Proyectos permite reintentar la carga existente, manualmente, sin solaparla desde el botón. Prueba adicional de error `sin_token` y recuperación de la carga. No se sabe qué error devolvió aquella sesión: no se consultaron credenciales, proyectos ni servicios reales. No se declara resuelto el bloqueo funcional por falta de proyectos. |
| QA-05 | **No reproducido en la última QA; sin cambio nuevo.** Se conserva la selección restringida a proyectos vigentes y las regresiones de Cerebro. Cupos mantiene alcance por PC. |
| QA-06 | **Corregido y probado en el componente real.** Tablero distingue error de lista vacía confirmada; tampoco afirma tener datos anteriores si no hay proyectos ni muestra vacío durante el reintento. Se indica reintentar desde Proyectos. Regresión SSR con Svelte, sin navegador: error, vacío confirmado, lectura aún pendiente y reintento. No se cambian contadores, filtros, tareas ni estilos. |
| QA-07 | **Corregido y probado.** `Date.parse` rechazaba el sufijo duplicado `+00:00Z` y la interfaz devolvía el texto crudo. El formateador elimina solamente la `Z` redundante tras un desplazamiento y muestra fecha/hora en UTC explícito, sin fracción. La prueba cubre el valor exacto reportado, desplazamiento distinto de cero, fecha sin hora y texto desconocido conservado. No cambia cifras ni fecha original en caché/IPC. |

Cambios compartidos mínimos avisados y detallados en
[cerebro.md](cerebro.md): presentación del error/reintento en Arbol y Trabajo,
estado vacío de Tablero y pruebas locales. Sin cambios en carpetas de B,
contratos, comandos, registros, dependencias ni arranque. Las lecturas de
Biblioteca continúan bajo demanda; el reintento solo actúa al pulsarlo.
El detector de interfaz no encontró hallazgos en las tres vistas modificadas.

Comprobaciones desde `prototipo/`, sin instalar ni descargar dependencias:

- `bun test src`: **651 correctas, 0 fallos, 138 archivos**.
- `bun run check`: **0 errores, 0 avisos**; 795 archivos, máximo 902 líneas.
- `bun run build` y `bun run build:movil`: correctos. Skills/Cerebro continúan
  separados del arranque en fragmentos diferidos.
- `cargo test --offline --manifest-path fiber-rs/Cargo.toml`:
  **393 correctas, 13 fallos, 2 ignoradas previas**. Coinciden con los 13
  casos documentados de listeners y `sandbox-exec` denegados por el entorno
  (`Operation not permitted`). La prueba API repetida sola vuelve a fallar
  en `API_BIND_FAILED`, antes de ejecutar la misión.
- Biblioteca Fiber: **32 correctas**. Integraciones Fiber (`--test '*'`):
  **71 correctas en nueve suites**; ejecutadas aparte porque los fallos del
  entorno detienen el comando completo tras las pruebas de biblioteca.
- `cargo test --offline --manifest-path src-tauri/Cargo.toml`:
  **113 correctas, 7 fallos** conocidos al abrir listeners locales: dos de
  instalación Biblioteca, dos de red Biblioteca, uno de aprobación reforzada,
  transporte Quimera y cancelación/plazo de autenticación GitHub. No se
  modificaron ni debilitaron pruebas para ponerlas verdes.
- `git diff --check`: correcto. Detector de interfaz: sin hallazgos.

Pendientes: causa de QA-04 y repetición funcional en Tauri/WebKit con proyecto
disponible; recorrido con contenido completo del catálogo, proveedores y
aprobaciones reales, Windows/Android físico y mediciones de arranque, memoria,
tamaño y fluidez. La prueba SSR verifica el contenido de Tablero, no su
disposición visual. No se usaron Node, Playwright, Chromium ni Electron, ni
se modificó `CARGO_TARGET_DIR`, configuración privada o servicios reales.
No hubo operaciones Git de escritura en el árbol de trabajo.

---

# Repetición de QA por MCP · Persona A · 1 de diciembre de 2026

Esta sección es la evidencia **más reciente**. El informe anterior y las notas
de correcciones se conservan abajo como historial; sus resultados no se dan
por reproducidos en esta ronda. Se leyó `docs/plan-equipo.md` y la documentación
de `docs/equipo/`. Árbol limpio al comenzar. Único archivo editado: este informe.

La app ya estaba abierta: título «Quimera», URL comunicada por el MCP
`http://127.0.0.1:5199/`. `quimera` respondió durante todo el recorrido. Se
usaron exclusivamente `ui_snapshot`, `ui_click`, `ui_escribir`, `ui_esperar` y
`ui_texto` para interactuar con la app, renovando referencias antes de operar.
No se inició/cerró la app, no se reinició ni recargó para sortear fallos y no
se cambió la configuración MCP. No hubo agentes reales, modo real,
instalaciones, activaciones, cambios de sesión, consultas de cuota, botones
Actualizar (incluidas sus variantes), cambios de fondo, sincronización,
publicación, borrado de proyectos ni operaciones Git de escritura.

## Errores reproducidos en esta ronda

### QA-01 · Alta · El catálogo sigue bloqueado; ahora falla `templates`

- **Pasos:** Añadir panel → Skills y plugins → Catálogo completo. Pulsar
  Todos, Skills, Agentes, Comandos, MCPs, Plugins, Ajustes, Hooks y Mods;
  comprobar cada estado con `ui_esperar` y `ui_texto`. Escribir «seguridad»
  en Buscar en el catálogo, sin enviar ni instalar. Después ir a Rankings →
  Top del día → Ver detalle del primer resultado (`frontend-design`).
- **Esperado:** L1 permite explorar las ocho categorías, buscar y abrir
  contenido, autor, licencia y revisión. Los resultados del ranking permiten
  acceder a su detalle o explican por qué no está disponible.
- **Obtenido:** las nueve selecciones del catálogo terminan en «No se pudo
  abrir el catálogo de aitmpl.com» / «falta 'path' en 'templates'». La búsqueda
  conserva el texto y el mismo error. El detalle del ranking abre «Detalle»
  pero muestra «No se pudo cargar el detalle» y el mismo mensaje de `templates`.
  Se pudo cerrar el detalle y continuar navegando. No se pulsó Reintentar.
- **Impacto:** bloquea L1 y el acceso al contenido desde rankings, aunque las
  listas L2 sí cargan. El fallo anterior sobre `source` no se reprodujo: esto
  no certifica que todo el catálogo esté corregido. Causa interna pendiente;
  no se inspeccionó ni modificó el adaptador ni su respuesta remota.

### QA-04 · Alta como bloqueo de QA · No se cargan proyectos

- **Pasos:** observar la barra de proyectos al inicio; abrir Cerebro, Trabajo
  y Tablero; volver a comprobar al final, tras recorrer Biblioteca y los checks.
- **Esperado:** proyectos seleccionables, estado vacío confirmado o un error
  que permita entender la indisponibilidad y recuperar la carga.
- **Obtenido:** «No se pudieron cargar los proyectos.», contador 0. Trabajo
  añade «Revisa la conexión con el servidor local.»; Cerebro presenta selector
  vacío/deshabilitado y pide abrir o crear un proyecto con carpeta local.
  El error persiste al final. No hay fase accesible para abrir el veredicto.
- **Impacto:** bloquea QA de A1–A7 por proyecto y L3–L5 con instalados. A
  diferencia del informe anterior, la espera ya termina en error visible;
  no se reprodujo un spinner permanente. No se atribuye el fallo a Supabase,
  al servidor local o al código sin una traza. No se crearon proyectos reales.

### QA-06 · Media · Tablero afirma ausencia de proyectos tras fallar la carga

- **Pasos:** con el error de proyectos anterior, abrir Tablero desde Vistas.
- **Esperado:** distinguir carga fallida de una lista vacía confirmada.
- **Obtenido:** aparecen juntos «No se pudo actualizar el tablero. Se
  muestran los últimos datos disponibles.» y «Todavía no hay proyectos.»,
  con los cinco contadores a 0, mientras la barra informa error de carga.
- **Impacto:** el estado vacío puede interpretarse como ausencia confirmada
  de datos. No se sabe si realmente existen proyectos o una caché anterior.

### QA-07 · Baja · Fecha de rankings sin formato legible

- **Pasos:** abrir las cuatro listas de Rankings y leer su encabezado.
- **Esperado:** fecha del dato legible y zona inequívoca, conservando la fuente.
- **Obtenido:** «Fecha del dato: 2026-12-01T03:14:12.382674+00:00Z» en las
  cuatro listas; conserva fracción extensa y dos sufijos de zona (`+00:00Z`).
  Empresas sí presenta «30 nov 2026».
- **Impacto:** defecto de presentación; las listas siguen utilizables. No se
  determinó si el valor ya llega así desde la fuente o se transforma en la app.

## Recorridos que respondieron y contraste con el historial

- **QA-02 ya no se reproduce como fallo de listas:** Top del día y Top de la
  semana muestran 10 resultados en Todos, En subida 8 y Más instalados 10.
  Se recorrieron todos los filtros ofrecidos en cada lista: Todos y las ocho
  categorías del plan, más Plantillas y Bucles en día/semana/instalados;
  En subida ofrece Todos, Skills, Agentes, Comandos y Hooks. Los filtros cambian
  los elementos; los vacíos de Plantillas/Bucles en el día dicen 0 de 0. Tras
  volver a Todos en En subida se esperó y confirmó de nuevo 8 de 8.
  Se muestran fuente `www.aitmpl.com/trending-data.json`, fecha, estado
  Actualizado/Caché local y alcance exclusivo del catálogo. Ejemplos observados:
  `frontend-design` encabeza día (28), semana (727) e instalados (55.386);
  `vulnerability-scanner` encabeza subida (+107, +123 %). Son cifras de la app,
  no validación independiente del servidor ni garantía de ranking global.
- **QA-03 ya no se reproduce:** Por empresa muestra fuente
  `www.aitmpl.com/companies.json`, fecha y 11 empresas, 11 con oficiales y 10
  con comunidad. Se pulsaron Todas, Oficiales y Comunidad; Comunidad muestra
  10 y excluye Railway. Búsqueda «Vercel» reduce la lista a 1 de 11. Su detalle
  muestra 1 componente oficial y 28 comunitarios, sin atribuir toda la colección
  a origen oficial. Explica que la fuente no detalla qué componentes pertenecen
  a la empresa. No se abrieron sus enlaces externos.
- **QA-05 no se reproduce en el estado disponible:** Cerebro sin proyecto
  impide acceder a Preguntas, Memoria, Directorio, Impacto y Seguridad. Solo
  ofrece Cupos y modelos; abrir/cerrar responde y explica su alcance por PC,
  estimación monetaria solo Claude y ausencia de garantía de cuota. No se
  guardaron reglas, marcaron casillas ni consultó disponibilidad.
- Mis instalados y MCPs y plugins piden seleccionar o crear un proyecto. La
  segunda vista explica apagado por defecto y exclusión de hooks/ajustes/mods.
  Explorar GitHub presenta su interfaz y advertencia de terceros; no se enviaron
  búsquedas, consultó de nuevo ni abrieron repositorios. Abrir estas vistas
  puede disparar sus lecturas normales; no se capturó tráfico de la app.
- Trabajo acepta texto en Buscar tareas (`qa-mcp-sin-agentes`) y responde a
  Activas. La navegación a Reuniones, Reportes, Biblioteca y Ajustes responde;
  Biblioteca llega a su estado vacío. Esto comprueba navegación básica, no
  funcionamiento con datos, ni éxito de lecturas de cuenta. No se tocaron los
  controles de cuentas ni apariencia de Ajustes.
- Minimizar/restaurar Cerebro y maximizar/restaurar Skills responden. Las
  primeras aperturas permanecieron en «Abriendo ventana…» durante esperas
  de 15 s y luego terminaron abriendo durante el recorrido. No se midió la
  latencia ni se determinó su causa; no se informa como bloqueo permanente.
  Al terminar se cerraron solo los tres paneles agregados en esta ronda
  (Cerebro, Skills y Tablero), dejando la app abierta en Trabajo, con 1 ventana
  y Buscar tareas vacío. No se borraron datos para recuperar el entorno.

## Checks de esta ronda

Desde `prototipo/`, con dependencias ya presentes y comandos prefijados con
`rtk`: `bun test src` dio **648 correctas, 0 fallos, 137 archivos**, salida 0;
`bun run check` dio **0 errores y 0 avisos**, salida 0. Se revisaron 794 archivos,
máximo 902 líneas. No se compiló ni se ejecutó Cargo: no se tocó Rust y la
consigna prohíbe compilar. Sin Node, Playwright, Chromium ni Electron, sin
instalar/descargar dependencias ni cambiar `CARGO_TARGET_DIR`.

## Qué no se pudo probar

- **A7:** no se abrió el veredicto por falta de proyecto/fase accesible. Quedan
  pendientes los tres niveles, grupos, huella, aceptación adicional e integración.
  No se creó una misión ni se consumió cuota para fabricar ese estado.
- **A1–A6:** sin proyecto no se pudieron abrir sus secciones ni probar memoria
  entre tareas, lecciones en reintentos, preguntas/respuestas, selección del
  directorio, impacto o hallazgos `rompe`. No se alteró código para provocarlos,
  no se activaron funciones ni se consultó OSV.
- **A8:** no se probaron agotamiento, escalera, presupuesto, guardado o
  reanudación; no se cambiaron reglas ni se consultaron cuentas/cuotas.
- **L1/L3–L5:** QA-01 impide revisar contenidos, autor/licencia completos y
  seguridad del catálogo. No se probaron instalaciones, actualización,
  desinstalación, commit/SHA-256, compatibilidad con agentes ni activación
  reforzada: estaban prohibidas. No se certifica ese «Listo cuando».
- No se comprobó correspondencia de cifras con la fuente, paginación completa,
  todos los detalles, orden alternativo de empresas, caducidad/fallo de caché,
  ni recuperación mediante Actualizar/Reintentar. Los rankings funcionando
  no prueban que la caché de catálogo esté sana.
- Los snapshots y textos no certifican contraste, tokens, tipografía,
  solapamientos, teclado, lector de pantalla, temas o ventana angosta.
  Tampoco arranque, memoria, tamaño, FPS, carga diferida efectiva, ausencia
  de lecturas con secciones cerradas ni funcionamiento en Windows/Android.

**Resultado:** QA funcional completa sigue bloqueada por QA-01 y QA-04.
Los checks locales verdes no sustituyen los recorridos pendientes. Las
correcciones anteriores de rankings y empresas sí tienen ahora evidencia
interactiva favorable, limitada a las listas y filtros descritos.

---

# Historial de QA y correcciones · 1 de diciembre de 2026

Prueba sobre la app de desarrollo ya abierta, título «Quimera», URL informada
por MCP `http://127.0.0.1:5199/`. Se usaron `ui_snapshot`, `ui_click`,
`ui_escribir`, `ui_esperar` y `ui_texto` del servidor `quimera`: respondió
durante todo el recorrido. Las referencias de elementos se renovaron con
snapshots; los pasos siguientes usan sus nombres porque las referencias cambian.

Se tomó `docs/plan-equipo.md` como contrato y se consultó la documentación de
`docs/equipo/`. Solo se escribe este informe. No se modificó código ni carpetas
de B; no se compiló, inició o cerró la app ni se cambió su configuración MCP.
No se usaron agentes reales, instalaciones, activaciones, cambios de sesión,
cuotas, fondos, sincronización, publicación ni operaciones Git de escritura.
No se pulsaron botones «Actualizar» ni sus variantes. Los errores son evidencia
de esta sesión, no una determinación de su causa interna o del estado del servidor remoto.

## Estado de las correcciones · Persona A · 1 de diciembre de 2026

Se revisó el código desde un árbol limpio. Las correcciones conservan los
comandos existentes, límites, respaldo GitHub y carga diferida; no activan
funciones ni usan servicios de cuenta. No se tocaron carpetas de B.

| Error | Estado y evidencia local |
| --- | --- |
| QA-01 | **Corregido en código y probado.** `parsear_catalogo` exigía texto para `plugins[].source`, pero el generador público publica un objeto con `repo`, `path` y `commit`. Se conserva el contrato de presentación: se muestra `repo` como origen declarado, sin ejecutar ni descargar desde esos metadatos. Prueba de objeto válido, repositorio de tipo inválido y objeto incompleto. |
| QA-02 | **Corregido en código y probado.** El parser exigía `path` donde la fuente publica categoría/nombre e identificadores como `skill-frontend-design`. Se construye la referencia relativa validada y se reconoce el prefijo singular; `path` explícito sigue teniendo prioridad y debe ser seguro. La prueba recorre las cuatro consultas, su identificación y licencia del catálogo; rechaza rutas y tipos inválidos. No se inventa una lista «En subida» si la fuente no la publica. |
| QA-03 | **Compatibilidad corregida y probada; pendiente confirmar con el JSON de la sesión QA.** Se admite `official` como conteo no negativo además del booleano anterior. Si `components` declara un total, se conserva cuántos son oficiales y cuántos de comunidad; la empresa mixta aparece en ambos filtros y se identifica en tarjeta/detalle. Se rechazan negativos, fracciones, texto y conteos mayores que el total. El sitio público confirma que una empresa agrupa ambos orígenes, pero `companies.json` no fue accesible con el lector web: no se afirma haber reproducido su respuesta completa actual. |
| QA-04 | **Defectos reales corregidos y probados; causa exacta de la sesión QA no confirmada.** Había esperas sin cota en dispositivos, proyectos/propuesta y enlaces, y un retorno por cambio de sesión fuera de `finally`. Se reutiliza `conPlazo` (15 s por etapa), se finaliza el estado y se descartan respuestas anteriores. Enlaces fallidos conservan la lista obtenida y muestran error. Las pruebas aíslan las cuatro esperas y verifican recuperación, salida de sesión y cargas superpuestas, sin tocar red. No se consultaron proyectos reales. |
| QA-05 | **Corregido en código y probado.** El panel resolvía una carpeta del chat aun sin proyecto vigente. Ahora solo monta secciones por repositorio si el proyecto existe en la lista; descarta IDs de selección obsoletos y presenta nombre/ruta antes de los controles. Se mantiene la carpeta local guardada en el chat cuando su proyecto sí existe. Cupos conserva su alcance por PC. |

Regresiones nuevas: `biblioteca/formato_tester_tests.rs`,
`estado/proyectosCarga.test.ts`, `cerebro/modelo.test.ts` y
`skills/rankings.test.ts`. Las pruebas de carga ejecutan la función de
producción con lecturas aisladas y plazos cortos; no reemplazan servicios en
la app. Los ejemplos de pruebas no se presentan como datos del catálogo.

Fuentes públicas leídas, sin copiar su implementación:
[generador del catálogo](https://raw.githubusercontent.com/davila7/claude-code-templates/main/scripts/generate_components_json.py),
[tendencias publicadas](https://raw.githubusercontent.com/davila7/claude-code-templates/main/docs/trending-data.json) y
[listado de empresas](https://app.aitmpl.com/companies/).
El lector devuelve versiones cacheadas: no equivalen a capturar la respuesta
de la app probada por el tester.

La aprobación funcional completa sigue pendiente de repetir el recorrido en
Tauri/WebKit y confirmar QA-03 con su respuesta remota. Los «Listo cuando»
que requerían agentes, instalaciones o servicios reales siguen sin certificarse.

### Comprobaciones tras las correcciones

- `bun test src`: **648 correctas, 0 fallos**, 137 archivos.
- `bun run check`: **0 errores, 0 avisos**, 794 archivos; máximo 902 líneas.
- `bun run build` y `bun run build:movil`: correctos. Cerebro/Skills siguen
  en fragmentos diferidos; no se reemplazaron estilos ni tokens.
- Biblioteca de Fiber: **31 correctas**, incluidas las tres regresiones nuevas.
- Fiber completo: **392 correctas, 13 fallos, 2 ignoradas anteriores**. Los
  fallos requieren listeners o `sandbox-exec` denegados por el entorno;
  coinciden con los casos documentados previamente en `cerebro.md`. La prueba
  API repetida sola falla antes de la misión con `API_BIND_FAILED: Operation
  not permitted`. No se omitieron ni debilitaron pruebas para ponerlas verdes.
- Integraciones Fiber (`cargo test --offline --manifest-path fiber-rs/Cargo.toml
  --test '*'`): **71 correctas** en nueve suites.
- Tauri completo: **113 correctas, 7 fallos** al abrir listeners locales
  (`Operation not permitted`), coincidentes con la limitación ya documentada.
- `git diff --check`: correcto. No se instalaron dependencias, descargaron
  paquetes, ejecutaron agentes reales ni hicieron operaciones Git de escritura.

No se comprobó la app renderizada en WebKit, Windows/Android físico ni tiempos
de arranque, memoria, tamaño de binario o FPS. Los builds no certifican esas
métricas. No se usaron Node, Playwright, Chromium ni Electron; no se modificó
`CARGO_TARGET_DIR`, configuración privada, llaveros o servicios de cuenta.

## Errores observados por el tester

### QA-01 · Alta · Catálogo completo inutilizable en todas las categorías

- **Pasos:** Añadir panel → Skills y plugins → Catálogo completo. Seleccionar,
  dentro del panel, Todos, Skills, Agentes, Comandos, MCPs, Plugins, Ajustes,
  Hooks y Mods. Esperar el error después de cada selección. Escribir
  «seguridad» en Buscar en el catálogo, sin enviar ni instalar.
- **Esperado:** L1 permite buscar y ver elementos de las ocho categorías;
  sus detalles muestran autor, licencia o ausencia y revisión de seguridad.
  Ante un fallo debe conservarse una salida segura de exploración.
- **Obtenido:** las nueve selecciones terminan en «No se pudo abrir el catálogo
  de aitmpl.com» / «el campo 'source' debe ser texto». La búsqueda acepta el
  texto, pero vuelve al mismo error. No aparecen elementos para abrir detalles.
  Se ofrecen «Reintentar» y «Explorar en GitHub»; no se pulsó Reintentar.
- **Impacto:** bloquea la exploración L1 y el acceso desde catálogo a las
  revisiones de L3/L5. La interfaz sigue respondiendo.

### QA-02 · Alta · Las cuatro listas de rankings fallan

- **Pasos:** Skills y plugins → Rankings → Top del día → Top de la semana →
  En subida → Más instalados. Leer cada vista con `ui_texto`.
- **Esperado:** L2 presenta cada lista con cifras, fuente, fecha y alcance
  del dato; si hay respaldo disponible, declara de dónde proviene.
- **Obtenido:** las cuatro muestran «No se pudieron cargar los rankings» /
  «falta path en tendencia». Cambia correctamente la descripción de la lista,
  pero no aparecen posiciones ni cifras. Se muestran «Fuente: aitmpl.com»,
  el alcance no global y las salidas Reintentar/Explorar en GitHub.
- **Impacto:** ninguna de las cuatro listas puede utilizarse. No se verificó
  fuente/fecha por elemento porque no hubo resultados; no se inventaron datos.

### QA-03 · Alta · El listado por empresa tampoco carga

- **Pasos:** Skills y plugins → Por empresa. Seleccionar Todas, Oficiales y
  Comunidad, esperando el resultado de cada filtro.
- **Esperado:** empresas con origen oficial/comunidad explícito, fuente y
  fecha; componentes únicamente cuando la fuente permita atribuirlos.
- **Obtenido:** los tres filtros terminan en «No se pudo cargar el listado
  por empresa» / «'official' debe ser booleano». No hay empresas que abrir.
  Permanecen visibles la fuente genérica y el alcance de las cifras.
- **Impacto:** bloquea la quinta modalidad de L2 y sus detalles. No es posible
  comprobar atribución, licencias o distinción de origen con resultados reales.

### QA-04 · Alta · La carga de proyectos no termina durante el recorrido

- **Pasos:** observar Proyectos desde el primer snapshot; abrir Cerebro y
  luego Tablero. Navegar por Trabajo y volver a comprobar después de recorrer
  Biblioteca y de terminar las dos comprobaciones de Bun.
- **Esperado:** la carga termina con proyectos, un estado vacío confirmado o
  un error recuperable. Un proyecto con carpeta local se puede seleccionar.
- **Obtenido:** la barra permanece en «Cargando proyectos…», con contador 0;
  Tablero muestra «Actualizando proyectos y tareas…» y «Los proyectos aún no
  se han cargado.». Cerebro tiene el selector vacío y deshabilitado. Al inicio,
  Área de trabajo mostraba «Este proyecto ya no está disponible». No se observó
  un error de carga que explicara o resolviera la espera.
- **Impacto:** impide seleccionar un proyecto, acceder a fases existentes y
  comprobar el veredicto A7. No se afirma que no existan proyectos ni tareas:
  su carga no se completó. No se creó un proyecto en servicios reales para
  sortear el bloqueo.

### QA-05 · Media · Cerebro permite analizar sin identificar el proyecto en pantalla

- **Pasos:** desde el estado inicial de Área de trabajo no disponible, abrir
  Cerebro con el selector vacío/deshabilitado; desplegar sus seis secciones.
  Abrir Secretos y dependencias → Analizar sin red.
- **Esperado:** identificar claramente el repositorio antes de analizarlo, o
  bloquear el análisis hasta seleccionar un proyecto válido.
- **Obtenido:** se muestran las secciones por proyecto y sus controles pese
  al selector vacío. Analizar sin red pasa por «Comprobando…» y devuelve
  «Sin riesgos identificados en lo comprobado. No garantiza ausencia de
  secretos ni vulnerabilidades.» / «Base 408c3aa34f38». No se identifica el
  nombre o ruta del proyecto seleccionado. Tras navegar a Ajustes, Cerebro
  pasa a mostrar «Abre o crea un proyecto con una carpeta local para empezar»
  y únicamente conserva Cupos y modelos.
- **Impacto:** resulta ambiguo qué repositorio se comprobó. No se comprobó que
  fuera un repositorio incorrecto ni se atribuye el resultado a este checkout.
  El análisis no activó la comprobación; no se consultó OSV.

## Recorrido que sí respondió

- Cerebro abrió con seis secciones cerradas; cada desplegable respondió.
  Preguntas mostró ausencia de preguntas; Memoria mostró 0 notas y aceptó
  texto en su búsqueda; Directorio e Impacto informaron su desactivación.
  Cupos mostró los controles locales y aclaró que el límite diario no es un
  límite en dinero. No se guardaron reglas, activaciones ni respuestas.
  La ausencia de consultas con secciones cerradas no puede certificarse
  solamente con texto y snapshots.
- Mis instalados y MCPs y plugins mostraron «Selecciona o crea un proyecto».
  La segunda vista explicó apagado por defecto, aislamiento por proyecto y
  exclusión de hooks, ajustes y mods. No ofrecieron una instalación sin proyecto.
- Se abrió Explorar GitHub: apareció la interfaz de respaldo y el aviso de
  código de terceros sin revisar. No se enviaron búsquedas ni se abrieron
  repositorios o enlaces externos; no se certifica que la carga automática
  de esa vista haya obtenido resultados ni que no haya intentado una consulta.
- La navegación a Tablero, Trabajo, Proyectos, Reuniones, Reportes, Biblioteca
  y Ajustes siguió respondiendo a MCP. Trabajo mostró 0 tareas; Biblioteca
  mostró su estado vacío y aceptó una búsqueda; Reportes llegó a «Sin reportes
  todavía». Solo se abrieron las vistas, sin enviar formularios ni modificar
  datos de servicios. No se inspeccionó tráfico para certificar sus lecturas.
- Añadir proyecto abrió el formulario Nuevo proyecto y Crear proyecto estaba
  deshabilitado con campos vacíos. Se canceló sin escribir ni crear nada.
  Se probaron minimizar/restaurar paneles y maximizar Skills; no se cerró la
  app. Se cerró únicamente el panel Tablero agregado durante esta prueba.

## Comprobaciones locales solicitadas

Desde `prototipo/`, con Bun y sin instalar dependencias:

| Comando | Resultado |
| --- | --- |
| `bun test src` | 643 correctas, 0 fallos; 136 archivos; salida 0. |
| `bun run check` | 0 errores y 0 avisos; 792 archivos revisados; máximo 902 líneas; salida 0. |

No se ejecutaron builds, Cargo ni Playwright. No se tocó Rust y la consigna
prohibía compilar. Los checks verdes no invalidan los errores interactivos.

## Qué no se pudo probar y dudas pendientes

- **Veredicto A7:** no hubo una fase accesible por UI. No se abrió la pantalla
  de veredicto ni se verificaron sus tres niveles, grupos, huella, aceptación
  adicional o integración. No se generaron fases con agentes ni se integró.
- **A1–A5 de punta a punta:** no se verificaron memoria entre agentes,
  reintentos con lecciones, pregunta/continuación, cálculo del directorio ni
  detección de consumidores borrados; requieren contexto y/o ejecuciones que
  no estuvieron disponibles o estaban prohibidas. No se activaron funciones.
- **A6:** solo se observó el análisis local descrito en QA-05. Sin cambios
  preparados ni secretos de prueba, no se verificó un hallazgo `rompe`, paquetes
  vulnerables, redacción o consulta OSV. No se modificó código para provocarlos.
- **A8:** no se probaron agotamiento, escalera, presupuesto ni reanudación.
  No se consultó cuota, actualizaron cuentas o cambiaron sesiones.
- **L1–L5:** los errores de catálogo/rankings/empresas bloquearon detalles,
  contenido, autor/licencia, seguridad, orden de datos, fechas, paginación y
  respaldo desde caché. Sin proyecto e instalación autorizada no se probaron
  Mis instalados con contenido, revisión de archivos, commit/SHA-256,
  actualización, desinstalación, compatibilidad con agentes ni aprobación
  reforzada. No se instaló contenido ni se activó MCP/plugin alguno.
- Los mensajes de validación no prueban si cambió la fuente, si hay caché
  incompatible o si el adaptador falla: queda diagnosticarlo sin relajar
  validaciones ni sustituir resultados por datos inventados.
- Se inspeccionaron textos y estados por MCP, no capturas de píxeles: no se
  certifican tipografía, contraste, tokens, solapamientos, foco por teclado,
  lector de pantalla, ambos temas o ventana angosta. Tampoco carga diferida
  real, latencia, memoria, FPS, arranque, Windows o Android físico.

La QA queda **bloqueada para aprobación funcional completa** por QA-01–QA-04.
No se declara satisfecho ningún «Listo cuando» que requiera los recorridos
pendientes anteriores.
