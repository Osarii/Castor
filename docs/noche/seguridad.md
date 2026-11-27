# S1 · Auditoría de seguridad de Quimera

## S2 · Estado de correcciones (2026-11-27)

El texto S1 que sigue conserva la evidencia original; las referencias de línea describen el código anterior a S2. No se ejecutó ninguna migración ni se accedió a servicios reales.

| Hallazgo | Estado S2 |
| --- | --- |
| S1-01, lectura del anfitrión en macOS | **Mitigado en código, pendiente de prueba real.** El perfil ahora niega `file-read*` y abre rutas declaradas de lectura/escritura, binario resuelto y directorios del sistema. Claude y Antigravity conservan red cuando la solicitud la autoriza, porque la necesitan para el proveedor; un agente aún puede transmitir datos del proyecto. Falta validar Seatbelt y compatibilidad de los CLI en un Mac sin sandbox externo. |
| S1-02, entorno heredado en Windows | **Corregido en código, pendiente de prueba en Windows.** El bloque del hijo se arma con variables de sistema permitidas y `solicitud.env`; no copia todo el entorno padre. La prueba con variable marcador pasó en macOS sobre el constructor compartido. |
| RLS de bitácora global | **Mitigación SQL escrita, sin aplicar.** `prototipo/supabase/cambios-13.sql` retira la política FDE global y revoca lectura a `anon` y `authenticated`. `pruebas-seguridad.sql` comprueba ambos privilegios y la ausencia de la política en una base desechable. Privilegios efectivos y estado desplegado siguen sin verificar. |
| Navegador de Internet, LAN y loopback | **Pendiente de decisión y validación.** No se cambió el navegador. |
| Intercepción, redirecciones, esquemas y pestañas | **Pendiente de validación.** No se probó navegación ni popup. |
| Descargas | **Pendiente de validación y política de producto.** |
| Motor del navegador | **Pendiente de decisión de arquitectura.** El uso previo de Chromium sigue señalado; S2 no agregó dependencias ni lo ejecutó. |
| CSP y capacidades Tauri | **Pendiente de validación del paquete final.** |
| `ui_bridge` | **Pendiente de validación local de permisos y protocolo.** |
| MCP y rutas | **Pendiente de validación con rutas ficticias.** |
| Otros modos de sandbox | **Pendiente de validación por proveedor y Windows.** |
| Actualizador de escritorio | **Pendiente de validación de artefacto firmado.** |
| Actualizador Android | **Pendiente de validación de firma y publicación.** |
| RLS restante y ciclo de vida | **Pendiente de pruebas en base desechable y decisión de retención.** |

Verificación S2: `bun test src`: **268 aprobadas**; `bun run check`: **0 errores, 0 advertencias**. `cargo test --offline` en `fiber-rs` compiló: **250 aprobadas, 11 fallidas, 2 ignoradas**. Las fallidas requieren `sandbox-exec` o sockets locales, prohibidos por este entorno (`Operation not permitted`); incluyen pruebas preexistentes. Las dos pruebas nuevas de regresión pasaron al ejecutarlas individualmente. No se pudo ejecutar la política Seatbelt, probar Windows ni correr SQL. Duda abierta: confirmar las rutas de bibliotecas y configuración que necesitan los CLI reales antes de distribuir el perfil de lectura más estricto.

Fecha: 2026-11-27. Referencia: `5cd2763`, árbol de trabajo limpio al comenzar. Revisión defensiva del código fuente, sin conexiones a servicios reales, navegador, emulador ni migraciones. Se leyó `security-audit/SKILL.md` y las guías de escritorio/IPC, cliente, protocolo/autenticación, IA/LLM, aislamiento de datos y cadena de suministro. No se usaron subagentes por instrucción expresa. Los hallazgos siguientes son **confirmaciones del comportamiento definido por el código**; la explotación y el estado desplegado no se probaron.

## Hallazgos confirmados

### S1-01 · El sandbox de agentes en macOS permite leer fuera del proyecto y usar la red — alta

**Límite cruzado.** Un agente que procesa texto o código no confiable del proyecto se lanza en modo `ContenedorEstricto`, pero obtiene lectura de los archivos accesibles al usuario anfitrión y salida de red. Puede leer datos privados ajenos al repositorio y enviarlos fuera del equipo. El resultado depende de que el agente ejecute una instrucción maliciosa; la barrera del sistema operativo no impide esa acción.

**Evidencia.** `prototipo/fiber-rs/src/isolation/macos.rs:20-43` crea el perfil con `(allow default)` y solo deniega `file-write*`; nunca deniega `file-read*`. La red se deniega únicamente si `permitir_red` es falso. `prototipo/fiber-rs/src/agents.rs:140-173` construye la solicitud de Claude con lectura declarada del worktree, `permitir_red: true` y `ContenedorEstricto`. El ejecutor usa `sandbox-exec` para ese modo (`isolation/macos.rs:126-145`). La lista `lectura_rx` no se usa para restringir lecturas en el perfil. El mismo perfil se aplica a otros agentes que no usan `NativoDelAgente`.

**Arreglo.** Partir de `deny default` o, como mínimo, `deny file-read*` y abrir lecturas por rutas canónicas explícitas: binarios y bibliotecas necesarios, worktree y carpetas de configuración del proveedor. Separar acceso a credenciales y red por modo, con una prueba local de dos rutas ficticias (dentro/fuera del ámbito) y un destino de red ficticio. Revisar compatibilidad del CLI antes de imponer la política.

### S1-02 · El proceso aislado de Windows hereda secretos del proceso anfitrión — media

**Límite cruzado.** Un agente en AppContainer o con token restringido recibe variables de entorno del proceso Quimera que no forman parte de la solicitud autorizada. Si el anfitrión tiene una clave de servicio u otro secreto en su entorno, el agente puede leerlo directamente, aunque no tenga permiso de archivo.

**Evidencia.** `prototipo/fiber-rs/src/mcp/ejecutor_real.rs:37-44` copia `std::env::vars()` para configurar el ejecutor. `prototipo/fiber-rs/src/isolation/windows.rs:98-108` vuelve a copiar **todas** las variables del entorno padre y luego aplica `solicitud.env`; `windows.rs:321-327,360` pasa ese bloque a ambas rutas de creación de procesos. En macOS sí se usa `env_clear()` (`isolation/macos.rs:137-144`), lo que confirma la diferencia de política. No se afirma que una clave concreta esté presente en una instalación determinada.

**Arreglo.** Construir el bloque Windows desde un mapa vacío con una lista mínima de variables de sistema y `solicitud.env` validado; no copiar el entorno padre. Añadir prueba con una variable marcador del anfitrión y verificar que no llega al proceso hijo.

## Pendiente de validación o decisión

| Área | Evidencia y riesgo concreto | Validación segura / decisión |
| --- | --- | --- |
| RLS de bitácora global | `prototipo/supabase/cambios-11-iso.sql:8-35` define `SELECT` para cualquier FDE sin predicado por actor o trabajo; los triggers guardan identificadores y nombres de dispositivos (`130-142,239-259`). Si la migración está aplicada y `authenticated` tiene privilegio SQL `SELECT`, un FDE leería eventos de otros clientes. El repositorio no muestra los privilegios efectivos ni el estado de migración, así que **no se asigna severidad todavía**. | Consultar únicamente configuración y privilegios de una base desechable con dos FDE ficticios. Si se confirma, limitar la política por relación con el actor/trabajo o reservar la lectura global a un rol administrativo. |
| Navegador de Internet, red local y loopback | `prototipo/src-tauri/src/internet.rs:37-54` llama a `Browser::launch_internet`; `navegador/design-mode/src/browser.rs:72-81,152-157` admite cualquier host HTTP(S) y omite el proxy restrictivo. Una página remota puede intentar alcanzar servicios LAN/loopback según las políticas del navegador y de cada servicio. | Definir si el producto pretende permitir red privada desde Internet. Si no, bloquear IP y DNS privados, loopback y redirecciones en el último punto de solicitud, incluidas subpáginas y subrecursos. Verificar solo con servidores locales ficticios aislados. |
| Intercepción, redirecciones, esquemas y pestañas | `browser.rs:271-283,300-319,450-475` instala `Fetch.enable` por pestaña al conectarla; `new_tab` lo hace antes de navegar (`326-337`). Las pestañas o marcos creados por contenido remoto y las redirecciones necesitan verificación de cobertura. `data:`/`blob:` se permiten explícitamente; `file:` y `javascript:` se rechazan en la barra (`52-81`), pero falta comprobar navegación iniciada por la página. | Ensayo local con redirección y popup ficticios; comprobar cada solicitud y marco. Aplicar política también a targets nuevos antes de cargar contenido. |
| Descargas | No se encontró una política `Browser.setDownloadBehavior` ni un destino/control de descargas en `navegador/design-mode/src/browser.rs`. La exportación PNG de Design Mode sí escribe en Downloads con nombre generado (`prototipo/src-tauri/src/design.rs:589-605`). | Comprobar en un perfil de prueba dónde guarda el motor las descargas y si pide confirmación; fijar ruta y nombre seguros, límites y consentimiento según la decisión de producto. |
| Motor del navegador | `navegador/design-mode/src/browser.rs:83-117,146-183` busca y lanza Chromium/Chrome/Edge. Esto contradice la regla del proyecto de no depender de Chromium y afecta tamaño, memoria y arranque. | Resolver como decisión de arquitectura y optimización en una tarea separada; esta auditoría no cambia código. |
| CSP y capacidades Tauri | Ambas apps fijan `script-src 'self'`, `base-uri 'none'`, `object-src 'none'`; el escritorio expone `updater:default` y `process:allow-restart` a `main` (`prototipo/src-tauri/tauri.conf.json:25-27`, `capabilities/default.json`). No se halló una ruta demostrada desde contenido web remoto a IPC: el navegador inspeccionado corre en proceso separado. | Revisar CSP/capabilities efectivos del paquete final, navegación de `main` y controles de origen para cada comando privilegiado. No presentar amplitud de permisos como vulnerabilidad sin ruta ejecutable. |
| `ui_bridge` | Solo compila en debug y requiere `CASTOR_UI_BRIDGE=1` (`src-tauri/src/lib.rs:20,37-38`, `ui_bridge/mod.rs:12-22`). Usa token aleatorio y comparación constante, escucha en `127.0.0.1`, pero guarda token en `ui-bridge.json` con permisos heredados; la cabecera HTTP se parsea de forma mínima (`ui_bridge/servidor.rs:19-34`). | Verificar ACL del archivo en macOS/Windows y que ningún otro usuario local pueda leerlo; probar con cliente ficticio y sin activar servicios compartidos. No se probó una filtración real. |
| MCP y rutas | MCP es `stdio`, limita mensajes a 256 KiB y falla cerrado para ejecución real salvo dos variables (`fiber-rs/src/mcp/mod.rs:31-45,71-80,99-149`). La creación real verifica repos permitidos por ruta canónica (`451-475`). | Validar quién puede lanzar el proceso, controlar su entorno y sustituir rutas entre validación y uso; probar enlaces simbólicos con archivos ficticios. |
| Otros modos de sandbox | En macOS `NativoDelAgente` confía en el sandbox del CLI (`isolation/macos.rs:129-145`). En Windows se concede ACL a rutas para AppContainer y se revoca al terminar (`isolation/windows.rs:331-367`); la ruta con token restringido conserva acceso del mismo usuario. | Revisar la política efectiva por proveedor, la ACL heredada y los límites de tiempo/cancelación en Windows. No inferir aislamiento de solo el nombre del modo. |
| Actualizador de escritorio | Usa el plugin oficial con `pubkey` y endpoint HTTPS (`src-tauri/tauri.conf.json:52-63`); la UI llama `check()` y `downloadAndInstall()` (`src/lib/servicios/actualizacion.ts:64-90`). | Verificar firma, clave de publicación, canal y artefacto en una versión de prueba local; no se accedió a GitHub ni a releases. |
| Actualizador Android | `src/movil/servicios/actualizaciones.svelte.ts:35-68` valida forma y versión de `movil.json`, pero abre un APK público por URL sin verificar firma o digest en la app; el sistema Android podría rechazar firmas ajenas al instalar. | Verificar permisos de escritura del bucket, firma Android de los APK y la identidad del publicador en un paquete ficticio. Documentar la raíz de confianza; no se consultó Supabase. |
| RLS restante y ciclo de vida | `esquema.sql:76-128` habilita RLS en tablas base; `cambios-08.sql:93-154` limita reportes/adjuntos por FDE; `cambios-10.sql:46-49` restringe RPC de límites al servicio. La función de supresión anonimiza perfil y borra códigos/dispositivos, pero no borra todos los reportes/adjuntos (`cambios-11-iso.sql:341-391`); la purga periódica está definida, sin programación visible (`286-339`). | Comparar migraciones realmente aplicadas y pruebas RLS con dos cuentas ficticias en una base desechable. Definir alcance de borrado y comprobar ejecución del cron sin tocar producción. |

## Verificación y límites

- `bun test src` en `prototipo/`: **268 aprobadas, 0 fallidas**.
- `bun run check` en `prototipo/`: **0 errores, 0 advertencias**; el archivo de código más largo tiene 950 líneas.
- No se tocó Rust ni se ejecutó `cargo test`. No se ejecutaron scripts `.cjs`, Playwright, Chromium, migraciones ni pruebas contra servicios reales.
- La severidad describe el impacto si las configuraciones revisadas se ejecutan como están en el código; la instalación, los permisos desplegados, los controles del sistema operativo y la conducta real del navegador requieren las verificaciones indicadas. No existía una cobertura previa documentada de esta auditoría en `docs/noche/seguridad.md`.
