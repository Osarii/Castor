# Fase 1 · Verificación del armazón

Esta revisión usa el código, las pruebas y la lista de verificación de la skill de escritorio. «Sí» identifica comportamiento presente en el código o cubierto por las pruebas citadas. «No» indica un criterio incumplido o ajeno a la función de esa ventana. «No se pudo comprobar» reserva los puntos que requieren ejecutar la app en macOS. La apertura de un puerto de loopback para el puente de UI devuelve `EPERM` en el sandbox.

| Criterio de la skill | Ventana principal | Ajustes | Panel rápido |
| --- | --- | --- | --- |
| Estructura · sin saludo de portada, lema, tarjetas flotantes o «Ver todos» | No. Las vistas centrales heredadas conservan sus composiciones. | Sí. Abre una categoría de preferencias. | Sí. Filas y divisores. |
| Estructura · abre en el trabajo útil | Sí. Abre en Hoy o en el último destino principal reanudable. | Sí. Recupera la categoría elegida. | Sí. Abre en decisiones y actividad. |
| Estructura · ubicación y selección identificables | Sí. Fila activa y título superior. | Sí. Pestaña seleccionada. | No. El panel ofrece una consulta breve y carece de selección persistente. |
| Estructura · una acción principal visible con el botón de marca | No. Algunas vistas centrales conservan sus propias acciones al abrir el inspector. | No. Algunas preferencias heredadas conservan acciones propias. | No. El panel ofrece un acceso secundario a Quimera y accesos a las decisiones. |
| Estructura · propiedades en el inspector | Sí. Proyecto, fase y agente. | No. Esta ventana contiene formularios de preferencias. | No. Las decisiones se abren en la ventana principal. |
| Estructura · divisores o superficies | Sí en el armazón. | No en toda la ventana. Las preferencias reutilizadas conservan sus tarjetas. | Sí. Cabecera y secciones con divisores. |
| Estructura · Ajustes en su ventana | Sí. | Sí. Etiqueta fija `ajustes`. | Sí. |
| Puntero · flecha en controles y mano en enlaces externos | Sí en el armazón. | Sí para controles y pestañas nuevos. | Sí por las reglas base. |
| Puntero · barras, títulos y botones sin selección de texto | Sí por las reglas base. | Sí por las reglas base. | Sí por las reglas base. |
| Puntero · texto útil seleccionable y copiable | Sí. Propiedades del inspector y acciones de copia. | Sí. Incluye errores del atajo y preferencias reutilizadas. | Sí para el diagnóstico del panel. |
| Puntero · rueda y trackpad sin rebote general ni zoom | No se pudo comprobar. | No se pudo comprobar. | No se pudo comprobar. |
| Puntero · arrastre de título y semáforos libres | No se pudo comprobar. La zona de arrastre reserva 78 px si se pliega la lista. | No se pudo comprobar. Cabecera reservada para semáforos. | No. Se posiciona bajo el ícono de la barra de menú. |
| Teclado · clic derecho nativo útil | No se pudo comprobar. Las entidades conectadas usan `Menu.popup()`. | No. Las pestañas y los formularios no tienen menú de entidad. | No. Las filas abren la decisión. |
| Teclado · acciones en el menú nativo con atajo | No se pudo comprobar. Registro compartido en código. | No se pudo comprobar. Apertura con ⌘,. | No. La apertura se asigna al ícono de la barra de menú. |
| Teclado · flechas, Intro, Esc, búsqueda y Ajustes | No se pudo comprobar en la app. La lista y la paleta tienen manejadores de teclado. | No se pudo comprobar en la app. Las pestañas reutilizan la navegación con flechas. | No se pudo comprobar en la app. Las filas tienen navegación con flechas y Escape cierra el panel. |
| Teclado · foco visible solo con teclado | Sí en CSS. | Sí en CSS. | Sí en CSS. |
| Teclado · selección y acentos atenuados al perder foco | No se pudo comprobar. El estado de foco aplica los tokens inactivos. | No se pudo comprobar. Comparte los tokens inactivos. | No. El panel no conserva selección. |
| Teclado · tema y preferencias del sistema | No se pudo comprobar en macOS. Tema según sistema, respaldo opaco y reducción de movimiento en código. | No se pudo comprobar en macOS. Incluye tema, translucidez y accesibilidad. | No se pudo comprobar en macOS. Hereda tema y conserva el fondo opaco. |
| Velocidad · navegación sin recarga ni spinner general | Sí en el armazón. Carga y errores se presentan dentro de la vista. | Sí. Importa cada contenido al elegir su pestaña. | Sí. Actualiza filas y cifras sin recargar. |
| Velocidad · cambios de vista en 150 ms o menos | No se pudo comprobar. El armazón no anima pantallas completas. | No se pudo comprobar. La barra de pestañas permanece montada. | No se pudo comprobar. |
| Velocidad · las esperas se muestran en su sitio | Sí. | Sí para las consultas de preferencias. | Sí. Datos sin consultar y fallos aparecen dentro del panel. |
| ADE · distingue decisiones, trabajo y VERIFIED | Sí. Hoy y la barra de estado. | No. Preferencias de ejecución. | No. Distingue decisiones y trabajo. VERIFIED está en la ventana principal. |
| ADE · agentes con estados reales | Sí. Usa trazas, bloqueos y registro. «Sin dato» cuando corresponde. | No. La pestaña Agentes muestra el registro y sus preferencias. | No. El panel muestra agentes trabajando. |
| ADE · revisión antes de aprobar | Sí. El comando usa el control y la aprobación existente. | No. | No. La fila lleva a la revisión. |
| ADE · veredicto, criterios, evidencia y acceso al diff | Sí en el inspector cuando hay evidencia. El salto abre el diff de la tarea. | No. | No. |
| ADE · diff distingue ruido y admite notas por línea | No completo. La vista de diff heredada conserva sus controles. | No. | No. |
| ADE · trazas y acceso al detalle | Sí en el contenido de fases existente. | No. | No. |
| ADE · modelo, rama o worktree, contexto y bloqueo visibles | No completo. El inspector muestra modelo registrado, rama, ruta y motivo donde existen. El contexto del agente queda en las vistas existentes. | No. | No. |
| ADE · consumo distingue caché y gasto nuevo | Sí. Muestra lectura y escritura de caché por separado cuando el recibo las informa. | No. Los paneles de cuota y presupuesto conservan su alcance. | Sí. Usa el mismo resumen real que la barra de estado. |
| Identidad · colores por tokens | Sí en el armazón nuevo. | Sí en la ventana y controles nuevos. | Sí. |
| Identidad · rojo con intención | Sí. | Sí. | Sí. |
| Identidad · animaciones localizadas que no bloquean | No se pudo comprobar en la app. El código deja orbe y dictado intactos. | No se pudo comprobar en la app. | Sí. La actualización de los datos es inmediata. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | Sí en el armazón. | Sí para la ventana y las pestañas. | Sí. |
| Proyecto · datos reales y vacíos explícitos | Sí. | Sí. | Sí. |
| Proyecto · controles con función | Sí por revisión del código. | Sí por revisión del código. | Sí por revisión del código. |
| Proyecto · español neutro | Sí en el armazón nuevo. | Sí en las piezas nuevas. | Sí. |
| Proyecto · roles y contraste | Sí en Svelte y en el script de contraste. El árbol nativo queda sin comprobar. | Sí en Svelte y en el script de contraste. El árbol nativo queda sin comprobar. | Sí en Svelte y en el script de contraste. El árbol nativo queda sin comprobar. |
| Proyecto · límite de líneas y dependencias autorizadas | Sí. | Sí. | Sí. |

## 01b · Correcciones después de la prueba del release

El clic en una fila de Agentes pasaba por `irSeccion('agentes')`, cuyo destino se interceptaba como pestaña de Ajustes. Al crear esa ventana desde el comando asíncrono, Quimera llamaba manualmente a `restore_state` y el plugin volvía a llamarlo en `on_window_ready`. En el código instalado de Tauri 2.12 y del plugin 2.5, esa combinación admite una espera circular. La restauración del comando puede retener el mutex del plugin mientras espera el tamaño o los monitores del hilo principal, y el callback nativo puede esperar ese mismo mutex. Agentes ahora abre en la ventana principal y el plugin es el único responsable de restaurar la geometría. La prueba de `destinoVentana` cubre la ruta de Codex y de Agentes.

El inventario de Fiber ejecuta las comprobaciones de sesión de Codex y Claude en trabajadores, con un plazo de cinco segundos por proceso. La lista de fuentes y la vista de registro comparten la consulta que ya esté en curso dentro del WebView. El estado de cada fila usa trazas activas, el diagnóstico de la sesión, el motivo informado por una fase, los metadatos del llavero y la cuota de la sesión predeterminada cuando se conoce. Las consultas de Git del armazón tienen plazo de proceso y se ejecutan en trabajadores.

Proyecto, Skills, Automatizaciones, Conocimiento y Reuniones conservan sus servicios y selección. La vista diferida y el inspector aíslan sus fallos y ofrecen reintento local. Ajustes, Panel rápido y las demás ventanas auxiliares también tienen recuperación local al cargar. Conversar mantiene el historial del equipo, las sugerencias derivadas de proyectos y tareas y los controles de sesión del proveedor. Las respuestas renderizan Markdown como elementos de Svelte y solo abren destinos HTTP o HTTPS.

La revisión estática se resume abajo. El sandbox denegó el `bind` de loopback con `EPERM`. Quedan por comprobar en el WebView el clic del release, la apariencia del material nativo, los semáforos y los tiempos de cambio de vista.

| Criterio de la skill | Ventana principal | Conversar y Coordinar | Ajustes | Otras auxiliares y Panel rápido |
| --- | --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | No. Quedan vistas heredadas. | No. Conversar abre el historial o un vacío útil. Coordinar conserva sus tarjetas de formulario. | No. Hay tarjetas en preferencias heredadas. | No. El panel rápido usa filas. Otras herramientas conservan sus vistas. |
| Estructura · abre en el trabajo útil | Sí | Sí | Sí | Sí |
| Estructura · ubicación y selección visibles | Sí | Sí | Sí | No. El panel rápido carece de selección persistente. |
| Estructura · una acción principal con `--boton-pri` | No en todas las vistas y paneles heredados | Sí en Conversar. Coordinar conserva las acciones del plan. | No en todas las categorías | No en todas las ventanas |
| Estructura · propiedades en el inspector | Sí para proyectos, fases y agentes | No. La conversación se muestra en el área de trabajo. | No | No en todas las ventanas |
| Estructura · divisores de 1 px y superficies | Sí en el armazón | Sí en la lista de conversaciones. Coordinar conserva tarjetas. | No en todas las preferencias | No en todas las ventanas |
| Estructura · Ajustes en su ventana | Sí | Sí | Sí | Sí |
| Puntero · flecha excepto enlaces externos | Sí por CSS | Sí por CSS | Sí por CSS | Sí por CSS |
| Puntero · controles y barras sin selección | Sí por CSS | Sí por CSS | Sí por CSS | Sí por CSS |
| Puntero · contenido útil seleccionable | Sí por CSS | Sí por CSS | Sí por CSS | Sí por CSS |
| Puntero · sin rebote general ni zoom | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Puntero · arrastre y semáforos libres | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Sistema · clic derecho nativo útil | No se pudo comprobar | No se pudo comprobar | No para pestañas y formularios | No en todas las ventanas |
| Sistema · menú nativo y atajos de las acciones | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Teclado · flechas, Intro, Esc, ⌘K, ⌘F y ⌘, | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Teclado · foco con `:focus-visible` | Sí por CSS | Sí por CSS | Sí por CSS | Sí por CSS |
| Ventana · selección y acentos atenuados al perder foco | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Sistema · tema, transparencia y movimiento reducido | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Velocidad · sin recarga ni spinner general | Sí | Sí | Sí | Sí |
| Velocidad · ≤150 ms | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Velocidad · espera y error en el panel correspondiente | Sí | Sí | Sí | Sí |
| ADE · distingue decisiones, ejecución y VERIFIED | Sí en Hoy y en la barra de estado | No cubre las tres categorías dentro del historial | No | No en todas las ventanas |
| ADE · estados de agentes con datos reales | Sí, con estados explícitos de llave y dato desconocido | No en el historial. La lista de fuentes sigue disponible. | Sí para acceso del registro. No muestra actividad. | No en todas las ventanas |
| ADE · revisar antes de aprobar | Sí | Sí para propuestas y planes | No | No en todas las ventanas |
| ADE · veredicto, criterios, evidencia y acceso al diff | Sí cuando hay evidencia de fase | No | No | No en todas las ventanas |
| ADE · diff distingue ruido y permite enviar notas | No completo | No | No | No |
| ADE · hitos y traza completa | Sí en Fases | No. Conversar muestra pasos de herramientas. | No | No en todas las ventanas |
| ADE · modelo, rama, contexto y bloqueo visibles | No completo | No completo | No | No en todas las ventanas |
| ADE · consumo distingue caché y gasto nuevo | Sí si el recibo incluye esos datos | Sí en la barra de estado compartida | No en todas las categorías | Sí en Consumo y Panel rápido si hay datos |
| Identidad · usa tokens de color | Sí en las piezas de 01b | Sí en las piezas de 01b | Sí en las piezas de 01b | Sí en las piezas de 01b |
| Identidad · rojo en selección, foco, acción o atención | Sí en las piezas de 01b | Sí en las piezas de 01b | Sí en las piezas de 01b | Sí en las piezas de 01b |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | Sí en el armazón | Sí en las piezas de 01b | Sí en las piezas de 01b | Sí en el armazón |
| Proyecto · datos reales y vacíos explícitos | Sí | Sí | Sí | Sí |
| Proyecto · controles con función | Sí por código | Sí por código | Sí por código | Sí por código |
| Proyecto · español neutro | Sí en los textos de 01b | Sí en los textos de 01b | Sí en los textos de 01b | Sí en los textos de 01b |
| Proyecto · roles y contraste | Sí por análisis estático. Árbol nativo sin comprobar. | Sí por análisis estático. Árbol nativo sin comprobar. | Sí por análisis estático. Árbol nativo sin comprobar. | Sí por análisis estático. Árbol nativo sin comprobar. |
| Proyecto · ≤950 líneas y sin dependencias nuevas | Sí | Sí | Sí | Sí |
