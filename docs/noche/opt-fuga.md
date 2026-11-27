# Cierre de navegadores de Quimera

27 de noviembre de 2026. Continuación de `opt-app.md`. Sin dependencias nuevas, Chrome, Node, Playwright, descargas, servicios reales ni cambios en `fiber-rs/src/isolation` o las políticas de red.

## Hecho

- Diseño libera su vista al desmontarse, cambiar de proyecto o permanecer oculto/minimizado 15 minutos. Cada apertura tiene un `preview_id`, independiente de la generación de navegación. Rust solo acepta el cierre de ese propietario. El transporte ordena apertura, navegación y cierre; una apertura tardía de un componente desmontado también se libera. Las respuestas viejas no actualizan el panel nuevo.
- Al restaurar la ventana se vuelve a abrir la vista y, si caducó, se navega a su última URL. Una restauración breve conserva la selección y la vista existente. La caducidad suelta la captura del panel. El cierre conserva misión y servidor; la reapertura devuelve también sus estados. Un error al consultar esos estados ya no puede descartar la sesión conservada.
- `navegador/process_group.rs` contiene la guarda compartida por el adaptador y MCP, incorporada como módulo sin dependencias. El grupo se establece en el propio spawn. Todos los errores posteriores y el destructor pasan por la guarda, también timeout, preparación CDP y configuración.
- En macOS/Linux (incluidos iOS/Android), `waitid(WNOWAIT)` observa la salida sin recolectar la raíz. Así su PID permanece reservado hasta señalar el grupo, incluso si la raíz ya murió. Solo después se hace `wait`. No se conservan números de PID después del cierre. Se comprueba además que otro grupo falso sigue vivo.
- MCP usa la misma guarda en éxito, error y timeout, y elimina su perfil temporal mediante RAII después de cerrar los procesos.
- Se eliminó el barrido `ps` de `browser_lifecycle.rs` y sus llamadas de arranque/salida: las rutas y argumentos no evitan una carrera entre inspección y señal, ni prueban propiedad de un proceso. Ahora solo se señalan grupos de hijos creados y todavía poseídos por Quimera. Cerrar la aplicación sigue liberando Diseño e Internet explícitamente.

## Verificación

| Comprobación | Resultado |
| --- | --- |
| `bun test src`, en `prototipo` | 307 pasan, cero fallos |
| `bun run check`, en `prototipo` | Cero errores y advertencias; máximo 950 líneas |
| `cargo test --offline -p castor-design-mode`, en `navegador` | Unidades: 7 pasan, 5 ignoradas. Integraciones ejecutadas: 14 pasan, una falla por `TcpListener::bind`, una ignorada |
| `cargo test --offline`, en `prototipo/src-tauri` | 54 pasan; una falla por `TcpListener::bind` en `castor::transporte` |
| `cargo test --offline`, en `prototipo/fiber-rs` | Biblioteca: 259 pasan, 11 fallan, 2 ignoradas; se detiene antes del resto de las integraciones |
| Pruebas Rust específicas | Diseño `--lib`: 7 pasan; sesión Tauri: una pasa; captura MCP/guarda: dos pasan |
| `git diff --check` | Pasa |

Las 11 fallas de Fiber corresponden a puertos locales (`api`, puente MCP y canario del proveedor) o a `sandbox-exec` denegado (siete de aislamiento y una de preparación). El entorno devuelve `Operation not permitted`. No se ignoraron pruebas en el código ni se alteraron las protecciones para hacerlas pasar.

Para Svelte se usó temporalmente un directorio local de enlaces a las dependencias ya instaladas, permitiendo escribir únicamente `.vite-temp` dentro de esta copia. Después se restauró el enlace `node_modules` original. Sin ese ajuste temporal, Vite intenta escribir fuera de la carpeta autorizada y falla con `EPERM`.

Las pruebas nuevas usan `/bin/sh` y `sleep`, nunca un navegador: raíz viva/terminada, descendientes con pipe heredado, grupo ajeno, cierre repetido, captura completada, fallo y timeout. Las pruebas Bun cubren desmontaje durante apertura, cambio de proyecto, cierre tardío con el transporte real y errores de apertura/metadatos.

## Pendiente y sin verificar

No se ejecutó ningún Chrome/Brave: faltan comprobación visual de minimizar/restaurar, árbol real de procesos, CDP, RSS, arranque y tamaño release. Tampoco se validaron Windows ni Android/iOS en dispositivos.

La guarda cubre descendientes que permanecen en el grupo Unix. Windows conserva `taskkill`; faltan Job Objects para descendientes separados. Un cierre forzado de Quimera que impida ejecutar destructores puede dejar procesos: se retiró deliberadamente la recuperación heurística de huérfanos para no arriesgar el navegador personal ni un PID reutilizado. Recuperarlos con garantías requeriría propiedad mantenida por el sistema operativo o un supervisor; no se añadió un proceso residente ni una búsqueda por nombres. No se tocaron procesos huérfanos reales de ejecuciones anteriores.

## Ajuste posterior

Se restauró la recuperación al arrancar (solo procesos con padre 1 y perfil dentro de la carpeta propia de la app): sin ella un cierre forzado dejaba Chrome vivos. La carrera teórica entre leer `ps` y señalar el PID se acepta por ser de milisegundos.
