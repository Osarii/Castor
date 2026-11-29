# Asistente de Quimera

## Cómo se usa

En la app de escritorio, después de entrar, pulsa **el panda rojo de cuerpo
entero**, en el suelo de la zona de trabajo, encima de la barra inferior.
El panda es el botón: tiene nombre accesible, tooltip, foco visible y permite
usar **Ctrl + Alt + P** o **⌘ + ⌥ + P**.
Este atajo no aparece en los otros controles de Quimera. Escape cierra el panel
y devuelve el foco al botón. El chat es un globo junto al panda, acotado al
área disponible de la ventana; permite seguir trabajando en la app.

1. Elige una herramienta disponible. La elección se guarda en este equipo.
2. Escribe un mensaje, por ejemplo: «Abre mis proyectos y usa el tema claro».
3. Pulsa **Enviar mensaje**. La consulta usa la cuota de tu suscripción.
4. Revisa la respuesta y la lista completa de acciones. Pulsa **Confirmar y
   aplicar propuesta** para ejecutarlas. Cerrar ventanas puede descartar sus
   borradores: se indica en la propuesta. La ventana principal se minimiza.
   El panda camina hasta un punto libre junto al destino, lo señala y aplica
   cada acción, en ese orden. El acercamiento dura como máximo 1,1 segundos
   y la señal 350 ms. Si el control está en una barra o el árbol lateral,
   señala desde el borde más próximo del área de trabajo.
5. Para una tarea nueva, revisa el título y el criterio editables y pulsa
   **Revisar en Nueva tarea**. El formulario habitual pide tu confirmación para
   crearla en pausa. Iniciar agentes sigue requiriendo pulsar Continuar en Fases.

Puedes cancelar mientras piensa o durante el recorrido. Cerrar el panel,
cambiar de aplicación u ocultar el documento cancela
la consulta y descarta cualquier resultado tardío. No se guarda el chat.
Una consulta trabaja con una captura: si sus destinos desaparecen, se pide
consultar de nuevo. Una propuesta de varias acciones no es una transacción;
si una acción invalida otra, se detiene y lo informa. Una propuesta interrumpida
queda bloqueada para no volver a ejecutar acciones ya aplicadas: envía otra
consulta para continuar. Los destinos se vuelven a comprobar antes de cada acción.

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

## Panda rojo: paseo, control y carga

`Panda.svelte` contiene un SVG original, pequeño, con orejas, antifaz claro y
cola anillada. Sigue la dirección de `marca/quimera/panda.png`,
`lib/assets/quimera-panda.png` y `ui/Logo`, y usa los tokens de `app.css`.
No se modificaron esas marcas ni se copiaron recursos de Deska.

Camina por el suelo con patas y cola animadas y orienta la cabeza hacia el
recorrido. Alterna pausas de 18, 29 y 40 segundos, sentado, dormido o saludando.
Se puede arrastrar; al soltar cae al suelo libre más cercano y recuerda su
coordenada horizontal en este equipo. Escape o cancelar el puntero devuelve
el arrastre a su origen. Al cambiar el tamaño de la ventana se acota la posición.
Los huecos transparentes del SVG dejan pasar los clics; solo su dibujo responde.

El recorrido evita controles, campos, avisos y cabeceras, usando rectángulos
con margen. Si no hay suelo libre, el panda cede el lugar y aparece **Abrir
asistente** en la barra superior, sin superponerse a otros botones. Mientras
se manipula la app con el puntero se aparta y se suspende la búsqueda de rutas;
al terminar se revisa el espacio. Ante menús o diálogos se oculta temporalmente.
No pasea al escribir, tener el foco en el panda, arrastrarlo o mantener el chat
abierto. Con movimiento reducido permanece estático, en una capa inferior a
las ventanas para que los nuevos controles no queden tapados.

En **Ajustes → Panda asistente** se puede desactivar **Pasear**, desactivar
**Reacciones** u **Ocultar el panda**. Se guardan localmente, con aviso si falla
el almacenamiento. Ocultarlo mantiene el acceso accesible de la barra superior
y el atajo. Sin paseo, con el panda oculto, sin espacio o con movimiento reducido,
las propuestas confirmadas se aplican directamente, conservando la validación.

Las reacciones leen únicamente tareas y fases que la app ya tiene cargadas:
una tarea necesita atención o una fase se verificó o falló. Hay como máximo un
globo, separado al menos 90 segundos del anterior, con **Ir a Fases** y
**Descartar**. Un mismo estado no se repite y un aviso deja de mostrarse si ya
no coincide con los datos cargados. No se consultan servicios para alimentarlo
ni se interrumpe la escritura o un diálogo para mostrarlo.

Solo se animan `transform` y `opacity`, con CSS y Web Animations, sin librerías
ni bucles `requestAnimationFrame`. Hay un único temporizador de paseo espaciado.
Se cancela y se desconectan las observaciones del escritorio cuando la app está
oculta o sin foco, el panda está oculto o se reduce el movimiento. Los cambios
del escritorio se revisan por eventos, agrupados en una microtarea; no hay sondeo
de posiciones por fotograma. Las mutaciones internas del panda y del chat no
disparan búsquedas de obstáculos. El paseo no añade procesos ni consultas de sesión.

El SVG, las preferencias y la lógica local pequeña se cargan con el acceso.
El chat y su validación siguen en un chunk diferido; solo al abrir se comprueba
la sesión. Al cerrar se desmontan el panel y sus listeners. El formulario de
tarea se importa solo al solicitarlo. No se añadieron paquetes, fuentes,
imágenes raster ni servicios. El tamaño, memoria y arranque en hardware real
no se han medido; no se afirma igualdad de consumo a partir del build.

### Decisiones y dudas resueltas sin consulta

- El paseo se limita al suelo. Subirse a ventanas era opcional; se omite para
  conservar previsibilidad y evitar controles de sus cabeceras.
- Las rutas locales admiten hasta tres tramos rectos. Un destino sin recorrido
  seguro interrumpe la propuesta e informa cómo continuar; no atraviesa controles.
- Una acción local sin control visible se señala desde la posición actual.
  No se abren ventanas ni se ejecutan acciones adicionales para representar el gesto.
- No se incorporan voz, cambios móviles, acciones nuevas ni cambios en Rust.

### Verificación de esta entrega

`paseo.test.ts` cubre recorrido y rodeos, paredes sin paso, obstáculos, suelo,
límites del globo, aproximación a controles, estados y bloqueo del paseo,
preferencias corruptas, reacciones basadas en datos y el orden caminar → señalar
→ aplicar con cancelación durante el recorrido y entre acciones.

- `bun test src`: 390 pruebas, 0 fallos.
- `bun run check`: 0 errores y 0 avisos; ningún archivo supera 950 líneas.
- `bun run build`: en verde; chat separado (`Asistente`, 15,28 kB / 5,88 kB gzip).
- Detector de diseño de los componentes principales: sin hallazgos.

Pendiente de verificación manual en WebKit/Tauri: silueta y tooltip al tamaño
real, arrastre, foco, cambios de ventanas y fluidez en hardware. No se ejecutó
Playwright, Chromium, agentes, servicios reales ni pruebas Rust (no se tocó Rust).

## Solo texto · decisión de la persona

La voz del asistente se retiró por decisión de la persona el 29 de noviembre
de 2026. Se eliminaron el botón, el dictado, los estados de escucha, el comando
Rust, el puente Objective-C, su compilación y pruebas, y las declaraciones de
micrófono/Speech de Info.plist. El asistente conserva su acceso, atajo y todas
sus acciones por texto. Los módulos independientes de instrucciones FDE,
reportes y móvil conservan sus funciones: esta decisión se refiere al asistente.

La verificación actual y sus límites están en [pulido.md](pulido.md).
