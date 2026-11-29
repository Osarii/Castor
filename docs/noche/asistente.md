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

Tiene estados reposo, escuchando, pensando y respondiendo. Escuchando está
preparado en la ilustración, pero no se activa porque no se entrega dictado
propio. Solo la cola al pensar lleva movimiento CSS; se detiene con
`prefers-reduced-motion`, la preferencia de Quimera y `data-oculta`.

Antes de abrir solo existen el botón, su booleano y el atajo. El panel, modelo
de validación y mascota se importan bajo demanda. No hay sondeo, temporizadores,
procesos, consulta de sesiones ni micrófono del asistente al arrancar. Al cerrar
se desmontan el panel y sus listeners. El formulario de tarea se importa solo
al solicitarlo. No se añadieron paquetes, fuentes, imágenes raster ni servicios.
El build confirma un chunk separado para Asistente; eso no demuestra por sí
solo una mejora o igualdad de memoria, tamaño del binario o tiempo de arranque.

## Voz: investigación y pendiente

No se entrega un botón de voz. El chat es utilizable y permite pegar o editar
texto antes de enviarlo; también puede recibir el dictado del teclado del
sistema si la persona ya lo tiene configurado.

Se revisaron `CajaInstruccion.svelte`, `ContarProblema.svelte` y
`DetalleFdeMovil.svelte`: usan `SpeechRecognition`/`webkitSpeechRecognition`.
Eso no demuestra soporte en el WKWebView de la app. WebKit documentó un caso
donde el constructor existe pero no funciona en WKWebView:
[incidencia 239816](https://bugs.webkit.org/show_bug.cgi?id=239816).
No se habilita por la mera existencia del constructor.

`Grabador.svelte` captura audio con MediaRecorder y muestra su duración, pero
no convierte voz en texto. `obtener_transcripcion` obtiene transcripciones de
sesiones del servicio existente; no es un transcriptor de micrófono local.
Ninguno resuelve por sí solo pulsar para hablar en este asistente.

macOS ofrece Speech y AVAudioEngine como frameworks del sistema. Una integración
nativa futura necesitaría un puente Tauri, solicitar autorización al pulsar,
cerrar captura al soltar/cancelar/ocultar, indicador visible, límite temporal
y devolver solo texto editable; nunca ejecutar directamente el dictado.
Para mantener el audio local hay que comprobar
[supportsOnDeviceRecognition](https://developer.apple.com/documentation/speech/sfspeechrecognizer/supportsondevicerecognition)
y exigir
[requiresOnDeviceRecognition](https://developer.apple.com/documentation/speech/sfspeechrecognitionrequest/requiresondevicerecognition),
sin retroceder silenciosamente a reconocimiento por red.

No existe Info.plist personalizado ni configuración de esos permisos en el
crate de escritorio revisado. Para capturar/reconocer habría que incorporar
[NSMicrophoneUsageDescription](https://developer.apple.com/documentation/bundleresources/information-property-list/nsmicrophoneusagedescription)
y [NSSpeechRecognitionUsageDescription](https://developer.apple.com/documentation/bundleresources/information-property-list/nsspeechrecognitionusagedescription)
en el plist final y revisar el permiso de entrada de audio del perfil firmado
si corresponde. La clave de Speech es necesaria incluso para reconocimiento
local. No se añadieron permisos inactivos. Falta probar en una app firmada,
micrófono real, español, permiso concedido/denegado y ocultación de ventana.

## Comprobaciones de esta entrega

- `bun test src`: 354 pruebas pasan, sin fallos.
- `bun run check`: sin errores ni avisos; ningún archivo supera 950 líneas.
- `bun run build`: pasa y genera el panel como chunk separado.
- `cargo test --offline` en `prototipo/src-tauri`: 63 pasan y 2 fallan por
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
