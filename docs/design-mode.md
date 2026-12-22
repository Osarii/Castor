# Quimera Design Mode — Svelte 5 y Rust

Rama: `feat/design-mode-lodge`, basada en `experimentos/servo-lodge`. El editor usa el motor estático existente de Lodge y un adaptador CDP escrito en Rust para ejecutar proyectos que necesitan JavaScript. El prototipo Servo conserva su ventana experimental; no se afirma que Servo exponga CDP ni que esté embebido en Tauri.

## Funciones implementadas

| Área | Implementación |
| --- | --- |
| Workspace | Pantalla Svelte dentro de DEVSEC, proyecto/repositorio activo, exploración de archivos fuente, lectura de código, paneles redimensionables y estilos que reutilizan las variables de Quimera. |
| Navegador | Adaptador Lodge para documentos estáticos y adaptador CDP para Chromium/Chrome/Edge. Navegación, historial, recarga, hasta cinco pestañas, clics, escritura, teclas, desplazamiento y viewports de escritorio/tableta/móvil. Al abrir un proyecto, prioriza `index.html` en raíz, `public/`, `src/`, `dist/`, `build/` y `www/`; si la URL raíz muestra un índice, informa y ofrece abrir la ruta encontrada. |
| Servidor de desarrollo | Rust inicia el comando del proyecto (`quimera:dev`, `arranque.ts` o `dev`/`start`), guarda un log y detiene el proceso que inició. La navegación confirma si el servidor responde. |
| Selección | Hover con etiqueta y dimensiones, selección por posición o selector, selección del padre y Escape. Las coordenadas se transforman al viewport real. El modo de diseño no envía los clics al proyecto. |
| Inspector | HTML acotado y saneado, texto visible, atributos permitidos, accesibilidad, selector, rectángulo, contexto padre/hijos y copia del elemento. CDP obtiene estilos computados, inline, valores del padre y reglas CSS accesibles con su procedencia. |
| Anotaciones | SQLite por proyecto: creación, edición, eliminación, regreso por selector, selección individual/múltiple y estados de ejecución. No se borran por un error de envío ni al ejecutar Fiber. |
| Capturas | PNG real del navegador dinámico, recorte de elementos, exportación y capturas de la vista estática. Los controles privados se ocultan durante el PNG y se restauran después. |
| Editor gráfico | Svelte: selección, rectángulo, flecha, línea, lápiz, texto, resaltado, borrar, deshacer y rehacer. Original y trazos se guardan por separado en SQLite. Un error conserva la instrucción y los dibujos. |
| Código fuente | Búsqueda de archivos reales de HTML/CSS/JS/TS/Svelte/React/Vue. Combina atributos/texto y referencias de source maps a archivos existentes. Las coincidencias permanecen identificadas como candidatas. |
| Contexto de agentes | Rust prepara JSON estructurado con anotaciones, candidatos, capturas originales y dibujos en `docs/design-context/<uuid>/`. El objetivo enviado a Fiber apunta a ese contexto y respeta su límite de longitud. |
| Agentes | El plan se prepara mediante el chat existente. La ejecución directa usa `fiber_rs::agents::ejecutor_desde_env`, el manifiesto y los límites de Fiber; incluye confirmación de cuota, cancelación y progreso real. No se añadió otro proveedor de IA. |
| Edición e historial | Antes de ejecutar, Rust registra los archivos autorizados. Al terminar conserva sus versiones finales, la evidencia de Fiber y las diferencias. La reversión rechaza la operación completa si un archivo tiene cambios posteriores. |
| Actualización y verificación | El navegador mantiene el HMR de Vite. Un contador de mutaciones permite refrescar la captura cuando cambia la página. Después de una misión, la UI actualiza el preview, guarda una captura posterior y vuelve a inspeccionar los selectores de las anotaciones. |
| Comparación | Galería antes/después. Solo compara capturas con igual URL, viewport, desplazamiento y región. Registra si cambiaron los píxeles y conserva la evidencia de pruebas/auditoría de Fiber. La revisión de diseño sigue siendo del operador. |

## La página en el navegador de Quimera (macOS)

En macOS, Diseño abre la página en una vista propia de Quimera (`design/nativa.rs`, WKWebView hija de la ventana), no como imágenes de un navegador de fondo. Se desplaza y responde como en cualquier navegador. Windows y Linux siguen con CDP hasta tener ahí la foto de la vista.

- **Lugar:** `VistaNativa.svelte` guarda el espacio y manda `layout`, que va sin turno para poder ocultar la página aunque esté cargando. La vista nativa siempre queda encima del HTML: con un menú, un diálogo o la paleta abiertos se deja su imagen (`still`) y se oculta. Todo menú nuevo tiene que estar en los selectores de `internet/geometria.ts`.
- **Editar:** `editor.js` dibuja el contorno dentro de la página y anota el toque; Quimera lo consulta con `mark` y usa los mismos `inspect.js` y `previa.js` que CDP.
- **Fotos:** solo al dibujar, exportar o guardar una captura; los campos privados se ocultan al tomarla.
- **Como un navegador:** se retiran los scripts que Tauri pone en toda vista; si no, un proyecto Tauri (`isTauri`) cree estar en su app y pide sus datos a Quimera. Las confirmaciones de la página salen como hojas de macOS.
- **Permisos:** la vista no recibe comandos de Tauri, cámara, micrófono ni descargas, usa datos temporales y solo navega a servidores locales. No filtra anuncios ni los recursos externos que pida la página; por eso no aparece «Protecciones».
- **Varias vistas en «main»:** `get_webview_window("main")` devuelve `None` mientras la página está abierta. En Rust hay que usar `get_window("main")`.

## Navegación y rendimiento

La interfaz mantiene Svelte 5, Rust y Tauri. La configuración del proyecto se pliega después de abrirlo, las pestañas y la dirección tienen su propia barra y «Solo navegador» permite ampliar la página. La vista se ajusta al ancho **y al alto** disponibles, sin deformar la imagen ni recortar controles inferiores. Conserva los temas de Quimera y admite pantallas pequeñas y movimiento reducido.

El botón Cancelar interrumpe las cargas CDP sin esperar el bloqueo del navegador y descarta la captura anterior para evitar inspeccionar una página desactualizada. Atrás y adelante esperan una navegación real y el documento cargado antes de generar la captura. Los tiempos agotados se comunican como errores.

En Windows y Linux, durante el desplazamiento el navegador manda imágenes JPEG en continuo (`Page.startScreencast`, acción `scroll`) y, al detenerse, se toma un PNG nítido (`scroll_end`); los controles privados siguen ocultos todo ese tiempo y el elemento elegido se conserva. La escritura se agrupa antes de solicitar una captura; los clics y las teclas de edición conservan su orden. El pegado se divide por el límite UTF-8 de Rust sin perder caracteres y se admite composición de texto. Los comandos del navegador se serializan por proyecto para que un refresco de fondo no invalide una entrada en curso; la cancelación y otros proyectos permanecen independientes.

Reabrir el mismo proyecto reutiliza su navegador, página, servidor y estado de Fiber. Cambiar su repositorio o motor se rechaza mientras tiene una misión activa. Los procesos de desarrollo que terminaron pueden volver a iniciarse. El tamaño del viewport se mantiene al cambiar de pestaña y los observadores de actualización se instalan de forma idempotente por documento.

Las pruebas de interfaz incluyen el workspace completo con un transporte de prueba: configuración, escritura agrupada, modo sin paneles, ajuste de la página y restauración de una sesión. Las pruebas Rust usan Chromium y Vite reales para comprobar cancelación de cargas lentas y recuperación posterior, historial entre documentos y anclas, navegación, viewport entre pestañas, recarga, observación del DOM y HMR. No se interpreta el transporte de prueba como una validación del IPC de una aplicación Tauri abierta.

## Editar desde la página

Entrar a **Diseño** abre el proyecto, inicia su página y la muestra, sin configurar nada. `development.rs` prefiere `quimera:dev` y `arranque.ts` (página y servidor de datos), usa puertos libres propios y completa el `PATH` mínimo que recibe una app abierta desde el Finder. Si la página no abre, la pantalla muestra lo que dijo el proyecto y «Intentar de nuevo».

**Editar** abre el panel. Al tocar un elemento se puede cambiar su texto y sus estilos: `edit_preview` lo muestra en la página al instante, sin tocar archivos. **Guardar cambio** (`edit_apply`, `edicion.rs`) escribe solo cuando hay un único lugar en el código; después la pantalla comprueba que la página quedó como se pidió y, si no, revierte y lo dice. **Deshacer** usa la reversión del historial. No interviene ningún agente ni se gasta cuota.

El cambio se guarda en el historial local del proyecto solo si esos archivos no tenían cambios previos (`guardado.rs`), para no frenar la unión de una fase.

Cuando el texto se arma en el código, sale de datos o el estilo está repartido, se ofrece **Pedir a Quimera**: una misión corta sobre los archivos candidatos (`mission_scope`), con confirmación porque usa cuota. **Dejar anotado** conserva el pedido para después.

## Arquitectura

- `navegador/browser-core`: motor Rust existente de Lodge. Conserva DOM, CSS y layout. Los fragmentos inline mantienen su identidad de nodo para el hit testing.
- `navegador/design-mode`: inspección estática, navegador CDP, política de destinos, capturas/trazos, SQLite, localización de fuentes, contexto de agentes, historial y gestión del servidor de desarrollo.
- `prototipo/src-tauri/src/design.rs`: comandos privilegiados, sesiones/generaciones, eventos y validación del proyecto.
- `prototipo/src-tauri/src/design_agent.rs`: adaptador al ejecutor real de Fiber, cancelación, progreso, evidencia y cierre del historial.
- `prototipo/src/lib/modulos/design`: componentes Svelte del workspace, navegador, editor de capturas, galería e historial.

Los comandos siguen `invoke('design_mode', { action, data: { project_id, ... } })`. Rust emite `browser:navigated`, `agent:started` y `agent:completed`; la UI consulta el progreso y elimina listeners/timers al desmontarse. El contenido inspeccionado no recibe IPC de Tauri.

## Ejecutar

Requiere Rust 1.90+, Bun 1.4.5 y los requisitos nativos de Tauri 2 para el sistema operativo. En Linux hacen falta GTK 3, WebKitGTK 4.1, libsoup 3 y sus paquetes de desarrollo. En Windows se usa WebView2, como en Quimera existente.

```bash
cd prototipo
bun install --frozen-lockfile
bun run tauri dev
```

1. Iniciar sesión en Quimera y abrir DEVSEC → Design Mode.
2. Elegir el proyecto y su repositorio Git local.
3. Elegir **Lodge Rust estático** para HTML estático o **Dinámico (CDP / Chromium)** para aplicaciones Svelte/React/Vue.
4. Para CDP, instalar Chromium, Chrome o Edge. `CASTOR_CHROMIUM_BIN` permite indicar su ejecutable. El lanzador de producción conserva el sandbox del navegador y utiliza un perfil propio temporal.
5. Iniciar el servidor con el botón o desde una terminal y navegar a su dirección local.
6. Activar Design Mode, seleccionar un elemento y crear anotaciones. Para un recorte, usar **Grab Element**. Para dibujar sobre el viewport completo, usar **Dibujar sobre captura**.
7. Configurar en el chat del proyecto el commit base, archivos exactos de código/pruebas y comando de pruebas. Seleccionar las anotaciones/capturas que se incluirán.
8. **Enviar al agente** prepara el plan en el chat. **Ejecutar cambios con Fiber** pide confirmar el consumo de cuota y utiliza los proveedores ya configurados en Quimera.
9. Revisar progreso, resultado y diferencias en Historial. Comparar las capturas y, si corresponde, confirmar una reversión.

Para una ejecución real se necesitan los CLI, sesiones y variables que ya exige Fiber (`ORCHESTOR_CLAUDE_BIN`, `ORCHESTOR_CODEX_BIN`, `ORCHESTOR_AGY_BIN`, `ORCHESTOR_MISSION_CODEX_HOME` y la configuración de aislamiento de la plataforma). Si faltan, la app devuelve el error real antes de iniciar la misión. No se utilizan agentes simulados como alternativa en producción.

## Persistencia y protección

- Anotaciones, capturas y operaciones: `app_data_dir/design-mode/annotations.sqlite`.
- Capturas y trazos permanecen separados. Las versiones de archivos se conservan en el historial local.
- Los artefactos de contexto se guardan en `docs/design-context/` para que el sandbox lector de Fiber pueda acceder a ellos. Se añade ese directorio a `.git/info/exclude` sin sobrescribir las exclusiones existentes. No se modifican `.gitignore` ni archivos de aplicación para preparar el contexto.
- La preparación de contexto requiere un checkout con `.git` local como directorio; los linked worktrees requieren una adaptación adicional del almacenamiento de artefactos.
- La red de los proyectos inspeccionados se limita a HTTP(S) de loopback. Rust valida las redirecciones/subrecursos y el navegador usa un proxy local sin reenvío para impedir salidas de otras pestañas. Los CDN externos no forman parte de la política actual.
- No se recopilan valores de inputs, textarea, contenteditable, scripts o cookies. Es posible inspeccionar el contenedor de un formulario, pero los controles y sus subárboles se excluyen de texto y HTML; contraseña, tarjetas, tokens y autofill no se exponen. Los controles privados se ocultan al capturar. HTML/CSS/textos se tratan como datos no confiables.
- Las lecturas/escrituras se restringen al repositorio autorizado. La búsqueda no sigue enlaces fuera del proyecto, no lee `.env` y limita tamaños/número de archivos.
- Los registros interrumpidos se conservan para inspección; cerrarlos manualmente no habilita una reversión de cambios cuya autoría no se pudo establecer.
- Las respuestas obsoletas de navegación/inspección se descartan. Las anotaciones pendientes sobreviven a los fallos de comunicación.

## Comprobaciones

```bash
cd prototipo
bun test
bun --bun svelte-check --tsconfig tsconfig.json
bun run build
bun --bun playwright install chromium
bun run test:design
cd ../navegador
cargo test --locked -p quimera-browser-core -p quimera-design-mode
cargo test --locked -p quimera-design-mode -- --include-ignored
cd ../prototipo/src-tauri
cargo test --lib --locked
```

Las pruebas opt-in de Design Mode necesitan Bun, dependencias frontend y Chromium. `CASTOR_CHROMIUM_BIN` selecciona el ejecutable para Rust; `CASTOR_TEST_CHROMIUM_BIN` selecciona el ejecutable para Playwright. En este entorno se usó `/usr/bin/chromium`. Solo el fixture Rust de navegador, compilado con `cfg(test)`, permite ejecutar Chromium sin sandbox dentro del contenedor de pruebas; esa opción no está expuesta por el lanzador de producción.

Validación local de esta entrega:

- 181 pruebas Bun pasan.
- Svelte: 0 errores y 0 advertencias.
- Build Vite: pasa.
- 5 pruebas de interfaz en Chromium pasan: selección, dibujo/deshacer/rehacer, persistencia de instrucciones ante error y rechazo de comparaciones incompatibles.
- 20 pruebas de Design Mode, incluyendo las opt-in, pasan. Cubren navegación real, JavaScript/CSS, PNG, recortes, pestañas, viewport, mutaciones, SQLite/reinicio, rutas/symlinks, source maps, diferencias, reversión, contexto y gestión de un proceso Bun real.
- Una prueba levanta Vite con un componente Svelte real, modifica su archivo fuente y comprueba que HMR cambia el DOM, el CSS y los píxeles de la captura sin recargar manualmente.
- Las pruebas de `browser-core` pasan; sus pruebas ignoradas preexistentes permanecen separadas de las ejecutadas.
- Las 17 pruebas de la biblioteca Tauri pasan. La compilación nativa y el enlace se comprobaron usando bibliotecas Debian verificadas extraídas dentro del workspace, sin modificar el sistema.

El workflow `Design Mode Lodge` valida Rust en Linux y frontend/Tauri en Windows. Su resultado remoto es independiente de estas comprobaciones locales.

## Límites de verificación

No se ejecutaron misiones con Claude/Codex/Antigravity reales ni se consumió su cuota. La ruta está conectada al ejecutor existente, pero la comprobación integral con proveedores autenticados requiere la configuración del operador y su confirmación en la app.

Las coincidencias de código fuente son candidatas verificables en archivos reales; no se promete identificar de forma inequívoca todos los componentes de cualquier framework. Las reglas CSS de hojas inaccesibles por las políticas del navegador no se inventan. La inspección dinámica se realiza sobre el documento principal; no se afirma soporte completo de todos los documentos internos de iframes.

La integración dinámica usa el adaptador CDP. El prototipo Servo continúa separado y su inspección/embebido nativos siguen pendientes. El SVG estático de Lodge no se presenta como un navegador JavaScript completo. No se certifica el cumplimiento de la instrucción de diseño por el mero hecho de que cambien los píxeles: el historial separa pruebas/auditoría, presencia del elemento y revisión visual del operador.

## Inicio y protecciones de Brave

La vista de proyecto incorpora un inicio y un panel de bloqueo HTTP(S) con el motor `adblock-rust` y los colores actuales de Quimera. La navegación continúa limitada a servidores locales. Consulta [alcance, configuración y pruebas](navegador/protecciones-brave.md).
