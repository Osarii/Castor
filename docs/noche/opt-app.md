# Optimización de la capa Tauri de Quimera

Fecha: 27 de noviembre de 2026. Alcance editado: Rust y Cargo de `prototipo/src-tauri` y `prototipo/movil-tauri`, más este informe. No se modificaron `prototipo/src`, `fiber-rs`, el aislamiento, las APIs IPC existentes ni los formatos persistidos. Sin dependencias nuevas, descargas, Node, Playwright ni ejecución de Chromium. Se respetó `CARGO_TARGET_DIR`. El único cambio previo visible era `prototipo/node_modules`, un enlace prestado que se dejó intacto.

## Hallazgo principal: Chrome headless

**MEDIDO, aportado por la persona:** en su Mac de 16 GB, motor debug 76 MB, WebView 108 MB y Chrome headless 816 MB distribuidos en 28 procesos; cuatro raíces con padre 1 y hasta 21 horas. No repetí esa medición ni cerré procesos reales durante esta auditoría.

**DEDUCIDO del código y los argumentos:** las raíces con `--headless=new`, depuración remota y `--proxy-server=http://127.0.0.1:…` corresponden al adaptador de vista previa de `navegador/design-mode/src/browser.rs::launch_scoped`. El navegador Internet usa el mismo adaptador con otro perfil, pero sin ese proxy. Las capturas URL MCP tienen otro lanzador en `prototipo/fiber-rs/src/mcp/captura.rs`: emplean `--screenshot`, `--no-proxy-server` y `capturas-mcp/perfil-*`; no son el lanzador que explica los argumentos medidos.

El adaptador compartido ya crea un grupo Unix. Sin embargo, algunos errores de lanzamiento solo hacen `child.kill()/wait()`, y su destructor solo mata el grupo si la raíz sigue viva después del cierre CDP. Además, Tauri retenía sesiones por proyecto y no tenía limpieza explícita al terminar el bucle de aplicación. Destruir la app no garantiza ejecutar todos los destructores del estado administrado antes de terminar el proceso.

### Cambios aplicados dentro del alcance

- `ManagedBrowser` envuelve el adaptador existente. Cada lanzamiento utiliza un directorio temporal exclusivo `quimera-<UUID>/browser-<UUID>`. Una guarda limpia el grupo también cuando el lanzamiento devuelve error; al cerrar, actúa antes del destructor compartido para conservar la identidad de la raíz. No se desactiva el sandbox ni se cambian políticas de red, permisos o protecciones.
- En Unix, la selección consulta procesos del mismo usuario (`ps -x -ww`). Exige ruta exacta bajo los directorios propios de la app y UUID canónicos. Para raíces, exige PID igual al grupo y argumentos headless/depuración del lanzador. Al recuperar en el arranque exige padre 1; no recoge navegadores de otra instancia viva ni usa búsquedas por nombre como `pkill Chrome`.
- Los helpers huérfanos de los nuevos perfiles marcados también permiten recuperar un grupo cuya raíz ya murió: exigen padre 1, perfil propio, tipo de helper y ejecutable Chrome/Chromium/Brave. Los grupos se deduplican antes de señalarlos. No se matan helpers antiguos sin identidad suficiente.
- La recuperación de huérfanos corre en segundo plano al arrancar. Cerrar la ventana principal y salir de la app limpia los grupos propios y libera las sesiones. Errores de `ps` o `kill` quedan registrados. No se borran perfiles antiguos indiscriminadamente.
- Una tarea por minuto comprueba inactividad sin bloquear esperando los mutex ocupados. A los 15 minutos sin actividad se cierra el navegador; los sondeos `poll` no renuevan ese plazo. No se caduca una operación de diseño en curso ni una misión de IA activa. La caducidad de la vista previa libera sus capturas en memoria y conserva su servidor de desarrollo y el estado de la misión.
- Internet ya enviaba `close` al destruir su componente; ahora ese cierre usa la guarda de grupo. Tras caducar, `poll` devuelve `null` y una nueva navegación puede abrir otra sesión. También se libera la sesión anterior antes de intentar lanzar su reemplazo.
- Design Mode admite `close` para cerrar solo la vista previa, conservando misión y servidor. **Falta conectarlo desde el desmontaje del panel:** el frontend actual solo elimina temporizadores y listeners; no envía un cierre. No se editó porque está expresamente fuera del alcance. Sin esa conexión, el panel cerrado queda cubierto por la caducidad, no por cierre inmediato.

### Límites de la corrección

No se ejecutó Chrome para probar cierre, crash, RSS, recuperación real o comportamiento visual. Las pruebas cubren el selector con rutas que contienen espacios, perfiles normales de Chrome, UUID inválidos, prefijos parecidos, padres ajenos, grupos ajenos y helpers marcados. La prueba de sesiones verifica que comparten capturas y que cerrar la vista previa conserva servidor/misión.

La limpieza adicional de procesos está implementada para Unix. Windows conserva el mecanismo existente `Browser::drop/taskkill`; faltan Job Objects y recuperación fiable tras crash en el motor compartido. Un error de validación de URL o de selección no destruye una sesión válida. Los errores de operaciones CDP no se distinguen de errores recuperables mediante mensajes de texto: la caducidad y el cierre siguen siendo la protección, y falta un error tipado/finalizador completo en el adaptador compartido.

**Comportamiento de la caducidad:** se descartan pestañas y capturas temporales, nunca anotaciones o capturas guardadas. Design Mode requiere volver a abrir el proyecto para relanzar CDP después de caducar; no se sustituye silenciosamente por el motor estático. La reanudación automática y la conservación de formularios/historial necesitan cooperación del frontend y del adaptador. Tampoco se puede garantizar recuperación si `ps/kill` están restringidos, el perfil no coincide o el helper no conserva una identidad verificable; se prefiere dejar ese proceso a arriesgar el Chrome normal.

## Memoria, comandos, sondeos y Cargo

- Las capturas de `Session` usan `Arc<Snapshot>`: clonar una sesión para cada comando/sondeo deja de copiar su PNG base64, árbol y captura pendiente. La inspección usa copia al modificar y suelta primero las referencias temporales; guardar una captura mantiene la copia necesaria para la API del almacén. **Ahorro deducido:** evita una copia del tamaño de cada snapshot por sesión temporal concurrente; no es una cifra de RSS medida.
- Consumo deserializa evidencias y recibos mediante `BufReader` y recorre JSONL por líneas. Ya no retiene el archivo completo además de las estructuras resultantes. Libera stdout pendiente en cada evento `fin`, incluso sin recibo asociado, y evita crear otra cadena grande al añadir cada fragmento. Se mantienen la asociación de recibos, los datos antiguos y el rechazo de enlaces en las evidencias. **Ahorro deducido:** elimina buffers completos de evidencias/logs; todavía necesita la salida de la invocación que está reconstruyendo.
- El canal de lectura de límites Codex pasa de cola ilimitada a `sync_channel(1)`: contrapresión en vez de acumular eventos si el productor adelanta al consumidor. La longitud de una línea individual sigue sin estar limitada.
- Pasaron a `async` con `spawn_blocking`: `estado_git`, exportación PNG, secretos, selección/eliminación e inicio de sesión de cuentas de agentes/Codex, inicio de sesión de Antigravity y lectura de evidencias/corridas Fiber. Los nombres, parámetros, respuestas y comprobación de propietario se conservan. La lectura de evidencia suelta el mutex del runner antes de acceder al disco. No se accedió a llaveros ni se inició sesión real durante las verificaciones.
- Se conservaron los sondeos existentes de dispositivos, progreso, cuotas y puente de depuración. La nueva supervisión es una sola comprobación por minuto, sin exploraciones de procesos mientras no haya que recuperar/cerrar. No se añadieron cachés de respuestas que pudieran ocultar cambios reales.
- Escritorio ya tenía `lto="thin"`, `opt-level="s"`, `strip=true`, `panic="abort"`. Se explicita `codegen-units=16`, equivalente al valor por defecto de release; no se atribuye un ahorro inexistente a esa línea ni se fuerza LTO completo/una unidad, que el proyecto había descartado por coste de compilación.
- Móvil adopta el mismo perfil release. No se midieron tamaño final, consumo ni rendimiento de esos binarios. Dev conserva símbolos completos y las opciones actuales: bajar `debug` sacrificaría inspección de variables; subir optimización alargaría compilación y alteraría la depuración. No se aplicaron cambios de dev sin evidencia de mejora.

## Borrado y duplicación

No se borraron comandos, funciones, módulos, documentación ni pruebas por aparente falta de referencias. Se buscaron nombres en todo el repositorio, incluidos frontend, móvil, configuración, scripts y pruebas. Los comandos Tauri son referencias por cadena: por ejemplo `estado_git`, `export_design_capture`, cuentas y evidencias tienen consumidores reales. El warning `entorno_base_windows` no prueba código muerto: tiene llamadas en `fiber-rs/src/isolation/windows.rs` y pruebas; además está fuera del alcance.

Se quitó únicamente la comprobación repetida de firma PNG en el comando de exportación: `capture_export::write_png`, ya compartido y probado, valida firma y límite antes de crear el archivo, rechaza sobrescritura y elimina escrituras incompletas. La decodificación base64 y su límite previo permanecen. La gestión repetida de cancelación/liberación de vista previa queda en `Session::close_preview`; la guarda de procesos es compartida por diseño e Internet. No se creó una abstracción para los builders de escritorio y Android, que tienen plugins y responsabilidades diferentes.

## Líneas antes y después

Conteo físico respecto a `HEAD`, incluyendo pruebas y `build.rs`, excluyendo artefactos `target/gen`. El crecimiento es explícito: seguridad del ciclo de vida y sus pruebas, no una supuesta reducción de código.

| Archivo o conjunto | Antes | Después |
| --- | ---: | ---: |
| Rust de src-tauri, total | 4659 | 5160 |
| Rust de movil-tauri, total | 14 | 14 |
| browser_lifecycle.rs | 0 | 253 |
| design.rs | 606 | 762 |
| internet.rs | 79 | 110 |
| lib.rs de escritorio | 138 | 174 |
| consumo.rs | 196 | 200 |
| cuentas_codex.rs | 406 | 416 |
| fiber.rs de src-tauri | 371 | 378 |
| git_resumen.rs | 47 | 49 |
| secretos.rs | 15 | 17 |
| limites_codex.rs | 109 | 109 |
| Cargo.toml de escritorio | 49 | 50 |
| Cargo.toml de móvil | 17 | 24 |

Ningún archivo Rust del alcance supera 950 líneas; el mayor es `design.rs`, con 762. No hay una medición posterior de memoria ni un benchmark que permita atribuir los 816 MB completos al ahorro de este parche.

## Verificación

- `cargo check --offline` en src-tauri: pasa; un warning existente en `fiber-rs` sobre la función Windows descrita arriba.
- `cargo test --offline` en src-tauri: **55 pasan y una falla por el sandbox**. `castor::transporte::pruebas::devuelve_una_redireccion_sin_seguirla` falla en `src/castor/transporte.rs:122` al hacer `TcpListener::bind("127.0.0.1:0")`: `PermissionDenied / Operation not permitted`. No se cambió ni se ignoró esa prueba en el código.
- Ejecución adicional con `-- --skip castor::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`: 55 pasan, una filtrada. Es diagnóstico; **no equivale a la suite completa en verde**.
- `cargo test --offline` en movil-tauri: pasa en el host macOS, sin pruebas propias. No valida un APK ni un dispositivo Android.
- `bun test src` en prototipo: **300 pasan, cero fallan**, en 65 archivos.
- `bun run check` en prototipo: el control de 316 archivos y máximo de 950 líneas pasa; Svelte Check falla al preprocesar porque Vite intenta escribir `node_modules/.vite-temp/...` a través del enlace hacia `Quimera_noche/final/prototipo/node_modules`, fuera de los permisos de esta copia. Resultado: 130 errores de preprocesado `EPERM`, no una validación de tipos completada. No se alteró ese enlace ni se escribió en la otra copia.
- `git diff --check`: pasa. No se hizo add, commit, push, merge, stash ni cambio de rama.

## Pendiente o dudoso, por valor

1. **Conectar cierre y reanudación de Design Mode en frontend.** En `DesignMode.svelte`, el cleanup de `onMount` debe enviar el `close` de la vista previa correcta; coordinarlo con aperturas en vuelo para que un desmontaje viejo no cierre una sesión recién abierta. Al reactivar después de caducar, invocar `open` y navegar otra vez. El cierre Rust conserva misión y servidor. Fuera del alcance autorizado.
2. **Terminar el propietario de procesos en `navegador/design-mode`.** Poner la guarda del grupo junto a `Child` desde el instante de spawn, también en todos los `?`, cerrar descendientes aunque ya no viva la raíz, ofrecer cierre explícito y error fatal tipado, y añadir Job Objects en Windows. La capa Tauri mitiga el problema con perfiles verificados, pero no sustituye esa corrección compartida. Los helpers antiguos sin marca suficiente se dejan intactos por seguridad.
3. **Capturas MCP en `fiber-rs/src/mcp/captura.rs`.** Falta grupo propio y guarda RAII para timeout/error/éxito, y recuperación segura por `capturas-mcp/perfil-*`. `try_wait()?` puede abandonar un hijo, y matar solo la raíz puede dejar descendientes. Hay además dos lecturas completas del PNG. Descrito sin editar `fiber-rs` ni `isolation/macos.rs`.
4. **Validación real en Mac y matrices Windows/Android.** Repetir las suites con permiso para puertos locales y temporales locales de Vite; después comprobar cierre de panel, fallo de lanzamiento, salida, inactividad y reinicio mediante árbol de procesos/RSS. No lanzar Chrome normal ni usar su perfil como fixture. Medir release antes de prometer tamaño o latencia.
5. **Memoria restante.** `DesignState` conserva metadatos y resultados de agentes por proyecto; las sesiones estáticas tampoco tienen caducidad. Eliminar esas entradas sin coordinación puede perder reanudación o cancelar trabajo. El runner y su historial están en `fiber-rs`; `corridas_fiber` todavía devuelve toda la evidencia persistida porque paginarla cambiaría su API. La reconstrucción de consumo aún retiene stdout de una invocación: un parser incremental en `provider_usage` permitiría eliminarlo sin perder contabilidad. Los sets globales de planes/objetivos eliminan claves al terminar o fallar el lanzamiento; no se demostró crecimiento permanente salvo posibles pánicos.
6. **Bloqueos y sondeos restantes.** ZIP de plantillas, validación de adjuntos, pequeñas lecturas de ajustes y progreso todavía tienen caminos síncronos. Medir frecuencia/tamaño antes de cambiar sus contratos o añadir pools/cachés. Acotar líneas individuales de salida de CLI con un error explícito requeriría definir un límite de protocolo; no se truncó información silenciosamente.

### Opciones futuras sin Chromium, sin imponerlas

Ya existe `lodge-static` para páginas que no necesitan JavaScript. Para nuevas funciones, valorar captura de la WebView del sistema (WKWebView en macOS, WebView2 en Windows y WebView/PixelCopy en Android) o captura nativa de ventana donde basten píxeles. Antes de elegir, comprobar que mantienen aislamiento de IPC, políticas de red y capacidades requeridas de inspección/interacción: una captura nativa no reemplaza CDP por sí sola. No se añadieron dependencias ni se sustituyó el motor de ninguna función existente.
