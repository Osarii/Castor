# Auditoría general de la tanda nocturna

Fecha: 30 de noviembre de 2026. Base: `git diff d9fd04c` contra la carpeta de trabajo. Al empezar no había cambios locales ni un informe anterior en esta ruta. No se modificó código.

Quimera es un escritorio de proyectos y tareas que conecta Svelte con comandos Tauri y el motor Fiber. También comparte servicios de cuenta y correo con Android. Se evaluó el uso de una persona con varias tareas, cuentas y paneles abiertos; las pruebas de concurrencia del historial contemplan dos instancias del mismo origen.

## Alcance y evidencia

- El diff comprende 428 archivos, con 13 073 inserciones y 1960 eliminaciones antes de este informe. Incluye muchos cambios mecánicos de Castor a Quimera.
- Se siguieron los recorridos solicitados, los comandos nuevos, sus argumentos, el registro de `src-tauri/src/lib.rs`, las capabilities y las cargas diferidas. Se revisaron las responsabilidades nuevas de Rust y sus pruebas, los servicios TS y los componentes que los llaman. Se consultó `docs/ARQUITECTURA.md`.
- Se revisaron los cambios de nombre de crates, servicios, módulos y entradas. No se releyó cada implementación heredada del motor, cada SQL ni cada archivo de estilos. No equivale a una auditoría completa histórica de Fiber, Supabase o del motor de diseño.
- Las terminales quedan fuera de los hallazgos: las está reparando otro agente. Se comprobaron sus conexiones visibles únicamente para entender los recorridos de cuenta.
- **Comprobado** significa consecuencia demostrable del código o de una ejecución local descrita. No significa probado en pantalla. **Sospechado** requiere la comprobación indicada antes de tratarlo como defecto confirmado.

### Comprobaciones ejecutadas

| Comprobación | Resultado |
|---|---|
| `bun test src`, desde `prototipo/` | **516 pasan, 0 fallan**, 98 archivos. |
| `bun run check`, desde `prototipo/` | **0 errores y 0 advertencias**. El control revisa 394 archivos; el mayor es `DesignMode.svelte`, 941 líneas. |
| Compilación local con `bun --bun node_modules/vite/bin/vite.js build --outDir /private/tmp/quimera-audit2-dist` | **Pasa**: 4224 módulos transformados. Se generan las entradas escritorio, móvil y correo y los chunks de las vistas nuevas. No demuestra montaje ni navegación nativa. |
| `cargo test --offline`, desde `prototipo/src-tauri/` | **Bloqueado por el entorno**, salida 101: `Operation not permitted (os error 1) at path "/Users/osariii/Documents/Quimera_noche/target-usoyXijdg"`. Cargo intenta crear un temporal junto al target permitido. No se cambió `CARGO_TARGET_DIR`. No hay resultado verde de Rust en esta auditoría. |
| Búsqueda de llamadas literales `invoke` de producción contra el registro nativo | Ningún nombre ausente encontrado. Se contrastaron además los servicios con nombres dinámicos de cuentas y objetivos. La búsqueda literal por sí sola no verifica argumentos ni permisos. |
| Recuento adicional de Rust en `src-tauri/src` y `fiber-rs/src` | Ningún archivo supera 950 líneas. |
| Reproducción de escrituras de versiones de notas con bun y almacén en memoria | Confirmada la pérdida de la primera revisión cuando dos lectores guardan desde el mismo historial inicial. No toca notas reales. |

No se ejecutaron Node, Playwright, instalaciones, migraciones, proveedores de IA, login real ni solicitudes a GitHub/Supabase. Tampoco se inició Tauri: su arranque inicia latido y servidor (`src-tauri/src/lib.rs:87`), y se debía evitar actuar sobre servicios reales. No hay evidencia visual, medición de RAM ni prueba en Android, Windows o WebKit.

## Estado por función

Las rutas de esta tabla parten de `prototipo/`. «Funciona según código y pruebas» se limita al tramo descrito; los proveedores externos siguen sin comprobar.

| Función | Recorrido interfaz → comando → backend | Estado y límites |
|---|---|---|
| Chat de tarea | `Proyecto.svelte` → `ChatTarea.svelte` → `VistaChat.svelte` → `servicioChatQuimera.enviar` → `chat_quimera` → `fiber_rs::chat` / autonomía. Guardar usa `objetivos/crear`; continuar lleva a Fases; cancelar usa `objetivos/cancelar`. | **Roto parcialmente**: oculta errores de envío en una tarea, hallazgo 2. La inicialización del borrador, el plazo de importación y el límite de montaje tienen pruebas locales. El nombre renombrado está registrado. |
| Sesiones por cuenta | `Ajustes` → `CuentasCodex` / selectores → `cuentas_codex_*` o `cuentas_agente_*` → almacenes y diagnóstico de proveedores. El acceso de Codex/Claude abre la terminal humana. | **Funciona según código y pruebas en contratos**, con excepción del consumidor panda, hallazgo 1. La sesión de Gravity se presenta como no comprobable; no se confunde con éxito. El acceso real y las terminales no se verificaron. |
| Navegador | Dock/barra → `Navegador.svelte` → cola de `crearNavegador` → `internet_browser` → webviews hijas y `internet_policy`. | **Dudoso en ejecución nativa**. Abrir/navegar/pestañas/historial/layout/cerrar coinciden entre TS y Rust. Hay máximo de 12 vistas, sesión propietaria y cierre al desmontar. Falta verificar superposición y compatibilidad, hallazgo 7. |
| Asistente / panda | `EntradaAsistente` → importación de `Asistente` → `asistente_proveedores` / `asistente_consultar` / `asistente_cancelar` → CLI de Claude → validación Rust → revisión y aplicación en la UI. | **Roto para un caso de cuenta predeterminada**, hallazgo 1; **dudoso** para el CLI real, hallazgo 8. Codex está deshabilitado expresamente y la UI lo explica. `asistente:pensando` se emite y se escucha con el mismo nombre e ID; se elimina el oyente al desmontar. |
| Coordinador | Panda → importación de `Coordinador` → `asistente_consultar` con cuenta y confirmación → `coordinador_borrador` → compilador Fiber → previsualizar/crear/aprobar/pausar por `objetivos`. | **Funciona según código y pruebas con dobles**, salvo la dependencia de Claude de 1 y 8. Guardar crea en pausa, registra mensaje de proyecto y actualiza el estado de tareas. Hay aprobación por fase y presupuesto. Los comandos y argumentos revisados coinciden. |
| Automatizaciones | Registro → panel y aviso global → servicio local con Web Locks y un temporizador → vencimiento pendiente → clic de aprobación → `ejecutarTrabajo` → `objetivos` crear/aprobar/continuar. | **Roto parcialmente en seguimiento**, hallazgo 3. Fechas UTC, almacenamiento, exclusión y ausencia de ejecución sin aprobación tienen pruebas. Sin Web Locks se detiene con error explícito. Ocultar el documento suspende el temporizador; al volver revisa vencimientos. |
| Cuota | Uso de IA / Cuentas / Coordinador → `CuotaCuenta` → `cuota_cuenta`; catálogo por `cuotas_cuentas` → almacén del proveedor y Codex app-server. | **Funciona según código y pruebas de protocolo**, con bloqueo entre cuentas, hallazgo 5, y duda de limpieza, hallazgo 9. Codex consulta al pulsar; Claude/Gravity muestran ausencia de dato verificable. La caché separa rutas y limita a cinco minutos. No se consultó cuota real. |
| Skills | Registro → `Skills.svelte` → servicio fetch → búsqueda pública en GitHub; abrir → `skills_abrir_repositorio` → navegador del sistema. | **Funciona según código y pruebas con dobles**. `api.github.com` está permitido por CSP. Resultados escapados por Svelte, nombres y destino restringidos; no instala ni ejecuta repositorios. Caché acotada, plazo, cancelación y oyentes con limpieza. Red real pendiente. |
| Inspector | Pestaña Código / panel → servicio → `inspector_arbol`, `inspector_contenido`, `inspector_cambios`, `inspector_diff` → módulos de rutas, lectura y Git. | **Funciona según código y pruebas disponibles**, con contenido viejo al cambiar la ruta del mismo proyecto, hallazgo 6. Límite de tamaño, tipo de archivo, secretos y enlaces; diff limitado antes de LCS. Rust no pudo ejecutarse aquí. |
| Correo | Ajustes y Cuenta móvil → estado compartido de correo → `supabase.auth.updateUser/getUser/resend` → página final `correo-confirmado.html`. | **Funciona según código y pruebas con dobles**. No necesita comando Tauri: usa Supabase directamente. Guarda el correo anterior mientras hay cambio pendiente; refresca al volver. La página final no canjea sesiones y limpia URL. SMTP, URLs permitidas y confirmación real **dudosos por falta de prueba externa**. |
| Login | `LoginFdeEscritorio` → estado auth → `iniciarGithub` → preparar listener, comprobar proveedor, OAuth PKCE, abrir navegador, esperar código, intercambiar sesión. | **Dudoso de extremo a extremo**. Los cuatro comandos están registrados, usan el mismo puerto y retorno; hay cancelación, plazo, validación de intento/Host y mensajes acotados. Pruebas TS no recorren el OAuth completo; no se comprobaron configuración remota ni permisos reales del rol. Véase 10. Móvil conserva su flujo separado. |
| Ventanas / barras / dock | Barras y paleta → `escritorio.svelte.ts` / navegación → `VentanaEscritorio` y registro de paneles; acciones locales sin comando nativo. | **Funciona según código y pruebas locales**, pendiente prueba visual de gestos, foco, reflujo y superposiciones nativas. Hay cancelación de animaciones, cuadros y observadores; las vistas se montan después de pintar. No apareció un botón nuevo sin manejador en los recorridos revisados. El contador pierde las ejecuciones del hallazgo 3. |
| Notas, también añadidas en la tanda | Registro → `Notas.svelte` → servicio local y `notasVersiones.ts`. | **Funciona según código y pruebas en una instancia**. Conserva la clave anterior y limita las versiones. Dos escritores pueden perder revisiones, hallazgo 4. Descarga y portapapeles reales pendientes. |

## Hallazgos comprobados, por gravedad

### 1. Alta: panda y coordinador cambian la identidad de la cuenta Claude predeterminada

**Ubicación:** `prototipo/src-tauri/src/asistente/cli.rs:34` y `:41`; contraste con `prototipo/src-tauri/src/cuentas_codex.rs:63` y `:307`.

**Qué pasa:** el asistente fija siempre `CLAUDE_CONFIG_DIR`, incluso para `predeterminada`. El acceso y comprobación de cuentas ya evitan fijarlo para esa cuenta porque cambia la entrada del llavero. La misma sesión puede figurar conectada en Ajustes y aparecer ausente en el panda o en la planificación. La discrepancia de entorno está comprobada; el síntoma depende de la sesión y plataforma reales.

**Reproducir:** en macOS, conectar Claude en su perfil habitual sin `CLAUDE_CONFIG_DIR`; elegir Predeterminada, comprobar en Ajustes y abrir el panda o planificar con esa cuenta. Contrastar los entornos construidos sin leer el llavero. Las fixtures del asistente construyen su propio `Command` y no ejercitan esta selección real.

**Arreglo mínimo:** tras `env_clear`, establecer `CLAUDE_CONFIG_DIR` únicamente para cuentas personalizadas, conservando la identidad de la cuenta resuelta. Probar el entorno de los dos casos con un helper local que no consulte credenciales. No requiere cambiar la terminal.

### 2. Media: el chat de tarea oculta sus propios errores

**Ubicación:** `prototipo/src/lib/modulos/chat/VistaChat.svelte:130`, `:161`, `:197`, `:203` y filtro de mensajes en `:232`.

**Qué pasa:** los mensajes de error de validación, envío y cancelación se agregan sin `objetivoId`. Al abrir una tarea, la lista conserva solo mensajes de esa tarea o su plan. Un envío fallido puede dejar únicamente el mensaje del usuario y ningún error visible. También desaparece la confirmación de cancelación. Es un defecto heredado del recorrido que esta tanda intenta reparar; no lo introduce el nuevo importador.

**Reproducir:** abrir el chat de una tarea y forzar un rechazo local del servicio, por ejemplo Tauri no disponible. El mensaje de error está en el historial del proyecto, pero el filtro lo excluye. Repetir con una validación de alcance fallida.

**Arreglo mínimo:** adjuntar el ID de tarea capturado al iniciar la acción a cada mensaje relacionado. Probar el conjunto que recibe `ListaMensajes` tras un rechazo; las pruebas de carga y compilación no montan este caso.

### 3. Media: las ejecuciones aprobadas de automatizaciones quedan fuera del seguimiento habitual

**Ubicación:** `prototipo/src/lib/modulos/automatizaciones/trabajos.ts:29`; consumidor en `prototipo/src/lib/estado/tareas.svelte.ts:29` y `:35`; botones del historial en `prototipo/src/lib/modulos/automatizaciones/Automatizaciones.svelte:89`.

**Qué pasa:** se crea y puede iniciarse un objetivo nuevo, pero no se registra su vínculo en el chat de ningún proyecto. `tareasVisibles()` construye su lista exclusivamente con esos vínculos. Actualizar objetivos no basta: el dock, el tablero y el panda no ven esa nueva ejecución. El historial conserva el UUID y permite abrirla directamente, por lo que no se pierde el objetivo del motor.

**Reproducir:** aprobar una recurrencia de un objetivo vinculado, actualizar tareas y cerrar su detalle en Automatizaciones. La ejecución aparece en `servicioObjetivos.listar()` y en el historial local, pero no en las tareas del proyecto ni en el contador del dock. Si otra fase exige aprobación, hay que volver al historial.

**Arreglo mínimo:** después de crear, registrar en el proyecto de origen un mensaje con `objetivoId: nueva.id`, usando el mecanismo existente, y refrescar tareas. Vincular antes del despacho para conservar acceso aunque este falle. Si no se puede resolver un proyecto, mostrarlo explícitamente. Agregar una prueba del vínculo, además del doble actual que solo comprueba crear/aprobar.

### 4. Media: dos escritores pueden borrar versiones de notas sin confirmación

**Ubicación:** `prototipo/src/lib/modulos/notas/notasVersiones.ts:24`, `:35` y `:42`.

**Qué pasa:** guardar y eliminar reescriben el historial desde una copia leída al montar. No releen ni detectan que otro escritor lo cambió. La segunda escritura puede eliminar una revisión guardada por la primera o resucitar una eliminada. Afecta dos instancias con el mismo almacenamiento; no se observó pérdida en una sola instancia.

**Reproducir comprobado con bun:** crear un almacén en memoria; leer `a = leerVersiones(almacen)` y `b = leerVersiones(almacen)`; guardar «A» con `a` y después «B» con `b`. El historial final contiene solo «B». Se ejecutó contra las funciones reales, sin tocar almacenamiento del usuario.

**Arreglo mínimo:** releer el historial inmediatamente antes de mutar y rechazar una copia obsoleta con un mensaje de recarga. Para escritores simultáneos, proteger lectura/comprobación/escritura con exclusión del origen, como ya hacen las automatizaciones. Mantener límites, validación y confirmación de eliminación.

### 5. Media: una cuota lenta bloquea las demás cuentas y también sus cachés

**Ubicación:** `prototipo/src-tauri/src/cuotas.rs:69` y `prototipo/src-tauri/src/cuotas/codex.rs:60`.

**Qué pasa:** el mutex global de caché permanece adquirido durante toda la consulta de un proceso Codex, hasta 20 segundos. Otra cuenta, incluso con lectura todavía válida en caché, espera ese proceso. Varias consultas a perfiles lentos se acumulan por orden, ocupando hilos de trabajo. La UI nativa no se bloquea directamente porque se usa `spawn_blocking`.

**Reproducir:** consultar una cuenta A con un CLI local de prueba que no responda y, mientras espera, consultar una B con caché vigente. B no puede leer la caché hasta que A termina. No hace falta contactar al proveedor para esta prueba.

**Arreglo mínimo:** mantener el bloqueo solo para leer/publicar la caché y conservar exclusión por perfil para no duplicar procesos de la misma cuenta. La caché global no debe ser dueña del plazo del proceso. Probar que B responde mientras A espera.

### 6. Media: el inspector conserva contenido del repositorio anterior

**Ubicación:** `prototipo/src/lib/modulos/inspector/Inspector.svelte:12`, `:23` y `:42`; montaje por ID en `prototipo/src/lib/modulos/inspector/PanelInspector.svelte:17` y `prototipo/src/lib/modulos/proyecto/Proyecto.svelte:74`.

**Qué pasa:** el árbol se reinicia cuando cambia `repo`, pero la selección, el texto y la versión de lectura no. Los montajes exteriores usan el ID de proyecto. Si se cambia su carpeta local manteniendo ese ID, puede mostrarse texto de A junto al árbol de B; una lectura pendiente de A todavía puede publicarse después del cambio.

**Reproducir:** abrir un archivo en el inspector y cambiar la carpeta del mismo proyecto sin desmontar el panel. Repetir retrasando la respuesta de la lectura anterior. El cambio de `repo` no llama a `limpiar()` ni invalida `versionLectura`.

**Arreglo mínimo:** reiniciar el inspector por la combinación ID/ruta en ambos puntos de montaje, o limpiar e invalidar lecturas al cambiar `repo` dentro del componente compartido. La segunda opción resuelve también otros consumidores. Probar una respuesta tardía de A tras pasar a B.

## Hallazgos sospechados: verificar antes de arreglar

### 7. Alta si se confirma: la vista nativa puede tapar el árbol de proyectos o no mostrar páginas en un WebKit anterior

**Ubicación:** `prototipo/src/lib/modulos/internet/geometria.ts:20`, `prototipo/src/lib/shell/Ventana.svelte:52`, `prototipo/src-tauri/src/internet.rs:141`.

**Evidencia:** el navegador oculta la webview por modal, menú, popover, gesto y animación. El árbol lateral es un `aside` superpuesto, sin esos atributos, y abrirlo no desactiva el navegador. Además, `querySelector` usa `:popover-open` sin comprobar soporte; el uso opcional de `showPopover` en `ui/Portal.svelte:10` no protege ese selector.

**Reproducir pendiente:** activar una página local en la app y abrir Proyectos; comprobar que el árbol se ve y recibe clics en la zona de la webview. Repetir en el WebKit mínimo soportado, verificando si el selector arroja `SyntaxError`. No se comprobó el orden de composición nativo ni el motor instalado.

**Arreglo propuesto:** incluir la oclusión real del árbol en el estado de visibilidad y usar detección de soporte para el selector de popover. No resolver con capturas periódicas ni un bucle de render. Añadir un caso de integración nativa con página local.

### 8. Alta si se confirma: todos los accesos al modelo dependen de una compatibilidad de CLI probada solo con un script

**Ubicación:** `prototipo/src-tauri/src/asistente/cli.rs:44`, `:87`, `:94` y `prototipo/src-tauri/src/asistente.rs:57`.

**Evidencia:** se exige una combinación estricta de flags y comandos, entre ellos `--safe-mode`, `--max-turns` y `auth status --json`. Las pruebas generan un shell que reconoce exactamente las cadenas esperadas. No demuestran que un CLI distribuido acepte esa combinación, conserve la autenticación o produzca `structured_output` en un turno.

**Reproducir pendiente:** con una versión soportada instalada, ejecutar solo las comprobaciones locales de versión/help/parser en un entorno temporal; después, con autorización para consumo y sesión de prueba, recorrer una consulta y una planificación. No se ejecutó el CLI ni se afirma que esos flags sean inválidos.

**Arreglo propuesto:** documentar una versión verificada y guardar evidencia sanitizada del contrato real. Si no coincide, ajustar el adaptador manteniendo las barreras de herramientas, hooks y MCP; no quitarlas para hacer pasar la prueba.

### 9. Media: la consulta de cuota puede dejar descendientes y lectores vivos

**Ubicación:** `prototipo/src-tauri/src/cuotas/codex.rs:46`, `:71` y `:78`.

**Evidencia:** solo mata y espera al hijo directo; el hilo lector queda separado. Si el binario resuelto es un lanzador que deja un descendiente con stdout abierto, el vencimiento devuelve un error pero no termina ese descendiente ni desbloquea necesariamente el lector. El proceso tampoco entra en el registro de cancelación al salir que sí usa el asistente. La nueva capa conserva parte de la estrategia heredada de límites.

**Reproducir pendiente:** fixture local que inicie un hijo con stdout heredado y no responda al protocolo. Consultar con plazo corto, comprobar procesos e hilos después y al cerrar la app. Rust no pudo ejecutarse en esta carpeta.

**Arreglo propuesto:** reutilizar el patrón de propiedad y terminación de grupos del asistente para la consulta interactiva, preservando stdin/stdout del protocolo. Añadir prueba de descendiente, no solo `sleep 2`. No aumentar sondeos ni plazos.

### 10. Media: la limpieza al salir de la cuenta no invalida las cargas anteriores

**Ubicación:** `prototipo/src/App.svelte:49`, `:62` y `:99`; `prototipo/src/lib/estado/authEscritorio.svelte.ts:152`.

**Evidencia:** se añadió limpieza de trabajos y avisos al cerrar sesión, pero la cadena de carga ya iniciada no captura una generación de sesión. Un resultado tardío puede volver a publicar estado. La carga inicial de auth también puede terminar después de un evento de salida. No se comprobó exposición entre dos usuarios; proyectos, objetivos y cuentas CLI son además recursos locales cuya pertenencia debe definirse antes de borrarlos.

**Reproducir pendiente:** con dobles controlables, iniciar cargas de A, emitir salida, resolver las respuestas de A y entrar con B. Verificar estado y avisos visibles, incluido `esFde`. Hacer lo mismo durante `iniciarAuthEscritorio`.

**Arreglo propuesto:** invalidar respuestas por ID/generación de sesión en los estados que manejan datos remotos. No borrar archivos, sesiones CLI ni proyectos locales como sustituto. Probar la secuencia exacta; una prueba de `signOut` aislado no basta.

## Seguridad, recursos, rendimiento y modularidad

- **Frontera nativa:** `lib.rs:93` rechaza invocaciones de webviews distintas de `main`; las capabilities se asignan a esa webview, sin acceso remoto. Internet permite HTTP/HTTPS sin credenciales, niega permisos, ventanas nuevas independientes y descargas, y bloquea protocolos de la app. No apareció una ruta nueva de ejecución directa de contenido remoto en los recorridos revisados. No es una prueba de aislamiento del WebKit real.
- **Procesos:** el asistente usa argumentos separados, entorno reducido, directorio temporal privado, salidas acotadas, plazo y cancelación de grupos. Mantener estas medidas al corregir 1 y comprobar 8. Cuotas tiene una estrategia de limpieza más débil, 9. No se auditó de nuevo la implementación de terminales.
- **Inspector:** se comprobaron normalización, límites, bloqueo de secretos y enlaces y apertura por descriptores en macOS/Linux. Git evita hooks, fsmonitor, prompts y configuración global; `cat-file` evita ejecutar un diff externo sobre contenido. Windows tiene una implementación distinta por handles que necesita prueba real. La lista de nombres protegidos no garantiza detectar cualquier secreto guardado con nombre arbitrario; no se presenta como detector universal.
- **Contenido remoto:** Skills no renderiza HTML remoto ni instala; correo/login evitan mostrar respuestas remotas libres en los errores revisados. GitHub OAuth valida el retorno con intento y el intercambio usa PKCE. La allowlist remota, SMTP y autorización real del rol FDE no fueron verificadas ni modificadas.
- **Temporizadores:** automatizaciones usa un próximo vencimiento y suspensión al ocultarse; el importador de chat libera su plazo; Skills libera plazo, señales y oyentes; panda libera el listener asíncrono. No se detectó un temporizador nuevo sin limpieza en estos recorridos. El bucle nativo de mantenimiento del diseño ya existía.
- **Rendimiento:** las vistas nuevas tienen importaciones diferidas y la compilación las resuelve. `geometria.ts:29` observa mutaciones de todo el body y mide geometría ante cambios ajenos al navegador; merece una medición con varias tareas actualizándose antes de ampliar ese observador. No hay datos para afirmar una regresión de FPS, arranque o RAM. El bloqueo de cuotas de 5 sí tiene una causa concreta.
- **Tamaño:** el chunk de terminal generado mide 339,34 kB sin comprimir y se carga aparte; el principal, 106,55 kB, y el coordinador, 21,22 kB. Son tamaños de esta compilación, no una comparación antes/después ni memoria de ejecución. No se añadieron dependencias durante la auditoría.
- **Modularidad:** los módulos nuevos separan mayormente vistas, modelos y servicios y se registran sin importar vistas de forma estática al arrancar. `Asistente.svelte` aún concentra IPC y aplicación de acciones, mientras el coordinador tiene servicio propio; no propongo extraerlo sin una necesidad concreta. Internet conserva un adaptador pequeño del shell. No se encontró una duplicación nueva que justifique una reescritura general; Cuotas ya reemplaza al antiguo lector de límites.
- **Pruebas:** varias pruebas de escritorio verifican cadenas de fuente o compilación Svelte. Son útiles para contratos estáticos, pero no prueban foco, clics, composición de webviews ni errores tras cambios de sesión. El verde de bun no debe usarse como aprobación visual del escritorio.

## Grupos de arreglos sin archivos compartidos

Cada grupo es dueño de los archivos indicados, incluidos sus tests. No necesitan cambiar `lib.rs`, dependencias, paleta ni el registro para los arreglos propuestos. Los hallazgos sospechados se validan primero; no justifican cambios preventivos grandes.

| Grupo | Hallazgos | Archivos exclusivos y comprobación |
|---|---|---|
| A. Identidad Claude | 1 y validación de 8 | `src-tauri/src/asistente/cli.rs` y sus pruebas internas. Comparar entornos de cuenta; verificar parser real sin credenciales antes de una consulta autorizada. |
| B. Errores del chat | 2 | `src/lib/modulos/chat/VistaChat.svelte` y nuevo test de filtrado de errores del chat. Adjuntar ID capturado y comprobar rechazo visible. |
| C. Seguimiento de recurrencias | 3 | `src/lib/modulos/automatizaciones/trabajos.ts`, `estado.ts`, `trabajos.test.ts`. Consumir las funciones públicas existentes de vínculos; no modificar `tareas.svelte.ts` ni el dock. |
| D. Historial de notas | 4 | `src/lib/modulos/notas/notasVersiones.ts`, `Notas.svelte`, `notasVersiones.test.ts`. Reproducir dos escritores y eliminación con copia obsoleta. |
| E. Cuotas y procesos | 5 y validación de 9 | `src-tauri/src/cuotas.rs`, `src-tauri/src/cuotas/codex.rs` y, si hace falta, un helper privado dentro de `cuotas/`. Probar cuentas concurrentes, caché y descendientes con fixtures locales. No modificar el ejecutor del asistente en paralelo con A. |
| F. Cambio de repositorio | 6 | `src/lib/modulos/inspector/Inspector.svelte` y un nuevo test propio. Invalidar selección y respuestas al cambiar ruta en el componente compartido; evita editar sus consumidores. |
| G. Oclusión nativa | validación de 7 | `src/lib/modulos/internet/geometria.ts`, `Navegador.svelte`, `geometria.test.ts`. Probar árbol lateral y selector en plataforma; usar el estado público existente sin editar `Ventana.svelte`. |
| H. Ciclo de sesión | validación de 10 | `src/App.svelte`, `src/lib/estado/authEscritorio.svelte.ts`, `authEscritorio.test.ts` y estados de datos remotos que la reproducción identifique. Mantener fuera de este grupo chat, notas, automatizaciones y cuentas locales. |

Orden propuesto: A y B primero; C, D, E y F después, en paralelo si se asignan esos archivos; G y H tras reproducir. Al integrar: repetir bun test/check, cargo offline de cada crate modificado y los recorridos nativos locales. Para login, correo y consumo real hace falta una sesión de prueba y autorización de servicios.

**Veredicto:** la tanda compila en frontend y sus pruebas locales pasan, pero no está validada de extremo a extremo. Corregir primero la identidad de Claude y la información que el chat oculta; recuperar después el seguimiento de recurrencias. No hay base para declarar todo funcional por el verde de los dobles.

**Pendiente / no comprobado:** pantalla, gestos y foco reales; OAuth/SMTP/rol FDE contra servicios; consulta de modelos y cuotas; Android/Windows; pruebas Rust bloqueadas por permisos; mediciones comparativas de rendimiento. Las terminales se dejaron al agente encargado. No se aplicaron arreglos de código ni se hicieron operaciones de Git de escritura.
