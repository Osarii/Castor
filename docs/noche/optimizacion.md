# O1 · Auditoría de optimización

Medición: 27 de noviembre de 2026, macOS, árbol de `prototipo/`, Bun y Vite instalados localmente. Se compiló sin descargar paquetes, abrir la aplicación, conectar servicios ni ejecutar navegadores externos. Las cifras de compilación son una muestra, no un promedio ni una medición de arranque de usuario.

## Línea base y resultado aplicado

| Medida | Antes | Después | Lectura |
| --- | ---: | ---: | --- |
| `bun run build`, tiempo informado por Vite | 5,13 s | 4,77 s | Variación de una sola muestra; no atribuirla al cambio |
| `bun run build:movil`, tiempo informado por Vite | 3,40 s | 3,30 s | Igual limitación |
| `dist/`, `du -sk` | 3240 KiB | 2696 KiB | −544 KiB, −16,8 % en disco |
| `dist-movil/`, `du -sk` | 2448 KiB | 1904 KiB | −544 KiB, −22,2 % en disco |
| CSS escritorio `Ondas` | 79,80 kB | 21,10 kB | −58,70 kB |
| CSS móvil principal | 112,88 kB | 54,18 kB | −58,70 kB |

Se quitaron las importaciones de Bricolage Grotesque, que no tenía usos en `src/`, y se conservaron Nunito para la marca y JetBrains Mono en subconjuntos latinos. Los textos de interfaz siguen usando la fuente del sistema. Los caracteres fuera del subconjunto latino recurren a la fuente de respaldo. Este ahorro reduce recursos empaquetados; no prueba una mejora de fotogramas ni de memoria residente.

### Chunks de producción

Tamaños sin comprimir de Vite; entre paréntesis, gzip. Los nombres con hash cambian entre builds.

| Entrada y chunk | Antes | Después |
| --- | ---: | ---: |
| Escritorio `main.js` | 499,79 kB (156,87) | 499,79 kB (156,87) |
| Escritorio `Ondas.js` | 352,52 kB (100,32) | 352,52 kB (100,32) |
| Escritorio `movil.js` | 206,13 kB (70,20) | 206,13 kB (70,20) |
| Escritorio `main.css` | 235,14 kB (38,69) | 235,14 kB (38,69) |
| Escritorio `Ondas.css` | 79,80 kB (27,85) | 21,10 kB (5,70) |
| Escritorio `movil.css` | 33,07 kB (5,63) | 33,07 kB (5,63) |
| Android/web móvil `index.js` | 509,53 kB (155,22) | 509,53 kB (155,22) |
| Android/web móvil `index.css` | 112,88 kB (33,10) | 54,18 kB (10,74) |

El build de escritorio tiene también dos chunks `dist-js` de 0,11 y 1,11 kB. En ambos builds permanece un PNG de 582,23 kB. El bundle móvil sigue por encima del aviso de Vite de 500 kB. El build de escritorio avisó que el `import()` de `vistaFases.ts` en `TrabajoPersistente.svelte` no separa código porque otras vistas lo importan estáticamente.

## Hallazgos de ejecución y límites

- **Arranque.** No hay tiempo de arranque de aplicación medido. El build tarda 4,77/3,30 s, pero no es arranque. `App.svelte` importa de forma estática las vistas principales y `AppMovil.svelte` importa ambos roles; `jsqr` se importa estáticamente desde la vista del escáner. Separar por ruta podría bajar JS inicial, pero hay que medir primera pintura y latencia de apertura de cada vista antes de hacerlo.
- **Svelte y sondeo.** Hay 14 componentes `.svelte` con `setInterval` y 26 referencias a `setInterval`/`setTimeout`. Se revisaron los sondeos principales: `App.svelte` limpia el intervalo de tareas de 5 s; `ActividadEnVivo.svelte` limpia el de 2 s y evita consultas simultáneas; `BrowserHub.svelte` limpia el de 2 s; `DesignMode.svelte` limpia tres intervalos al desmontar; `NavegadorInternet.svelte` limpia el de 1,5 s al cerrar. Esto no equivale a demostrar ausencia de fugas en todos los componentes. `cargarTareas()` no evita dos invocaciones simultáneas entre el intervalo y las acciones de usuario.
- **Ventanas y memoria.** `VentanaEscritorio.svelte` oculta una minimizada con `display:none`, mientras `PanelesEscritorio.svelte` mantiene montado su contenido. Por ello una ventana minimizada conserva estado, DOM y sus sondeos hasta cerrarse. Es comportamiento observable en código, sin cifra de memoria residente: no se abrió una sesión Tauri autenticada ni se tomó un perfil de heap.
- **Blur y glass.** `glass.css` activa `blur(22px) saturate(125%)` en tema oscuro cuando el sistema lo soporta y no pide transparencia reducida. Se aplica a varias superficies y a una capa decorativa por ventana. El tema claro y la opción sólida usan `none`. No hay coste en ms/cuadro medido; exige perfil de composición con varias ventanas abiertas antes de ajustar la apariencia del compañero.
- **Supabase.** Hay diez llamadas escritas a `auth.getSession()` en el frontend, cinco dentro de `escucha.ts`; no implican diez consultas por pantalla. `supabaseMovil.ts` agrupa IDs de empresarios en una consulta a `perfiles` y devuelve funciones de limpieza de suscripciones; la suscripción de avisos se elimina con `removeChannel`. No se contactó Supabase, así que no hay conteo de solicitudes reales, latencia ni bytes transferidos.
- **Rust y procesos.** En `src-tauri/src/design.rs` la navegación y acciones del navegador pasan por `spawn_blocking`, pero hay secciones con `Mutex` de sesiones, servidor y agente; falta medir duración y contención. `fiber-rs` usa hilos y procesos para misiones, con cancelación y mapas compartidos. `design-mode` crea procesos de navegador y servidor de desarrollo; sus `Drop` intentan cerrarlos, esperan al hijo y fuerzan terminación si hace falta. No se ejecutaron procesos hijos ni se comprobó con `ps` que queden cero descendientes tras una sesión real.
- **Binario y APK.** No hay APK en `CARGO_TARGET_DIR`. Allí existe un `debug/castor` de **99 047 104 bytes** (26 de noviembre) y un `debug/castor-mcp` de **9 622 688 bytes** (25 de noviembre). Son artefactos previos de depuración, no tamaños de la compilación actual ni de publicación. No se compiló APK porque requeriría entorno Android y podría descargar dependencias.

## Plan por impacto esperado

1. **P0 · Medir arranque real, memoria y fluidez en escritorio y Android.** En una sesión local aislada y sin servicios reales, registrar inicio del proceso → primera pintura, RSS/heap con 1 y 5 ventanas (visibles y minimizadas), y tiempo por cuadro al abrir/mover ventanas con glass activo y sólido. Repetir 5 veces en frío y caliente; conservar mediana y dispositivo. Esto decide el siguiente cambio sin apostar por una optimización que empeore la experiencia.
2. **P1 · Reducir trabajo de ventanas minimizadas.** Pausar sus sondeos y suscripciones cuando no son visibles, sin destruir formularios ni estado. Comprobar que se actualizan al restaurar y que un proceso hijo se cierra al cerrar el panel. Impacto probable en CPU, red y memoria con varias ventanas; medir antes/después.
3. **P1 · Evitar consultas simultáneas de tareas.** Compartir una única petición en curso en `cargarTareas()` para el sondeo de 5 s y sus cinco sitios de invocación. Verificar que un fallo permite reintento y que la acción manual ve datos recientes. Impacto condicionado a latencia real de la operación Tauri.
4. **P2 · Separar carga inicial móvil por rol y escáner.** Probar importación diferida de `AppEmpresario`, `AppFdeMovil` y `jsqr`; comparar bytes cargados, primera pintura y tiempo de cambio de rol/vista. El chunk de 509,53 kB justifica el experimento; no se aplicó aún para no añadir espera sin medir.
5. **P2 · Evaluar superficies glass y procesos Rust.** Perfilar composición con 22 px de blur y contar hilos/descendientes al abrir/cerrar diseño. Optimizar solo rutas con coste demostrado; conservar los tokens, contraste y controles de accesibilidad actuales.
6. **P3 · Medir artefactos de publicación.** Construir en entorno Android ya preparado y registrar APK por ABI, binario release y recursos comprimidos. El debug de 99 MB no sirve de objetivo de tamaño de publicación.

## Verificación de este cambio

`bun test src`: 267 pasan, 0 fallan. `bun run check`: 0 errores, 0 avisos; archivo mayor 950 líneas, dentro del límite. `bun run build` y `bun run build:movil`: ambos completan. No hubo cambios de Rust. Duda pendiente: decidir si la tipografía de marca necesita glifos no latinos para nombres futuros; la interfaz actual es española.

## O2 · Optimización aplicada (27 de noviembre de 2026)

Se separaron las vistas de escritorio por apertura de sección o panel y, en móvil, las vistas por rol y el escáner QR. `jsqr` solo se carga al abrir la cámara cuando no existe `BarcodeDetector`. El navegador de escritorio deja de sondear al minimizarse; Trabajos suspende la suscripción Realtime y los dos intervalos del QR y los reanuda al restaurarse. `cargarTareas()` comparte la petición en curso; las acciones que modifican tareas piden una lectura posterior para no mostrar el resultado anterior a la acción. Un test cubre concurrencia, lectura posterior, fallo y reintento.

| Medida de compilación, una muestra | Antes O2 | Después O2 |
| --- | ---: | ---: |
| JS principal de escritorio | 499,79 kB (156,87 gzip) | 153,28 kB (49,63 gzip) |
| CSS principal de escritorio | 235,14 kB (38,69 gzip) | 83,97 kB (14,78 gzip), más 20,85 kB (5,62 gzip) de CSS compartido inicial |
| JS de entrada móvil | 509,53 kB (155,22 gzip) | 19,22 kB (7,62 gzip) + 297,76 kB (82,63 gzip) compartidos iniciales |
| CSS de entrada móvil | 54,18 kB (10,74 gzip) | 26,52 kB (6,69 gzip) |
| `dist/`, `du -sk` | 2696 KiB | 2820 KiB (+124 KiB) |
| `dist-movil/`, `du -sk` | 1904 KiB | 1928 KiB (+24 KiB) |
| Build escritorio / móvil, tiempo Vite | 5,97 / 3,63 s | 3,73 / 2,64 s |

Los archivos de entrada no representan todos los recursos iniciales: el HTML de escritorio precarga también módulos compartidos, y las vistas diferidas se cargan al abrirse. La reducción de bytes iniciales implica más archivos y aumenta el tamaño en disco del directorio de build; **no se ha demostrado una reducción del tamaño del instalador o APK**. Los tiempos de build son muestras únicas y no miden arranque. El aumento de `dist/` y `dist-movil/` es una regresión de tamaño que debe resolverse o aceptarse con una medición de empaquetado antes de publicar.

Verificación final: `bun test src` 268 pasan, 0 fallan; `bun run check` 0 errores y 0 avisos, máximo 950 líneas; ambos builds completan. No se cambió Rust, por lo que no correspondía `cargo test`. Quedan pendientes las cinco repeticiones de arranque y perfiles de RSS/fotogramas en escritorio y Android, tamaño de binario/APK de publicación y perfil de blur/contención Rust. Sin esos datos no se alteró el glass del diseño ni la concurrencia Rust. Duda: comprobar en sesión real la latencia al abrir por primera vez una vista diferida y el estado de suscripciones tras minimizar/restaurar varias ventanas.

## O1b · Navegador de Internet sin Chromium externo (evaluación)

**Decisión:** no se sustituyó `src-tauri/src/internet.rs` ni `src/lib/shell/NavegadorInternet.svelte`. La condición de salida de O1b exige que una página remota no alcance loopback ni la red local. Con las API de Tauri 2 disponibles en este proyecto, no se puede garantizar esa condición al cargar directamente HTTP(S) en un webview del sistema sin añadir una capa de filtrado de tráfico. Se conserva el comportamiento actual conforme a la alternativa indicada para O1b; no se presenta el navegador actual como solución a esa política de red.

- `WebviewBuilder::on_navigation` permite rechazar URL de navegación principal, pero no intercepta las solicitudes HTTP(S) de subrecursos o `fetch` hechas por la página. `on_web_resource_request` se aplica al protocolo de recursos de la aplicación Tauri, no a toda la red del webview. Validar la barra y los enlaces tampoco cubre redirecciones de subrecursos, nombres públicos que resuelven a IP privadas ni DNS rebinding.
- El webview hijo integrado requiere activar la función `unstable` de Tauri para `Window::add_child`; además habría que sincronizar posición, tamaño, visibilidad y ciclo de vida con las ventanas del escritorio. Es trabajo factible, pero no resuelve el bloqueo de red.
- Un proxy que valide *cada* conexión y destino DNS podría cerrar esa brecha, pero `WebviewBuilder::proxy_url` en macOS exige `macos-proxy` y macOS 14+, mientras la app admite macOS 13. Un filtro nativo por plataforma o elevar el mínimo de macOS requiere diseño, implementación y pruebas de seguridad adicionales. No cabe en esta sustitución sin nuevas dependencias ni pérdida de compatibilidad.
- La ausencia de capabilities remotas en `src-tauri/capabilities/default.json` es una base para negar IPC a páginas remotas. Aun así, esa barrera tendría que verificarse en los webviews nuevos, incluidos enlaces que abran ventanas; la política de red fallaría antes de llegar a esa prueba.

**Estado actual que conviene corregir aparte:** `validate_internet_url` en `navegador/design-mode/src/browser.rs` admite HTTP(S) sin credenciales, pero no excluye `localhost`, IP privadas ni nombres que resuelvan a la red local. El aislamiento del proceso CDP y su perfil no es un bloqueo de red. Por ello no se debe atribuir al navegador vigente el cumplimiento de la nueva política. Una implementación posterior debe cubrir navegación, subrecursos, redirecciones y resolución DNS, además de probar que ninguna página remota recibe IPC.

**Modo Diseño:** permanece en CDP. Quitarle el Chromium externo costaría sustituir su automatización de DOM y entrada, capturas, inspección, edición, navegación y sincronización de eventos por API nativas de WKWebView y equivalentes en Windows, además de revalidar sus flujos y rendimiento. No es un simple cambio de vista. En Windows el webview del sistema es **WebView2, basado en Chromium**: retiraría el proceso de Chromium que lanza hoy la app, pero no eliminaría Chromium como motor en esa plataforma.

**Dudas y verificación pendiente:** elegir una estrategia de filtrado de red que funcione en macOS 13 y Windows sin elevar arranque, memoria ni tamaño; comprobar el aislamiento de IPC y los desvíos de red en una sesión Tauri real. Esta evaluación fue de código y API local, sin iniciar un navegador ni contactar servicios.

## O3 · Segunda pasada (27 de noviembre de 2026)

Se repitieron ambos builds sobre el árbol final de la noche, ya con los cambios de interfaz, móvil, seguridad y QA. La regresión concreta de recursos era que `@fontsource/jetbrains-mono/latin-{400,500,600}.css` incluía WOFF y WOFF2 de cada peso. `src/app.css` conserva los tres pesos y carga solo WOFF2, soportado por los webviews de las plataformas objetivo. No se modificaron dependencias ni procesos.

| Medida | O1 después | O2 después | Antes O3, con cambios nocturnos | Después O3 |
| --- | ---: | ---: | ---: | ---: |
| `dist/`, `du -sk` | 2696 KiB | 2820 KiB | 2852 KiB | **2768 KiB** |
| `dist-movil/`, `du -sk` | 1904 KiB | 1928 KiB | 1936 KiB | **1852 KiB** |
| JS de entrada escritorio, sin comprimir (gzip) | 499,79 (156,87) kB | 153,28 (49,63) kB | 156,58 (50,44) kB | **156,58 (50,43) kB** |
| JS de entrada móvil, sin comprimir (gzip) | 509,53 (155,22) kB | 19,22 (7,62) kB | 21,31 (8,32) kB | **21,31 (8,32) kB** |
| CSS de entrada móvil, sin comprimir (gzip) | 54,18 (10,74) kB | 26,52 (6,69) kB | 27,47 (6,84) kB | **27,27 (6,80) kB** |
| Tiempo Vite escritorio / móvil, una muestra | 4,77 / 3,30 s | 3,73 / 2,64 s | 4,27 / 2,96 s | **3,72 / 2,66 s** |

La eliminación de WOFF ahorra **84 KiB** en cada directorio de build. Frente a la primera línea base de O1 (3240/2448 KiB), el árbol final mide 472 KiB menos en escritorio y 596 KiB menos en móvil. El directorio de escritorio todavía supera en 72 KiB el resultado de O1: O2 añadió archivos para carga diferida y el trabajo posterior añadió funciones. Revertir esa separación aumentaría los bytes de entrada; queda por comparar el tamaño del instalador real antes de decidir. El PNG de 582,23 kB sigue siendo el recurso individual mayor. La compilación de escritorio incluye `movil.html` por el contrato web existente; no se retiró sin comprobar sus consumidores publicados.

Estas cifras miden archivos de build y duración de compilación, no arranque, RSS ni fluidez. `bun test src`: **289 aprobadas, 0 fallidas**; `bun run check`: **0 errores, 0 avisos**, máximo **950 líneas**; ambos builds correctos. No hubo cambios Rust en O3. Siguen pendientes las mediciones reales de O1/O2: cinco arranques fríos y calientes, RSS con ventanas visibles y minimizadas, cuadros con glass, latencia de primera apertura de vistas diferidas, descendientes Rust tras cerrar paneles, instalador release y APK por ABI. La app no estuvo disponible para una medición interactiva aislada, según QF.
