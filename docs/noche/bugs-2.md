# AUDITORÍA DE BUGS 2 · 27 de noviembre de 2026

## Alcance y método

QA en la instancia local `http://127.0.0.1:5199/` mediante `quimera.ui_snapshot`, `ui_click`, `ui_tecla`, `ui_texto` y `ui_esperar`; revisión del código Svelte relacionado. No se crearon proyectos, tareas ni objetivos, ni se activaron agentes o misiones. `captura_pantalla` se llamó **solo** con `tipo: ventana` para «Quimera», «Safari» y «Codex»; en los tres casos devolvió que no existía ese proceso para System Events. Por ello no hay comprobación visual de píxeles, solapamientos, contraste, desbordes ni tamaño pequeño. El puente UI tampoco expone el elemento con foco ni permite redimensionar la ventana; `ui_click` no equivale necesariamente a un clic físico con `pointerdown`.

## Hallazgos

### B2-01 · Diálogos sin control de foco

- **Pasos:** Abrir «Nuevo proyecto» o «Nueva tarea» desde la barra lateral; revisar Tab, Shift+Tab y Escape. Revisar el mismo patrón en objetivo/fases y diálogos de eventos, división, memoria y diagnóstico.
- **Esperado:** el foco entra al diálogo, Tab permanece dentro y al cerrar vuelve al control de origen.
- **Obtenido:** proyecto y tarea solo escuchaban Escape en `window`; los cinco diálogos de objetivo y relacionados tampoco gestionaban foco ni Escape. El recorrido enfocaba la tarjeta, pero permitía que Tab saliera de ella. Verificado en código. Por MCP, proyecto y tarea abrieron y cerraron con Escape antes y después del cambio; el foco concreto no es observable con estas herramientas.
- **Gravedad:** media, accesibilidad y uso con teclado.
- **Estado:** **corregido sin verificar por MCP en cuanto al foco**. Se reutilizó `focoDialogo`, que tiene prueba de Tab, Escape y retorno de foco; no se añadió código de polling ni dependencia.

### B2-02 · Enter del recorrido interceptaba botones

- **Pasos:** abrir «Ver el recorrido de la app» desde la paleta, enfocar «Saltar» o «Atrás» con Tab y pulsar Enter.
- **Esperado:** se activa el botón enfocado.
- **Obtenido:** el manejador de teclado en captura avanzaba de paso ante cualquier Enter, antes de que el botón pudiera activarse. El código lo confirma. Por MCP se comprobó que el recorrido abre, avanza con flecha y cierra con Escape; el puente no confirmó la activación nativa de un botón mediante Enter.
- **Gravedad:** media.
- **Estado:** **corregido sin verificar** para Enter: el avance directo con Enter solo ocurre cuando el foco está en la tarjeta, dejando los botones con su comportamiento nativo.

### B2-03 · Tarjeta del recorrido excedía ventanas angostas

- **Pasos:** abrir el recorrido con un ancho inferior a 364 px o altura menor que su contenido.
- **Esperado:** la tarjeta permanece dentro de la ventana y su contenido se puede recorrer.
- **Obtenido:** el ancho y los cálculos de posición usaban 340 px fijos; no había límite de altura. Hallazgo de código; el MCP no ofrece redimensionado ni captura funcional.
- **Gravedad:** media en ventana pequeña.
- **Estado:** **corregido sin verificar**. El ancho y la posición usan el espacio disponible; la altura máxima permite desplazamiento interno.

### B2-04 · Capas de diálogos, menús y tarjeta del escritorio

- **Pasos:** abrir proyecto y tarea con el área de trabajo visible; repetir tras minimizarla y con Navegador y Notas rápidas abiertos. Abrir paleta, menú «Añadir panel» y recorrido.
- **Esperado:** cada diálogo o menú queda por encima de ventanas flotantes y de «Escritorio de Quimera».
- **Obtenido:** el MCP enumera proyecto y tarea al abrirlos en los estados probados, y sus controles responden a Escape. `Portal.svelte` los mueve a `#app`; el código asigna `z-index` 50–1000 a los diálogos y 10+ a las ventanas. **No se pudo observar visualmente qué elemento queda encima**, pues falló la captura de ventana. El menú «Añadir panel» es local a la barra con `z-index: 45`; abrió desde el área visible y mostró diez opciones. Con todas las ventanas minimizadas, `ui_snapshot` mostró el botón, pero `ui_click` devolvió HTTP 400 («referencia ... ya no está visible») dos veces. Al restaurar el área, abrió. Esto podría indicar una obstrucción real o una limitación del puente.
- **Gravedad:** alta para el fallo reportado si persiste; media para el lanzador minimizado.
- **Estado:** **pendiente** de prueba visual con captura de una ventana reconocida y clic físico. No se alteró `Portal.svelte` porque la evidencia disponible no demuestra que falle.

## Recorrido adicional

| Área | Comprobación por MCP | Resultado / límite |
| --- | --- | --- |
| Proyecto | Abrir desde la barra y desde la paleta; Escape | Abre y cierra. No se envió el formulario. |
| Tarea | Abrir en un proyecto y cerrar con Escape | Abre y cierra. No se creó misión. |
| Paleta | Abrir, seleccionar «Nuevo proyecto» y recorrido | Ambas acciones abren su interfaz. No se verificó clic fuera: el puente no garantiza `pointerdown`. |
| Añadir panel | Abrir y revisar opciones; Escape | Diez opciones presentes y Escape cierra en el área visible. Con todo minimizado, `ui_click` falló como se describe en B2-04. |
| Ventanas | Abrir Navegador y Notas rápidas, minimizar todas y restaurar el área | Las transiciones aparecen en `ui_snapshot`; no hay prueba visual del apilado. |
| Recorrido | Abrir, avanzar con flecha y cerrar con Escape | Responde. Objetivo/fases y menú de tarea no se abrieron por falta de una tarea existente accesible; no se crearon datos para forzar el caso. |
| Tema | Cambiar oscuro → claro → oscuro | El control cambió su etiqueta según el estado. No hay captura para evaluar apariencia. |
| Navegador | Abrir el panel y revisar sus controles | Dirección presente; navegación y duplicación deshabilitadas sin página. No se hizo solicitud de red. |
| Resto de la interfaz | Código relacionado y controles visibles | Sin un recorrido visual ni redimensionado por MCP no se pueden certificar solapamientos, desbordes, botones fuera de vista o contraste. |

## Validación

- `bun test src`: 289 pruebas correctas, 0 fallos.
- `bun run check`: 0 errores y 0 avisos; ningún archivo supera 950 líneas.
- No se tocó Rust ni `fiber-rs/src/isolation`; no correspondía ejecutar Cargo.
- Duda pendiente: identificar el nombre real del proceso de la ventana que muestra la instancia local o habilitar una captura de ventana reconocida para cerrar B2-04 y verificar ventana pequeña, foco visible y colores.
