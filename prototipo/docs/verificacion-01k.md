# Verificación de escritorio · 01k

Antes del cambio, la hoja mostraba el texto de Git junto al formulario. El informe mostraba el error del motor en línea, sin tiempo ni animación de trabajo. La lista de fuentes señalaba la actividad mediante puntos, y mantenía filas de agentes que trabajaban o requerían atención. Diseño identificaba una sesión abierta como «Proyecto conectado» aunque no hubiera página. El explorador podía envolver las rutas letra por letra.

Se revisaron el código y las pruebas de cada pieza. El entorno devolvió `EPERM` al abrir un puerto de loopback para el puente de UI. **No se pudo comprobar** la interacción en el WebView real, incluidas la apariencia del selector nativo, la animación en pantalla, el foco efectivo, los gestos y la duración de navegación. «No» indica que el criterio está ausente en la pieza o corresponde a otra vista.

| Lista de la skill | Hoja | Informe | Fila en Fuentes | Diseño | Terminal |
| --- | --- | --- | --- | --- | --- |
| Sin portada, lema, tarjetas flotantes ni «Ver todos» | Sí | Sí | Sí | No, el inicio del navegador conserva su portada cuando ya hay una página abierta | Sí |
| Abre en trabajo útil | Sí | Sí | Sí | Sí | Sí |
| Ubicación y fila seleccionada reconocibles | No, hoja modal | Sí | Sí | Sí | Sí |
| Una sola acción principal con `--boton-pri` | Sí | Sí, en la vista principal | No, la acción es seleccionar la fila | Sí, en el estado sin servidor | No, el comando preparado usa un control secundario |
| Propiedades del objeto en el inspector | No, formulario de alta | Sí | Sí | Sí | No, información de sesión en su menú |
| Divisores de 1 px o cambios de superficie | Sí | Sí | Sí | Sí | Sí |
| Ajustes en ventana propia | Sí | Sí | Sí | Sí | Sí |
| Cursor de flecha en botones, pestañas y filas | Sí | Sí | Sí | Sí | Sí |
| Barras, títulos y botones sin selección de texto | Sí | Sí | Sí | Sí | Sí |
| Mensajes, rutas, errores y código seleccionables | Sí | Sí | No, la fila es un botón y delega las acciones al menú contextual | Sí | Sí |
| Sin rebote de ventana ni zoom por teclado o gesto | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Arrastre de ventana y semáforos libres | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Clic derecho con menú nativo útil | No, sin menú contextual propio | No, sin menú contextual propio | Sí | No, la vista previa gestiona su propio contexto | No, sin menú contextual propio |
| Acciones de la pieza en el menú nativo con atajos | No | No | Sí, acciones de navegación | No | No |
| Teclado con flechas, Intro, Esc, ⌘K, ⌘F y ⌘, | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Anillo de foco con `:focus-visible` | Sí | Sí | Sí | Sí | Sí |
| Selección y acentos atenuados en ventana inactiva | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Respeta tema del sistema, transparencia y movimiento reducido | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Cambio de vista sin spinner ni recarga de toda la pantalla | Sí | Sí | Sí | Sí | Sí |
| Navegación en 150 ms o menos | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| La espera aparece en su lugar | Sí | Sí | Sí | Sí | Sí |
| Atención, trabajo en curso y VERIFIED distinguibles | No, hoja de clonación | No, muestra análisis y propuesta. La verificación vive en Fases | Sí, según el estado del proyecto | No, conexión y vista previa | No, sesión manual |
| Tres estados por agente con datos reales | No, selector de agentes habilitados | No, actividad y fallos del análisis seleccionado | Sí | No, estado de conexión | No, sesión manual |
| Se ve qué pasará antes de aprobar | No, sin compuertas de fase | Sí, hay objetivo y criterios por fase | No, lleva al proyecto | Sí, confirmación existente para enviar a Fiber | No, sin compuertas de fase |
| Veredicto, evidencia y enlace directo al diff | No | No, los criterios son prospectivos | No | No | No |
| Diff con ruido separado y notas por línea | No | No | No | No | No |
| Hitos y detalle técnico bajo demanda | No, muestra progreso de Git en vivo | Sí, etapas y detalle técnico desplegable | No, delega el detalle | No, conexión y vista previa | No, salida en vivo |
| Modelo, rama o worktree, contexto y bloqueo visibles | No | No, muestra modelo y revisión cuando hay informe, y detalle de error cuando falla | No, la fila importada muestra rama y estado | No | No, muestra la carpeta |
| Distingue caché del gasto nuevo | No | No | No | No | No |
| Colores con tokens | Sí | Sí | Sí | Sí | Sí |
| Rojo reservado para selección, foco, acción o atención | Sí | Sí | Sí | Sí | Sí |
| Movimiento localizado que deja navegar | Sí | Sí | Sí | Sí | Sí |
| Interfaz de 13 px, metadatos de 11–12 px y cifras tabulares | Sí | Sí | Sí | No, los controles existentes usan tamaños mixtos | No, la salida usa el tamaño propio de la terminal |
| Datos reales o ausencia explícita | Sí | Sí | Sí | Sí | Sí |
| Controles funcionales | Sí | Sí | Sí | Sí | Sí |
| Español neutro de Costa Rica | Sí | Sí | Sí | Sí | Sí |
| Roles y contraste | Sí | Sí | Sí | Sí | Sí |
| Archivos de hasta 950 líneas y dependencias existentes | Sí | Sí | Sí | Sí | Sí |

La barra usa el porcentaje de cada etapa de Git y el motor de movimiento. El barrido corre durante una etapa sin porcentaje y el destello acompaña el cambio de decena dentro del relleno. El reloj del informe parte del inicio local del análisis y sus etapas reciben eventos del analizador. Si falla un nuevo análisis, la vista muestra el error explicable y guarda el detalle técnico en el desplegable. Los orbes usan la visibilidad de lienzo del componente existente, incluso en la lista de fuentes de Diseño.

Diseño consulta la dirección esperada con HTTP local. Usa la dirección o el puerto documentado cuando lo identifica. La selección de un proyecto importado conserva la apertura pendiente durante una acción previa. La Terminal muestra el comando editable en la carpeta del proyecto y espera una acción explícita para enviarlo al shell. Esta revisión volvió a comprobar el bloqueo de loopback con `EPERM`.
