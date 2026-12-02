# QA por MCP · Persona A · 1 de diciembre de 2026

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
