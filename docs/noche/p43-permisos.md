# p43: ejecución con libertad y bloqueo privado de mejor esfuerzo

Continúa [p42](p42-permisos.md). Se retiró `comprobar_ejecucion` de continuar, aprobar y de ambos despachos. Los modos nuevos ya llegan al ejecutor, sin el bloqueo global anterior.

## Política e interfaz

- Completo es el predeterminado **al crear** cuando no hay elección, tanto en Fiber como en la preferencia local ausente. No exige confirmar su entrada. El botón Continuar tampoco abre el diálogo de autorización en Completo; sigue siendo una acción explícita de la persona. No se inicia trabajo al arrancar la aplicación.
- Medio conserva una autorización al iniciar el objetivo y tres reparaciones por intento. Completo conserva diez reparaciones y 96 llamadas por intento; Medio, 32 llamadas. Se mantienen los topes totales, pausas por fallo, estancamiento y recuperación.
- Estricto conserva archivos exactos, aprobación por fase, cero reparaciones y tres llamadas por intento. No se le agrega internet.
- Un valor desconocido sigue siendo Medio. Una tarea guardada sin modo sigue siendo heredada, sin migrar su alcance, límites ni aprobaciones. Las tareas guardadas con modo tampoco se reescriben al leerlas.
- Cambiar una tarea existente sigue siendo explícito, en pausa y sin entregas/checkpoints; revoca aprobaciones. Las pruebas de aceptación protegidas siguen exigiendo Estricto.
- Selectores, resumen de Fases y detalle persistente explican el modo, los bloqueos y las excepciones de proveedor. La interfaz advierte que la lista no es infalible y que la sesión propia sigue accesible.

## Protección efectiva por proveedor

| Proveedor/plataforma | Completo y Medio |
| --- | --- |
| Claude en macOS | Seatbelt externo con lista de bloqueo. El implementador usa la opción real `bypassPermissions`, sin la prohibición anterior de Bash, dentro del sandbox. Puede usar internet, comandos e instalar dependencias del proyecto. Supervisor y auditor conservan sus restricciones de herramientas y no reciben escritura del proyecto. |
| Codex | Conserva `workspace-write` para implementar y `read-only` para revisar, con su sandbox nativo en macOS. No se activa full access ni se amplía su red. No se atribuye a ese sandbox la lista privada de Claude. |
| Antigravity | Conserva `accept-edits`, los comandos permitidos existentes y su aislamiento anterior; no se habilitan comandos arbitrarios. No se afirma una protección privada equivalente sin verificar sus herramientas y autenticación. |
| Otras plataformas | Conservan las capacidades anteriores del proveedor, sin atribuirles el perfil privado de macOS. |

El modo viaja en `TurnoOperador` desde la reserva del intento, compartida por despacho serial y concurrente; no procede del JSON de un manifiesto. `con_turno` envuelve el aislamiento únicamente en los modos amplios. Los procesos Claude, el redactor, la preparación aprobada y las pruebas pasan por el mismo adaptador. La preparación y las pruebas conservan su política de red original. Las solicitudes Codex y Antigravity conservan sus opciones de aislamiento y herramientas.

## Qué deniega Seatbelt

El perfil parte del confinamiento de escritura existente. Solo autoriza escritura en las rutas necesarias del proyecto —según el rol—, la sesión seleccionada de Claude y un temporal único que se elimina al terminar la invocación. Las cachés de herramientas se dirigen a ese temporal; no se autoriza escribir en todas las cachés del usuario ni en todo su directorio Darwin.

Se deniega lectura y escritura de SSH, GnuPG, AWS, sesión de `gh`, credenciales/configuración Git, `.netrc`, llaveros, correo, mensajes y perfiles habituales de navegadores. El resto del hogar queda cerrado salvo el proyecto, la sesión propia y las rutas de ejecución necesarias (Bun, Rust, Claude y gestores de runtimes). Hay denegaciones expresas para Codex, Gemini/Antigravity y datos de Quimera. También se consideran los directorios de datos configurados mediante `ORCHESTOR_DATA_DIR` y `CASTOR_DATA_DIR`.

Las reglas globales deniegan `.env` y sus variantes habituales, extensiones de llaves y certificados, nombres habituales de llaves SSH y `.git/config`, incluso dentro del proyecto. Se bloquean `/usr/bin/security`, el acceso al llavero por archivo y los servicios `securityd`/`secd` por Mach.

El entorno macOS ya se construía con `env_clear`. Los modos amplios además filtran los overrides, incluidos préstamos de secretos del implementador y de pruebas: no heredan tokens ni `SSH_AUTH_SOCK`. En el perfil privado se desactiva la configuración global/sistema de Git, su helper de credenciales y las preguntas de autenticación. No se cambia la variable `CARGO_TARGET_DIR` del entorno de trabajo de esta tanda.

## Límites y decisiones nocturnas

Es un bloqueo por rutas, no un detector de secretos. Archivos con nombres no previstos, copias, enlaces duros y datos sensibles dentro del proyecto o de las rutas permitidas pueden seguir siendo accesibles. Con internet, un proceso puede enviar lo que consiga leer; no se promete impedir toda publicación. La sesión propia de Claude queda accesible al proceso y sus hijos. No se aísla la autenticación del proveedor en un proceso intermediario nuevo.

Claude no puede usar el llavero en estos modos aunque el ajuste previo lo permita. Necesita una sesión propia por archivo; el error de autenticación explica esa condición y la alternativa Estricto. **No se verificó una sesión real de Claude ni se inició sesión durante esta tanda.** No se garantiza que todas las versiones del CLI puedan trabajar sin el llavero o sin otros archivos auxiliares. Las rutas de runtime son deliberadamente acotadas; una instalación en otro lugar puede necesitar ajustar la lista. Las cachés temporales evitan acceso a datos ajenos, a cambio de no reutilizar descargas entre invocaciones.

No se elevan Codex ni Antigravity a libertad general ante esas dudas. Su excepción se informa en pantalla. No se agrega un bypass cuando Seatbelt falla: el comando no puede ejecutarse fuera del sandbox.

No hay dependencias nuevas, recorridos del proyecto al arrancar ni nuevos temporizadores. No se midieron arranque, memoria, tamaño binario o fluidez en hardware. Android no contiene estos flujos de agentes; no se le atribuye aislamiento de escritorio.

## Verificación

La prueba nativa crea únicamente archivos desechables: comprueba lectura/escritura del proyecto y temporal, denegación de secretos y de otras sesiones, y un enlace a SSH. No lee credenciales reales.

- `bun test src`: 563 pasan, cero fallos.
- `bun run check`: cero errores y advertencias; ningún archivo de interfaz supera 950 líneas. Rust modificado también cumple el límite (el mayor, `proveedor_real.rs`, tiene 929 líneas).
- Fiber, `cargo test --offline`: 281 pasan, 12 fallan, dos ignoradas preexistentes. Son los once fallos de entorno documentados en p42 más la nueva prueba real de bloqueo. API/MCP/canario no pueden abrir listeners; Seatbelt devuelve `sandbox_apply: Operation not permitted`. No se ocultaron ni marcaron como ignorados esos fallos.
- Las nueve suites de integración de Fiber, ejecutadas explícitamente porque el fallo de biblioteca detiene la orden general: 71 pasan, cero fallos.
- `cargo test --offline permisos`: 14 pasan, incluyendo política, fallback, persistencia, temporales y la nueva transmisión del modo en despacho serial y concurrente. La comprobación estructural del perfil pasa; **la denegación real sigue pendiente de verificar en macOS fuera del sandbox de esta sesión**.
- Tauri, `cargo test --offline`: 102 pasan y dos fallan al abrir listeners locales (`auth_github::tests::cancelacion_y_plazo_liberan_listener` y `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`), como en p42.
- `git diff --check`: sin errores.

No se verificaron sesiones reales de proveedores, instalación de dependencias bajo el perfil nuevo, interfaz nativa renderizada, Android, Windows ni rendimiento en hardware. No se instalaron ni descargaron dependencias, no se corrió Playwright y no se tocaron servicios reales ni credenciales del equipo. Queda pendiente ejecutar el test nativo y una tarea real con autenticación propia por archivo en un macOS que permita aplicar Seatbelt.
