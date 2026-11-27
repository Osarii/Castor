# Ventanas de trabajo y lateral único

Trabajo limitado a `prototipo/src` y este informe. Sin cambios en Rust,
dependencias, servicios, ramas ni commits. Se conservaron el marco, el cristal,
los tokens de color y los controles de escritorio existentes.

## Funcionamiento

- Hasta cuatro ventanas de trabajo internas, incluida la principal, que no se
  puede cerrar. Cada ventana proporciona su navegación mediante
  `setContext/getContext`: proyecto, tarea, pestaña y recorrido Atrás/Adelante.
  La fachada `nav` del shell sigue el contexto enfocado sin copiarlo a las otras
  ventanas. El árbol, la paleta y los avisos recuperan una tarea ya abierta.
- El árbol ofrece un botón visible con icono y nombre accesible «Abrir en
  ventana nueva», la misma acción en el menú contextual y ⌘+clic/Ctrl+clic.
  Una tarea ya abierta se enfoca y restaura, conservando su pestaña.
- Las cabeceras muestran proyecto · tarea. Se reutilizan minimizar/restaurar
  animado, maximizar, cierre, movimiento con teclado y tamaño con contorno.
  La barra superior incluye todas las ventanas de trabajo.
- La segunda ventana organiza el espacio en mosaico. «Organizar ventanas»
  vuelve a repartir las visibles. El tamaño mínimo es 320 × 240; si no caben,
  se muestra solo la ventana enfocada. Esto también se aplica cuando el área
  central es estrecha aunque la pantalla completa sea ancha.
- Un riel de iconos con nombres accesibles y títulos al pasar el puntero,
  acompañado por el árbol plegable. Se recuerda el plegado localmente.
  Se retiró la columna derecha del escritorio.
- Las fases viven en un panel plegable dentro de cada ventana. Se cierra al
  reducirla por debajo de 760 px y se puede abrir manualmente en una distribución
  vertical. Los estilos de tareas, chat, cambios y Diseño responden al contenedor.
- La sesión local guarda las ventanas, sus proyectos, tareas, pestañas y estado
  minimizado. Se reutiliza el almacenamiento de posiciones y tamaños. Las
  posiciones de ventanas cerradas se eliminan. Los destinos guardados se validan
  y se limita la restauración a cuatro ventanas.

## Aislamiento y coste

- Los historiales de conversación siguen siendo una única colección por
  proyecto. Cada chat selecciona su proyecto desde el contexto de su ventana,
  sin depender de `chats.activoProyectoId`.
- Los borradores del compositor y los comentarios enviados desde Cambios se
  identifican por proyecto y tarea. El compositor conserva el texto al fallar o
  rechazar un envío y lo borra al completarlo. Las respuestas asíncronas guardan
  el destino al iniciar el envío para no terminar en otra tarea.
- La edición del contexto permanece local al formulario. Las actualizaciones
  de otra conversación ya no reinician ese formulario. La configuración
  guardada del repositorio sigue siendo compartida por proyecto deliberadamente.
- Una única carga periódica compartida de objetivos alimenta ventanas, avance,
  notas en cola y fases. Se retiraron sus consultas periódicas duplicadas.
  Las acciones explícitas refrescan esa colección compartida. El evento nativo
  de finalización de agentes también utiliza una sola suscripción compartida.
- Chat, fases, cambios, Diseño y el panel interior se cargan cuando hacen falta.
  Las ventanas restauradas minimizadas no montan su contenido hasta mostrarse.
  Las ya utilizadas conservan sus formularios montados al minimizar.
- Los sondeos y la actividad en vivo respetan el contexto de visibilidad también
  en el modo de una sola ventana. Diseño libera su previsualización al ocultarse
  la ventana y la recupera al volver. La carga global se pausa si todas las
  ventanas están minimizadas; los fondos contemplan todas las ventanas.

## Límite decidido sin cambiar Rust

El servicio nativo de Diseño identifica su sesión por proyecto. Dos tareas de
proyectos diferentes pueden utilizar sus vistas de Diseño; dos tareas del mismo
proyecto no pueden controlar dos sesiones nativas independientes con el contrato
actual. Se reserva la sesión para la primera ventana que la abre: la segunda
muestra «Ir a la ventana de Diseño». No roba ni libera la sesión de la primera.
Cuando esa vista se cierra, otra ventana que espera puede adquirirla.

Dar un navegador nativo independiente a cada tarea del mismo proyecto requeriría
extender el contrato nativo, fuera del alcance autorizado. No se agregó ningún
motor, dependencia ni función de Chromium/Electron.

## Comprobaciones

Desde `prototipo/`:

- `bun test src`: 319 pruebas aprobadas. Incluyen navegación e historial por
  ventana, fachada enfocada, apertura y recuperación, límite, principal
  permanente, cierre, restauración local, mosaico, datos corruptos, borradores,
  reserva de Diseño y suscripción compartida. Se conservó la regresión de
  ventanas auxiliares.
- `bun run check`: sin errores ni advertencias. Ningún archivo supera 950 líneas.
- `bun run build`: compilación correcta de escritorio y entrada móvil.
- `git diff --check`: sin problemas de espacios.
- Detector mecánico de interfaz sobre los componentes principales modificados:
  sin hallazgos. Esto no sustituye una revisión visual.

Las dependencias existentes estaban enlazadas a la otra copia. Para que Vite
pudiera escribir su caché sin tocarla, se copió localmente ese directorio con
clonado del sistema de archivos. No se instaló ni descargó ningún paquete.

## Pendiente de verificación visual y de hardware

No se abrió ni controló la app de la otra copia. No se ejecutaron Playwright,
Chromium, servicios reales, agentes, migraciones ni pruebas Rust.

Quedan por comprobar visualmente en esta copia: dos y cuatro tareas reales,
claro/oscuro, texto al 150 %, menús y foco de teclado, plegado de fases, recorrido
guiado, movimiento reducido, animación y cristal al minimizar/restaurar,
redimensionado, avisos y uso de IA. La compilación móvil pasa, pero no se probó
en un teléfono. Tampoco se midieron RAM, CPU, latencia ni continuidad de la
previsualización con el servicio nativo real; no se afirma una mejora cuantificada.

La dirección visual sigue los documentos de `docs/diseno/`; se consultó
[Deska](https://deska.dev/) solo como referencia conceptual, sin copiar recursos,
código, marcas ni textos.
