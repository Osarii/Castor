# Asistente de Quimera

## Cómo se usa

En la app de escritorio, después de entrar, pulsa **Asistente**, encima de la
barra inferior. También puedes usar **Ctrl + Alt + P** o **⌘ + ⌥ + P**.
Este atajo no aparece en los otros controles de Quimera. Escape cierra el panel
y devuelve el foco al botón. El panel permite seguir trabajando en la app.

1. Elige una herramienta disponible. La elección se guarda en este equipo.
2. Escribe un mensaje, por ejemplo: «Abre mis proyectos y usa el tema claro».
3. Pulsa **Enviar mensaje**. La consulta usa la cuota de tu suscripción.
4. Revisa la respuesta y la lista completa de acciones. Pulsa **Confirmar y
   aplicar propuesta** para ejecutarlas. Cerrar ventanas puede descartar sus
   borradores: se indica en la propuesta. La ventana principal se minimiza.
5. Para una tarea nueva, revisa el título y el criterio editables y pulsa
   **Revisar en Nueva tarea**. El formulario habitual pide tu confirmación para
   crearla en pausa. Iniciar agentes sigue requiriendo pulsar Continuar en Fases.

Puedes cancelar mientras piensa. Cerrar el panel u ocultar el documento cancela
la consulta y descarta cualquier resultado tardío. No se guarda el chat.
Una consulta trabaja con una captura: si sus destinos desaparecen, se pide
consultar de nuevo. Una propuesta de varias acciones no es una transacción;
si una acción invalida otra, se detiene y lo informa.

## Qué herramientas aparecen

Se reutilizan el descubrimiento de ejecutables y la cuenta elegida en los
almacenes existentes de Quimera, sin modificar la sección de cuentas/correo.
Solo se ofrecen Codex con sesión de ChatGPT y Claude Code con autenticación
`claude.ai`. Se excluyen las sesiones identificadas como claves API. No hay
alta de servicios, compra de planes ni ingreso de claves en este panel.

La disponibilidad se comprueba al abrir o pulsar **Volver a comprobar**, sin
consultar al modelo. También se comprueba antes de enviar cada mensaje.
Se inspecciona la ayuda local para excluir versiones que no tengan las
barreras requeridas. No se leen tokens ni se devuelven diagnósticos privados.
La sesión puede caducar o quedarse sin cuota: entonces se muestra el error.

Gravity ya está integrado, pero su API local actual no permite comprobar una
sesión ni garantizar este modo de ejecución. No se ofrece como una opción
aparentemente funcional. Tampoco se agregan proveedores externos.

## Alcance y límites

La lista cerrada permite ir a vistas; abrir paneles; mostrar, minimizar y cerrar
ventanas internas; organizar su distribución; abrir proyectos y tareas existentes;
buscar localmente en sus nombres; cambiar de tema; preparar borradores; y resumir
los estados cargados. No controla ventanas de otras aplicaciones.

No existen acciones para borrar datos, ejecutar comandos/código, acceder a rutas,
iniciar agentes, publicar o enviar mensajes. El borrador solo rellena texto del
formulario de tarea existente. La búsqueda no manda consultas a Internet.
El resumen local cuenta los estados reales de la captura y la respuesta del
modelo se muestra como texto, sin HTML ejecutable.

Cada mensaje comparte con el proveedor solamente el texto de la persona y una
captura acotada de nombres de hasta 100 proyectos, 100 tareas con su estado y
20 ventanas. Los identificadores reales y las rutas quedan en la app; el modelo
usa índices de la captura. Los nombres se acotan antes del envío. No se leen ni
envían archivos del proyecto. Esta transmisión se explica junto al selector.

Rust valida el contrato con Serde y vuelve a validar tamaños y destinos. El
frontend repite la validación y comprueba que los destinos sigan existiendo
antes de aplicar cada acción. Se rechazan propiedades extra, acciones nuevas,
índices negativos/no enteros/fuera de rango, controles inválidos, textos largos,
más de ocho acciones y respuestas envueltas en Markdown. Los nombres de
proyectos y las respuestas nunca conceden permisos adicionales.

Cada consulta crea una carpeta temporal privada y vacía, que se limpia al salir.
Los procesos reciben argumentos separados, nunca un shell con texto del modelo.
El entorno se limpia de claves y configuración de proveedores heredadas.
Codex ejecuta `exec` efímero, ignora configuración y reglas del usuario, usa
sandbox de solo lectura, aprobación `never`, búsqueda web desactivada y MCP
vacío; también desactiva shell y multiagentes. Claude ejecuta en modo seguro,
sin herramientas, MCP, instrucciones de skills, hooks ni persistencia de sesión.
Las versiones incompatibles fallan sin recurrir a un modo con más permisos.
Las políticas administradas del proveedor siguen siendo responsabilidad de
su CLI: no se sustituyen por permisos de Quimera.

El proceso del modelo tiene un plazo de 60 segundos. Cada comprobación local
tiene un plazo de 5 segundos. Solo puede haber una consulta a la vez. Se acota
stdout y stderr a 64 KiB cada uno; ante exceso, error, cancelación o plazo se
termina el proceso y su grupo en Unix o su árbol mediante taskkill en Windows.
No se conserva la salida de diagnóstico en el chat.

## Panda rojo y carga

`Panda.svelte` contiene un SVG original, pequeño, con orejas, antifaz claro y
cola anillada. Sigue la dirección de `marca/quimera/panda.png`,
`lib/assets/quimera-panda.png` y `ui/Logo`, y usa los tokens de `app.css`.
No se modificaron esas marcas ni se copiaron recursos de Deska.

Tiene estados reposo, escuchando, pensando y respondiendo. Escuchando se activa
cuando el puente nativo confirma que el micrófono está capturando. Solo la cola al pensar lleva movimiento CSS; se detiene con
`prefers-reduced-motion`, la preferencia de Quimera y `data-oculta`.

Antes de abrir solo existen el botón, su booleano y el atajo. El panel, modelo
de validación y mascota se importan bajo demanda. No hay sondeo, temporizadores,
procesos, consulta de sesiones ni micrófono del asistente al arrancar. Al cerrar
se desmontan el panel y sus listeners. El formulario de tarea se importa solo
al solicitarlo. No se añadieron paquetes, fuentes, imágenes raster ni servicios.
El build confirma un chunk separado para Asistente; eso no demuestra por sí
solo una mejora o igualdad de memoria, tamaño del binario o tiempo de arranque.

## Voz nativa en macOS

Mantén **Mantén pulsado para hablar**, o enfoca ese botón con Tab y mantén la
barra espaciadora. Suelta para detener el micrófono. El indicador muestra
«Micrófono activo · Escuchando…» y el panda escucha. La captura dura como máximo
30 segundos, también con un límite nativo independiente del frontend.
Al soltar se esperan hasta tres segundos por las últimas palabras, con el
micrófono detenido. El resultado se añade al campo Mensaje: puedes editarlo y
debes pulsar **Enviar mensaje**. Las acciones mantienen la validación y
confirmación habituales. El límite de 1000 caracteres del mensaje se conserva;
si se recorta el dictado se informa, sin enviar nada.

**Cancelar dictado**, perder foco, ocultar la app/el documento o cerrar el
panel detiene la captura y descarta resultados tardíos. macOS también corta
por notificaciones nativas de ocultación, pérdida de actividad y cierre de
ventanas, aunque el frontend no responda. No hay escucha de fondo ni archivos
de audio. En la primera pulsación macOS puede solicitar permisos; suelta,
responde al diálogo y vuelve a mantener el botón. Dar permiso después de soltar
no inicia una grabación. No se solicitan permisos al abrir el asistente.

Se usa español (`es-ES`). Si `supportsOnDeviceRecognition` está disponible,
se exige `requiresOnDeviceRecognition`: un fallo local da un error, sin recurrir
silenciosamente a la red. Si el equipo declara que no admite reconocimiento
local, no se abre el micrófono: aparece una casilla que explica que **Apple
procesará el audio**. Debes aceptarla explícitamente y volver a mantener el
botón. La aceptación dura solo mientras el panel siga abierto y puede revocarse
desmarcando la casilla. Esta transmisión es distinta del posterior envío del
texto al proveedor de chat. No se ha usado ningún servicio de reconocimiento
real durante las comprobaciones automáticas.

El puente `src-tauri/src/voz.rs` llama en el hilo principal al pequeño archivo
Objective-C `voz_macos.m`, compilado por Clang desde `build.rs`. No se añadieron
crates ni paquetes: se eligieron los encabezados tipados del SDK para evitar
declaraciones manuales de Objective-C desde Rust. Speech y AVFoundation se
abren mediante `dlopen` de rutas del sistema **solo al pulsar**; sus clases se
resuelven entonces. `otool -L` del autocomprobador confirma que no están entre
sus dependencias de lanzamiento. El motor, petición y tarea de reconocimiento
se liberan al terminar; los frameworks del sistema permanecen cargados después
del primer uso. El sondeo de estado (150 ms) solo existe durante el dictado y
la breve finalización. El frontend sigue en el chunk diferido del asistente.

El puente y su compilación se excluyen fuera de macOS. Windows y Linux
conservan chat y muestran que la voz nativa es de macOS; Android no incorpora
este asistente de escritorio ni los frameworks. No se usa Web Speech, Chromium,
Electron, transcriptores externos ni dependencias descargadas.

### Permisos también en desarrollo

`src-tauri/Info.plist` incluye `NSMicrophoneUsageDescription` y
`NSSpeechRecognitionUsageDescription`. Se revisó la caché utilizada por
`Cargo.lock`: `tauri-build-2.7.5/src/codegen/context.rs:124` registra el plist
para recompilar; `tauri-codegen-2.7.5/src/context.rs:284–326` lee precisamente
el archivo junto a `tauri.conf.json` y lo incrusta con `embed_info_plist!` en
macOS/dev. La configuración `bundle.macOS.infoPlist` por sí sola no sustituye
esa lectura de desarrollo; por eso se usa el nombre convencional. El empaquetado
también recoge ese archivo.

Antes de cargar Speech o consultar/solicitar permisos, el puente comprueba
**en ejecución** ambas cadenas no vacías del `NSBundle.mainBundle`. Si falta
alguna, devuelve un error y no toca micrófono ni autorización: macOS puede
terminar el proceso si se omite esta barrera. La prueba Rust confirma las
claves reales incrustadas en su ejecutable de desarrollo. El autocomprobador
nativo se ejecutó tanto con plist incrustado como sin él: el segundo devuelve
el error esperado sin captura ni diálogo de permisos.

### Pendiente con micrófono real

- En `tauri dev` y en una app empaquetada/firmada, conceder y denegar cada
  permiso; comprobar la recuperación desde Ajustes del Sistema. Si el perfil
  firmado usa Hardened Runtime/App Sandbox, verificar el permiso de entrada
  de audio que corresponda. No se modificó la política de firma existente.
- Dictar español manteniendo botón y Espacio; comprobar últimas palabras,
  edición, texto previo, límite de caracteres y que nunca se envía solo.
- Soltar mientras aparece un permiso y concederlo después: no debe grabar
  hasta otra pulsación. Repetir con cancelación, Escape, cierre del panel,
  cambio de app, ocultación, ventana cerrada y pulsación de más de 30 segundos.
- En un equipo con modelo local, probar sin red. En uno sin soporte local,
  rechazar la casilla: no debe capturar; aceptarla y probar Apple requiere
  una prueba manual autorizada. Si el sistema declara soporte local pero el
  modelo falla, se muestra error y no hay alternativa automática por red.
- Desconectar/reconectar micrófono, probar sin entrada y con otra app usando
  audio. Comprobar VoiceOver, escala de texto y apariencia en ambos temas.
- Medir arranque, memoria y tamaño final frente a la base; no se afirma
  equivalencia medida. Falta compilación real en Windows/Linux/Android.

Autocomprobación nativa reproducible desde la raíz (sin capturar audio):

```sh
rtk clang -fobjc-arc -fblocks -Wall -Wextra -Werror -Wno-unused-parameter prototipo/src-tauri/tests/voz_macos.m -framework AppKit -o /tmp/quimera-voz-sin-plist
rtk /tmp/quimera-voz-sin-plist
rtk clang -fobjc-arc -fblocks -Wall -Wextra -Werror -Wno-unused-parameter prototipo/src-tauri/tests/voz_macos.m -framework AppKit -Wl,-sectcreate,__TEXT,__info_plist,prototipo/src-tauri/Info.plist -o /tmp/quimera-voz-con-plist
rtk /tmp/quimera-voz-con-plist verificar
```

## Comprobaciones de esta entrega

- `bun test src`: 360 pruebas pasan, sin fallos; incluye seis de estados de voz.
- `bun run check`: sin errores ni avisos; ningún archivo supera 950 líneas.
- `bun run build`: pasa y genera el panel como chunk separado.
- `cargo test --offline` en `prototipo/src-tauri`: 64 pasan y 2 fallan por
  `Operation not permitted` al abrir listeners locales del sistema.
  Son `auth_github::tests::cancelacion_y_plazo_liberan_listener` y
  `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`.
  No se modificaron esas pruebas ni se declara verde la suite completa.
- Las pruebas del asistente cubren todas las variantes de acciones, campos
  extra, destinos, límites, selección de proveedor, estados de mascota,
  cancelación antes/durante el proceso y tiempo límite sin consultar IA real.
  `cargo test --offline asistente`: 6 pasan, sin fallos.
- El detector mecánico de diseño no señaló problemas en los componentes nuevos.

No se ejecutaron modelos, llaveros, Supabase, GitHub, migraciones ni agentes
reales. No se usaron Node, Playwright, Electron ni Chromium ni se descargaron
dependencias. La referencia visual consultada fue [deska.dev](https://deska.dev/);
los controles y recursos implementados pertenecen a Quimera.

No se verificaron una conversación con cuota real, una app Tauri firmada,
la apariencia e interacción en una ventana nativa, Windows, ni rendimiento
con instrumentos. Falta esa prueba de integración: la ayuda local y las pruebas
del protocolo no garantizan compatibilidad futura de los CLI. El asistente es
de escritorio; Android conserva su app y navegación existentes porque no dispone
de las sesiones locales del equipo. No se agregan servicios remotos para suplirlo.
