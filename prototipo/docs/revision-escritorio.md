# Revisión de escritorio de Quimera

Brief 28 · 7 de diciembre de 2026

## Los diez problemas de mayor impacto

1. La barra de título y las herramientas viven en dos bandas. La ventana conserva los semáforos del sistema, pero la barra de Quimera carece de zonas de arrastre.
2. La navegación agrupa muchas herramientas como destinos. Los proyectos fijados ya tienen filas, pero faltan la lista de fuentes principal y un grupo de capacidades con estado.
3. Falta un inspector común. El contrato de fase, el contexto de la tarea y las propiedades del objeto se reparten entre pestañas, tarjetas y paneles locales.
4. Falta un menú nativo completo. Los menús contextuales existentes se dibujan dentro del WebView y los aceleradores no comparten catálogo.
5. Ajustes y Consumo ocupan destinos de la ventana principal. Abrirlos hace perder de vista el trabajo activo.
6. Hoy ya tiene los tres grupos de una cola de atención, pero sus tarjetas de calma y la aprobación directa de fila debilitan la prioridad de la decisión.
7. El veredicto existe en Evidencia, separado de Cambios. El diff ya contrae los generados y acepta notas por línea. Aún falta seleccionar el alcance de revisión y priorizar los cambios de lógica.
8. Agentes muestra detección de proveedores y Hoy cuenta agentes activos. Falta identificar por agente quién trabaja, quién está en reposo y quién requiere atención.
9. La lista de proyectos, el coordinador, Skills y Consumo todavía usan tarjetas apiladas para funciones que pueden vivir en filas y divisores.
10. La navegación por puntero usa fundidos o desplazamientos de 280 ms y algunas vistas muestran una carga al importar. Las señales de puntero, selección y foco también estaban repartidas entre estilos locales.

Revisión del código y de los estados definidos en el worktree. Las referencias ADE se toman de la investigación local `ades/para-quimera.md` y `ades/comparativa.md`. Los enlaces llevan a los archivos revisados y muestran la línea de referencia. «No se pudo comprobar por código» indica que hace falta observar el WebView o que el criterio se comprueba desde otro flujo.

## Login

**Datos.** Sesión y estado OAuth de GitHub desde authFde. El diagrama del encargo 27 pertenece a la identidad del acceso.

**Referente ADE.** Windsurf / Devin Desktop. La comparativa documenta sus fricciones de onboarding. Sirve para limitar el acceso a la autenticación real, con salida del flujo visible.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | Cumple | [`LoginFdeEscritorio.svelte:18`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L18) | El acceso muestra un formulario de autenticación, sin tarjetas promocionales en el flujo principal. |
| Estructura · abre en trabajo útil | Cumple | [`LoginFdeEscritorio.svelte:25`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L25) | Abrir directamente en la acción de autenticación mientras no haya sesión. |
| Estructura · ubicación y fila seleccionada | No se pudo comprobar por código | [`LoginFdeEscritorio.svelte:18`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L18) | La lista de fuentes aparece al iniciar sesión. |
| Estructura · una primaria con `--boton-pri` | Cumple | [`LoginFdeEscritorio.svelte:25`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L25) | Conservar Continuar con GitHub como primaria y el portal como secundaria. |
| Estructura · propiedades en inspector | No se pudo comprobar por código | [`LoginFdeEscritorio.svelte:18`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L18) | La autenticación no selecciona objetos de trabajo. |
| Estructura · divisores o superficies | Cumple | [`LoginFdeEscritorio.svelte:41`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L41) | Conservar la separación de las dos superficies por borde. |
| Estructura · Ajustes en ventana propia | No se pudo comprobar por código | [`App.svelte:140`](../src/App.svelte#L140) | Ajustes no está disponible durante el acceso. Comprobar su ubicación después de iniciar sesión. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`app.css:302`](../src/app.css#L302) | Los bloques útiles declaran selección de texto. Probar arrastre y ⌘C con contenido real. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No se pudo comprobar por código | [`LoginFdeEscritorio.svelte:18`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L18) | Este flujo no contiene filas u objetos de trabajo. Comprobar el menú de edición si el acceso incorpora campos. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`lib.rs:49`](../src-tauri/src/lib.rs#L49) | El arranque no configura un menú nativo de comandos de vista. Integrarlos con sus aceleradores. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`LoginFdeEscritorio.svelte:25`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L25) | Mantener Tab, activación del botón y cancelación. Revisar el retorno de foco desde OAuth. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No se pudo comprobar por código | [`LoginFdeEscritorio.svelte:25`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L25) | Medir el retorno de OAuth y la apertura de la primera vista. |
| Velocidad · navegación ≤150 ms | No cumple | [`LoginFdeEscritorio.svelte:19`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L19) | Reservar el momento del motor para la entrada a sesión. Medir los fotogramas en WebKit. |
| Velocidad · carga localizada | Cumple | [`LoginFdeEscritorio.svelte:29`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L29) | Mantener espera y cancelación junto al botón. |
| ADE · decisión, ejecución y VERIFIED a primera vista | No se pudo comprobar por código | [`navegacionModelo.ts:6`](../src/lib/shell/navegacionModelo.ts#L6) | La cola transversal se revisa en Hoy. Comprobar si este flujo debe destacar una decisión sin duplicar la bandeja. |
| ADE · tres estados reales por agente | No se pudo comprobar por código | [`RegistroAgentes.svelte:23`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L23) | El estado de cada corrida se verifica en Hoy y Agentes. Comprobar si hace falta exponerlo en este flujo. |
| ADE · ver qué se hará o cambió antes de aprobar | No se pudo comprobar por código | [`FasesResumen.svelte:229`](../src/lib/modulos/persistente/FasesResumen.svelte#L229) | El control de compuerta se revisa en Fases. Determinar si este flujo muestra aprobaciones propias. |
| ADE · veredicto, criterios, evidencia y salto al diff | No se pudo comprobar por código | [`FasesResumen.svelte:299`](../src/lib/modulos/persistente/FasesResumen.svelte#L299) | El contrato de verificación se revisa en Fases y Cambios. Comprobar si procede un enlace contextual. |
| ADE · separar ruido y devolver notas por línea | No se pudo comprobar por código | [`DiffTarea.svelte:109`](../src/lib/modulos/proyecto/DiffTarea.svelte#L109) | El editor de notas y su envío se revisan en Cambios. Comprobar si este flujo presenta un parche. |
| ADE · hitos y traza completa bajo demanda | No se pudo comprobar por código | [`ActividadEnVivo.svelte:185`](../src/lib/modulos/persistente/ActividadEnVivo.svelte#L185) | La traza de corridas se revisa en Fases. Comprobar si este flujo consume eventos técnicos. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No se pudo comprobar por código | [`FasesResumen.svelte:256`](../src/lib/modulos/persistente/FasesResumen.svelte#L256) | Modelo, rama y bloqueo son campos de la tarea. Este flujo necesita confirmación de alcance antes de incorporar ese contexto. |
| ADE · caché y gasto nuevo distinguidos | No se pudo comprobar por código | [`PanelConsumo.svelte:34`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L34) | La separación de caché se revisa en Consumo. Comprobar integración si la vista presenta uso. |
| Identidad · colores con tokens | No se pudo comprobar por código | [`app.css:57`](../src/app.css#L57) | Usar los tokens del tema y comprobar fondos, estados locales y estilos de íconos en la vista renderizada. |
| Identidad · rojo para acciones, selección, foco y atención | No cumple | [`LoginFdeEscritorio.svelte:41`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L41) | Reducir el color de marca en el fondo de la identidad si compite con la acción. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`LoginFdeEscritorio.svelte:12`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L12) | Medir el diagrama del encargo 27 en el Mac de Jared. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | No cumple | [`LoginFdeEscritorio.svelte:48`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L48) | Reservar el tamaño expresivo para la ilustración. Compactar el formulario si hace falta. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`LoginFdeEscritorio.svelte:5`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L5) | Mantener la sesión y los errores registrados por authFde. |
| Proyecto · controles funcionales | Cumple | [`LoginFdeEscritorio.svelte:25`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L25) | El botón inicia OAuth. Cancelar y portal tienen manejadores. |
| Proyecto · español neutro de Costa Rica | Cumple | [`LoginFdeEscritorio.svelte:10`](../src/lib/modulos/trabajos/LoginFdeEscritorio.svelte#L10) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

## Hoy

**Datos.** Tareas, proyectos, corridas activas y bitácora del motor. En calma también se consultan llamadas registradas.

**Referente ADE.** Paradev. Su Attention Queue reúne decisiones, bloqueos y cierres. Quimera ya tiene tres grupos y un salto a la próxima tarea con ⌘⇧J.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | No cumple | [`Hoy.svelte:205`](../src/lib/modulos/hoy/Hoy.svelte#L205) | El estado en calma usa tarjetas. Integrar proyectos recientes, cierre y consumo en filas. |
| Estructura · abre en trabajo útil | Cumple | [`Hoy.svelte:262`](../src/lib/modulos/hoy/Hoy.svelte#L262) | Conservar la cola y el resumen real cuando está vacía. |
| Estructura · ubicación y fila seleccionada | Cumple | [`Hoy.svelte:89`](../src/lib/modulos/hoy/Hoy.svelte#L89) | La selección de Terminadas hoy abre y enfoca su grupo. |
| Estructura · una primaria con `--boton-pri` | Cumple | [`Hoy.svelte:174`](../src/lib/modulos/hoy/Hoy.svelte#L174) | Nuevo proyecto es la única primaria de la barra. Mantener actualizar y consumo en segundo plano. |
| Estructura · propiedades en inspector | No cumple | [`Hoy.svelte:278`](../src/lib/modulos/hoy/Hoy.svelte#L278) | La acción de fila y el detalle viven en lugares distintos. Mostrar la decisión en el inspector. |
| Estructura · divisores o superficies | No cumple | [`Hoy.svelte:213`](../src/lib/modulos/hoy/Hoy.svelte#L213) | Usar divisores de 1 px también en el resumen en calma. |
| Estructura · Ajustes en ventana propia | No cumple | [`navegacionModelo.ts:44`](../src/lib/shell/navegacionModelo.ts#L44) | Ajustes está en Cuenta y uso. Abrirlo en ventana propia con ⌘,. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`app.css:302`](../src/app.css#L302) | Los bloques útiles declaran selección de texto. Probar arrastre y ⌘C con contenido real. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No cumple | [`MenuTarea.svelte:102`](../src/lib/shell/MenuTarea.svelte#L102) | El menú de filas que existe es DOM. Montar el catálogo de acciones en un menú contextual nativo para las entidades de esta vista. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`lib.rs:49`](../src-tauri/src/lib.rs#L49) | El arranque no configura un menú nativo de comandos de vista. Integrarlos con sus aceleradores. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`Hoy.svelte:270`](../src/lib/modulos/hoy/Hoy.svelte#L270) | Hay navegación de filas y ⌘⇧J global. Completar búsqueda en la vista y acceso nativo. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No se pudo comprobar por código | [`Hoy.svelte:189`](../src/lib/modulos/hoy/Hoy.svelte#L189) | Hay estado inicial de carga. Distinguir arranque frío y retorno con datos. |
| Velocidad · navegación ≤150 ms | No cumple | [`SuperficieSeccion.svelte:17`](../src/lib/shell/SuperficieSeccion.svelte#L17), [`movimientoModelo.ts:2`](../src/lib/ui/movimiento/movimientoModelo.ts#L2) | La entrada común por puntero usa control de 280 ms. Reducir navegación frecuente tras medir el WebView. |
| Velocidad · carga localizada | Cumple | [`Hoy.svelte:194`](../src/lib/modulos/hoy/Hoy.svelte#L194) | El error conserva datos y ofrece reintento local. |
| ADE · decisión, ejecución y VERIFIED a primera vista | Cumple | [`Hoy.svelte:262`](../src/lib/modulos/hoy/Hoy.svelte#L262) | Los tres grupos provienen de tareas, estados de fases y cierres ordenados. |
| ADE · tres estados reales por agente | No cumple | [`Hoy.svelte:103`](../src/lib/modulos/hoy/Hoy.svelte#L103) | Se sabe cuántos trabajan. Mostrar por agente los tres estados y tratar «sin actualizar» como falta de dato. |
| ADE · ver qué se hará o cambió antes de aprobar | No cumple | [`Hoy.svelte:278`](../src/lib/modulos/hoy/Hoy.svelte#L278) | La casilla puede autorizar una fase sin abrir sus criterios. Mostrar la consigna y el alcance antes de confirmar. |
| ADE · veredicto, criterios, evidencia y salto al diff | No cumple | [`Hoy.svelte:285`](../src/lib/modulos/hoy/Hoy.svelte#L285) | El aviso señala auditoría incompleta. Enlazar a criterios, evidencia y cambio. |
| ADE · separar ruido y devolver notas por línea | No se pudo comprobar por código | [`DiffTarea.svelte:109`](../src/lib/modulos/proyecto/DiffTarea.svelte#L109) | El editor de notas y su envío se revisan en Cambios. Comprobar si este flujo presenta un parche. |
| ADE · hitos y traza completa bajo demanda | No se pudo comprobar por código | [`ActividadEnVivo.svelte:185`](../src/lib/modulos/persistente/ActividadEnVivo.svelte#L185) | La traza de corridas se revisa en Fases. Comprobar si este flujo consume eventos técnicos. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No cumple | [`Hoy.svelte:291`](../src/lib/modulos/hoy/Hoy.svelte#L291) | La fase se identifica sin mostrar siempre agente, contexto y rama. |
| ADE · caché y gasto nuevo distinguidos | No cumple | [`Hoy.svelte:251`](../src/lib/modulos/hoy/Hoy.svelte#L251) | El resumen de llamadas carece de desglose de caché. Abrir el detalle desde la barra de estado. |
| Identidad · colores con tokens | No se pudo comprobar por código | [`app.css:57`](../src/app.css#L57) | Hay valores de color locales o valores literales en superficies compartidas. Revisarlos con sus usos y el contraste antes de tokenizar. |
| Identidad · rojo para acciones, selección, foco y atención | Cumple | [`Hoy.svelte:278`](../src/lib/modulos/hoy/Hoy.svelte#L278) | Los acentos en las filas indican atención y progreso. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`Hoy.svelte:270`](../src/lib/modulos/hoy/Hoy.svelte#L270) | Medir acordeones y cambios de foco con movimiento reducido. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | Cumple | [`Hoy.svelte:331`](../src/lib/modulos/hoy/Hoy.svelte#L331) | Las filas, metadatos y contadores usan la escala de escritorio. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`Hoy.svelte:55`](../src/lib/modulos/hoy/Hoy.svelte#L55) | Usar cierres fechados y reportar los que carecen de fecha. |
| Proyecto · controles funcionales | Cumple | [`Hoy.svelte:174`](../src/lib/modulos/hoy/Hoy.svelte#L174) | Actualizar, consumo y nueva tarea tienen acciones reales. |
| Proyecto · español neutro de Costa Rica | Cumple | [`Hoy.svelte:174`](../src/lib/modulos/hoy/Hoy.svelte#L174) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

El grupo plegable «Terminadas hoy» muestra todos los cierres del día al abrirse y conserva el acceso desde la navegación. «Ver todos» en Actividad y «Ver todos los tipos» en Rankings restablecen filtros locales en estados vacíos y se conservaron. [Hoy.svelte:53](../src/lib/modulos/hoy/Hoy.svelte#L53), [Actividad.svelte:91](../src/lib/shell/Actividad.svelte#L91), [RankingsBiblioteca.svelte:314](../src/lib/modulos/skills/RankingsBiblioteca.svelte#L314).

## Proyectos · lista

**Datos.** Proyectos y tareas visibles del estado, búsqueda local y avances de fases.

**Referente ADE.** OpenAI Codex. Su lista por repositorio e hilo mantiene ubicación y contexto. Aquí la lista ya ofrece búsqueda y filas navegables.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | No cumple | [`Lista.svelte:128`](../src/lib/modulos/proyecto/Lista.svelte#L128) | Las métricas y la lista se envuelven en tarjetas. Favorecer una tabla densa con conteos en cabecera. |
| Estructura · abre en trabajo útil | Cumple | [`Lista.svelte:135`](../src/lib/modulos/proyecto/Lista.svelte#L135) | Abre lista, pendientes o estado de carga y error. |
| Estructura · ubicación y fila seleccionada | Cumple | [`Lista.svelte:171`](../src/lib/modulos/proyecto/Lista.svelte#L171) | El panel trabaja dentro de Proyectos y conserva el foco de fila al navegar. |
| Estructura · una primaria con `--boton-pri` | Cumple | [`Lista.svelte:114`](../src/lib/modulos/proyecto/Lista.svelte#L114) | Mantener Nuevo proyecto como primaria. |
| Estructura · propiedades en inspector | No cumple | [`Lista.svelte:177`](../src/lib/modulos/proyecto/Lista.svelte#L177) | Abrir cambia a la vista del proyecto. Ofrecer propiedades en inspector con la selección. |
| Estructura · divisores o superficies | No cumple | [`Lista.svelte:134`](../src/lib/modulos/proyecto/Lista.svelte#L134) | La división de área principal depende de tarjetas. |
| Estructura · Ajustes en ventana propia | No cumple | [`navegacionModelo.ts:44`](../src/lib/shell/navegacionModelo.ts#L44) | Ajustes está en Cuenta y uso. Abrirlo en ventana propia con ⌘,. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`app.css:302`](../src/app.css#L302) | Los bloques útiles declaran selección de texto. Probar arrastre y ⌘C con contenido real. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No cumple | [`Lista.svelte:181`](../src/lib/modulos/proyecto/Lista.svelte#L181) | El clic derecho abre el componente de menú propio. Reusar acciones con menú nativo. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`lib.rs:49`](../src-tauri/src/lib.rs#L49) | El arranque no configura un menú nativo de comandos de vista. Integrarlos con sus aceleradores. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`Lista.svelte:112`](../src/lib/modulos/proyecto/Lista.svelte#L112) | Buscar y navegar filas funciona localmente. Integrar comandos con menú nativo. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No se pudo comprobar por código | [`Lista.svelte:139`](../src/lib/modulos/proyecto/Lista.svelte#L139) | Medir carga fría y retorno desde un proyecto. |
| Velocidad · navegación ≤150 ms | No cumple | [`SuperficieSeccion.svelte:17`](../src/lib/shell/SuperficieSeccion.svelte#L17), [`movimientoModelo.ts:2`](../src/lib/ui/movimiento/movimientoModelo.ts#L2) | La entrada común por puntero usa control de 280 ms. Reducir navegación frecuente tras medir el WebView. |
| Velocidad · carga localizada | Cumple | [`Lista.svelte:132`](../src/lib/modulos/proyecto/Lista.svelte#L132) | Los errores se muestran con datos anteriores o reintento. |
| ADE · decisión, ejecución y VERIFIED a primera vista | No cumple | [`Lista.svelte:128`](../src/lib/modulos/proyecto/Lista.svelte#L128) | Expone pendientes pero falta un estado global de las filas que preserve en curso y verificación. |
| ADE · tres estados reales por agente | No se pudo comprobar por código | [`RegistroAgentes.svelte:23`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L23) | El estado de cada corrida se verifica en Hoy y Agentes. Comprobar si hace falta exponerlo en este flujo. |
| ADE · ver qué se hará o cambió antes de aprobar | No se pudo comprobar por código | [`FasesResumen.svelte:229`](../src/lib/modulos/persistente/FasesResumen.svelte#L229) | El control de compuerta se revisa en Fases. Determinar si este flujo muestra aprobaciones propias. |
| ADE · veredicto, criterios, evidencia y salto al diff | No cumple | [`Lista.svelte:154`](../src/lib/modulos/proyecto/Lista.svelte#L154) | Dar acceso a evidencia desde un resultado de tarea verificada. |
| ADE · separar ruido y devolver notas por línea | No se pudo comprobar por código | [`DiffTarea.svelte:109`](../src/lib/modulos/proyecto/DiffTarea.svelte#L109) | El editor de notas y su envío se revisan en Cambios. Comprobar si este flujo presenta un parche. |
| ADE · hitos y traza completa bajo demanda | No se pudo comprobar por código | [`ActividadEnVivo.svelte:185`](../src/lib/modulos/persistente/ActividadEnVivo.svelte#L185) | La traza de corridas se revisa en Fases. Comprobar si este flujo consume eventos técnicos. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No cumple | [`Lista.svelte:178`](../src/lib/modulos/proyecto/Lista.svelte#L178) | Mostrar rama o worktree en el inspector de cada selección. |
| ADE · caché y gasto nuevo distinguidos | No se pudo comprobar por código | [`PanelConsumo.svelte:34`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L34) | La separación de caché se revisa en Consumo. Comprobar integración si la vista presenta uso. |
| Identidad · colores con tokens | No se pudo comprobar por código | [`app.css:57`](../src/app.css#L57) | Usar los tokens del tema y comprobar fondos, estados locales y estilos de íconos en la vista renderizada. |
| Identidad · rojo para acciones, selección, foco y atención | No se pudo comprobar por código | [`app.css:74`](../src/app.css#L74) | Comprobar jerarquía del acento sobre controles y estados en claro y oscuro. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`movimientoModelo.ts:2`](../src/lib/ui/movimiento/movimientoModelo.ts#L2) | Comprobar en el WebView que las animaciones expresivas del flujo no dificultan operar los controles. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | Cumple | [`Lista.svelte:212`](../src/lib/modulos/proyecto/Lista.svelte#L212) | La lista tiene filas y foco compactos. Verificar alineación con valores largos. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`Lista.svelte:128`](../src/lib/modulos/proyecto/Lista.svelte#L128) | Conteos derivados del motor y estado de carga. |
| Proyecto · controles funcionales | Cumple | [`Lista.svelte:177`](../src/lib/modulos/proyecto/Lista.svelte#L177) | Abrir, filtrar y menú tienen destinos. |
| Proyecto · español neutro de Costa Rica | Cumple | [`Lista.svelte:112`](../src/lib/modulos/proyecto/Lista.svelte#L112) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

## Proyectos · vista de proyecto

**Datos.** Objetivo, fases, pendientes, notas, metadatos Git y preparación real del repositorio.

**Referente ADE.** Conductor. Su workspace conserva el contexto del proyecto, con cambios y comprobaciones a la derecha. El tablero de Quimera ya tiene una lateral de notas.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | Cumple | [`TableroProyecto.svelte:220`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L220) | Conserva el tablero de tareas agrupadas aprobado. |
| Estructura · abre en trabajo útil | Cumple | [`TableroProyecto.svelte:227`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L227) | Entra a tareas y pendientes del proyecto. |
| Estructura · ubicación y fila seleccionada | Cumple | [`TableroProyecto.svelte:220`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L220) | El título viene del proyecto en la barra de Proyecto. |
| Estructura · una primaria con `--boton-pri` | No cumple | [`TableroProyecto.svelte:337`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L337) | Hay acciones de tarea y notas en distintas superficies. Mantener una primaria de proyecto visible. |
| Estructura · propiedades en inspector | No cumple | [`TableroProyecto.svelte:337`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L337) | La lateral contiene notas y pendientes, sin contrato de la fila seleccionada. |
| Estructura · divisores o superficies | Cumple | [`TableroProyecto.svelte:337`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L337) | Las columnas son áreas de trabajo y apoyo diferenciadas. |
| Estructura · Ajustes en ventana propia | No cumple | [`navegacionModelo.ts:44`](../src/lib/shell/navegacionModelo.ts#L44) | Ajustes está en Cuenta y uso. Abrirlo en ventana propia con ⌘,. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`app.css:302`](../src/app.css#L302) | Los bloques útiles declaran selección de texto. Probar arrastre y ⌘C con contenido real. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No cumple | [`TableroProyecto.svelte:398`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L398) | Acciones de fila en summary propio. Llevar el mismo catálogo al menú nativo. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`lib.rs:49`](../src-tauri/src/lib.rs#L49) | El arranque no configura un menú nativo de comandos de vista. Integrarlos con sus aceleradores. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`TableroProyecto.svelte:227`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L227) | Revisar flechas y retorno al mismo punto después de abrir la tarea. Integrar ⌘F. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No se pudo comprobar por código | [`TableroProyecto.svelte:218`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L218) | Medir carga fría del proyecto y aceptación de datos previos. |
| Velocidad · navegación ≤150 ms | No cumple | [`TableroProyecto.svelte:51`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L51) | Acotar las transiciones de navegación sin cambiar el resorte de interacciones locales. |
| Velocidad · carga localizada | Cumple | [`TableroProyecto.svelte:218`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L218) | Los errores de acción tienen detalle en el tablero. |
| ADE · decisión, ejecución y VERIFIED a primera vista | Cumple | [`TableroProyecto.svelte:227`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L227) | La lista usa estados de tareas y fases registrados. |
| ADE · tres estados reales por agente | No se pudo comprobar por código | [`RegistroAgentes.svelte:23`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L23) | El estado de cada corrida se verifica en Hoy y Agentes. Comprobar si hace falta exponerlo en este flujo. |
| ADE · ver qué se hará o cambió antes de aprobar | Cumple | [`TableroProyecto.svelte:302`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L302) | Mostrar el diagnóstico y conservar la acción de recuperar por fase. |
| ADE · veredicto, criterios, evidencia y salto al diff | No cumple | [`TableroProyecto.svelte:302`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L302) | Llevar al veredicto antes del cambio desde el estado de fase. |
| ADE · separar ruido y devolver notas por línea | No se pudo comprobar por código | [`DiffTarea.svelte:109`](../src/lib/modulos/proyecto/DiffTarea.svelte#L109) | El editor de notas y su envío se revisan en Cambios. Comprobar si este flujo presenta un parche. |
| ADE · hitos y traza completa bajo demanda | No se pudo comprobar por código | [`ActividadEnVivo.svelte:185`](../src/lib/modulos/persistente/ActividadEnVivo.svelte#L185) | La traza de corridas se revisa en Fases. Comprobar si este flujo consume eventos técnicos. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No cumple | [`TableroProyecto.svelte:337`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L337) | Agrupar rama, entorno, progreso y bloqueo en el inspector seleccionado. |
| ADE · caché y gasto nuevo distinguidos | No se pudo comprobar por código | [`PanelConsumo.svelte:34`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L34) | La separación de caché se revisa en Consumo. Comprobar integración si la vista presenta uso. |
| Identidad · colores con tokens | No se pudo comprobar por código | [`app.css:57`](../src/app.css#L57) | Usar los tokens del tema y comprobar fondos, estados locales y estilos de íconos en la vista renderizada. |
| Identidad · rojo para acciones, selección, foco y atención | No se pudo comprobar por código | [`app.css:74`](../src/app.css#L74) | Comprobar jerarquía del acento sobre controles y estados en claro y oscuro. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`movimientoModelo.ts:2`](../src/lib/ui/movimiento/movimientoModelo.ts#L2) | Comprobar en el WebView que las animaciones expresivas del flujo no dificultan operar los controles. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | Cumple | [`TableroProyecto.svelte:381`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L381) | Las filas tienen densidad y tipografía del sistema. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`TableroProyecto.svelte:16`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L16) | Las filas vienen de tareasVisibles y datos persistidos. |
| Proyecto · controles funcionales | Cumple | [`TableroProyecto.svelte:169`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L169) | Actualizar y recuperar llaman servicios existentes. |
| Proyecto · español neutro de Costa Rica | Cumple | [`TableroProyecto.svelte:218`](../src/lib/modulos/proyecto/TableroProyecto.svelte#L218) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

## Tarea · Fases

**Datos.** Estado persistido por fase, evidencia, corridas, consignas y criterios del auditor.

**Referente ADE.** Augment Intent. El Living Spec ancla objetivo, verificación y compuerta. Kiro Reviewer aporta otro referente para la auditoría previa al PR.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | Cumple | [`FasesResumen.svelte:181`](../src/lib/modulos/persistente/FasesResumen.svelte#L181) | Abre el plan de fases con sus estados. |
| Estructura · abre en trabajo útil | Cumple | [`FasesResumen.svelte:209`](../src/lib/modulos/persistente/FasesResumen.svelte#L209) | Selecciona una fase sobre el trabajo persistido. |
| Estructura · ubicación y fila seleccionada | Cumple | [`FasesResumen.svelte:213`](../src/lib/modulos/persistente/FasesResumen.svelte#L213) | Identifica la fase expandida y la pestaña de tarea. |
| Estructura · una primaria con `--boton-pri` | No cumple | [`FasesResumen.svelte:229`](../src/lib/modulos/persistente/FasesResumen.svelte#L229) | Hay acciones contextuales junto a las de la barra de la tarea. Priorizar una según la compuerta. |
| Estructura · propiedades en inspector | No cumple | [`FasesResumen.svelte:256`](../src/lib/modulos/persistente/FasesResumen.svelte#L256) | El contrato está repartido entre Actividad, Consigna y Evidencia en el centro. |
| Estructura · divisores o superficies | No cumple | [`FasesResumen.svelte:351`](../src/lib/modulos/persistente/FasesResumen.svelte#L351) | Las fases todavía usan grupos de tarjetas. Mantener la estructura aprobada hasta diseñar el inspector. |
| Estructura · Ajustes en ventana propia | No cumple | [`navegacionModelo.ts:44`](../src/lib/shell/navegacionModelo.ts#L44) | Ajustes está en Cuenta y uso. Abrirlo en ventana propia con ⌘,. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`FasesResumen.svelte:308`](../src/lib/modulos/persistente/FasesResumen.svelte#L308), [`ActividadEnVivo.svelte:226`](../src/lib/modulos/persistente/ActividadEnVivo.svelte#L226), [`app.css:302`](../src/app.css#L302) | El error, la salida y la traza se renderizan en pre seleccionable con regla WebKit. Falta comprobar arrastre y ⌘C en el puente real. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No cumple | [`MenuTarea.svelte:102`](../src/lib/shell/MenuTarea.svelte#L102) | El menú de filas que existe es DOM. Montar el catálogo de acciones en un menú contextual nativo para las entidades de esta vista. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`lib.rs:49`](../src-tauri/src/lib.rs#L49) | El arranque no configura un menú nativo de comandos de vista. Integrarlos con sus aceleradores. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`FasesResumen.svelte:213`](../src/lib/modulos/persistente/FasesResumen.svelte#L213) | Hay navegación entre fases y retorno al cerrar la revisión. Completar búsqueda y atajos de decisión. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No cumple | [`FasesResumen.svelte:300`](../src/lib/modulos/persistente/FasesResumen.svelte#L300) | La primera apertura de revisión muestra carga local. |
| Velocidad · navegación ≤150 ms | No se pudo comprobar por código | [`FasesResumen.svelte:132`](../src/lib/modulos/persistente/FasesResumen.svelte#L132) | Medir selección de fase con y sin teclado. |
| Velocidad · carga localizada | Cumple | [`FasesResumen.svelte:317`](../src/lib/modulos/persistente/FasesResumen.svelte#L317) | Evidencia y reintento se resuelven en la fase. |
| ADE · decisión, ejecución y VERIFIED a primera vista | Cumple | [`FasesResumen.svelte:351`](../src/lib/modulos/persistente/FasesResumen.svelte#L351) | Estados de aprobación, corrida, fallo y verificación tienen texto y apariencia propios. |
| ADE · tres estados reales por agente | No cumple | [`FasesResumen.svelte:251`](../src/lib/modulos/persistente/FasesResumen.svelte#L251) | La actividad es por corrida. Consolidar estado por agente y papel. |
| ADE · ver qué se hará o cambió antes de aprobar | Cumple | [`FasesResumen.svelte:229`](../src/lib/modulos/persistente/FasesResumen.svelte#L229) | La compuerta muestra requisitos y evidencia con destino de revisión. |
| ADE · veredicto, criterios, evidencia y salto al diff | No cumple | [`FasesResumen.svelte:320`](../src/lib/modulos/persistente/FasesResumen.svelte#L320) | Hay veredicto y evidencia, pero están en una pestaña aparte y el acceso a Cambios sigue disponible antes. |
| ADE · separar ruido y devolver notas por línea | No cumple | [`FasesResumen.svelte:290`](../src/lib/modulos/persistente/FasesResumen.svelte#L290) | La vista local muestra parches. Abrir su línea en Cambios con clasificación y notas. |
| ADE · hitos y traza completa bajo demanda | Cumple | [`FasesResumen.svelte:251`](../src/lib/modulos/persistente/FasesResumen.svelte#L251) | Actividad resume pasos. Evidencia lleva al registro crudo. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No cumple | [`FasesResumen.svelte:256`](../src/lib/modulos/persistente/FasesResumen.svelte#L256) | Consigna, ejecución y diagnóstico están repartidos. Anclar modelo, rama, contexto y bloqueo. |
| ADE · caché y gasto nuevo distinguidos | No se pudo comprobar por código | [`FasesResumen.svelte:330`](../src/lib/modulos/persistente/FasesResumen.svelte#L330) | Revisar si los campos de caché están disponibles en el panel de uso para todas las corridas. |
| Identidad · colores con tokens | No se pudo comprobar por código | [`app.css:57`](../src/app.css#L57) | Usar los tokens del tema y comprobar fondos, estados locales y estilos de íconos en la vista renderizada. |
| Identidad · rojo para acciones, selección, foco y atención | Cumple | [`FasesResumen.svelte:351`](../src/lib/modulos/persistente/FasesResumen.svelte#L351) | Los colores de estado acompañan etiquetas. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`movimientoModelo.ts:2`](../src/lib/ui/movimiento/movimientoModelo.ts#L2) | Comprobar en el WebView que las animaciones expresivas del flujo no dificultan operar los controles. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | Cumple | [`FasesResumen.svelte:343`](../src/lib/modulos/persistente/FasesResumen.svelte#L343) | Cabecera, pasos y controles usan escalas de la tarea. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`FasesResumen.svelte:320`](../src/lib/modulos/persistente/FasesResumen.svelte#L320) | Los datos faltantes y veredictos pendientes tienen salida explícita. |
| Proyecto · controles funcionales | Cumple | [`FasesResumen.svelte:317`](../src/lib/modulos/persistente/FasesResumen.svelte#L317) | Actualizar evidencia vuelve a leer la corrida. |
| Proyecto · español neutro de Costa Rica | Cumple | [`FasesResumen.svelte:181`](../src/lib/modulos/persistente/FasesResumen.svelte#L181) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

## Tarea · chat

**Datos.** Mensajes locales de la tarea, contexto real, confirmaciones de acciones y solicitudes en cola.

**Referente ADE.** Claude Code Desktop. Su transcripción ofrece niveles de verbosidad y paneles de traza. Aquí el chat ya separa conversación de evidencia técnica.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | Cumple | [`ListaMensajes.svelte:101`](../src/lib/modulos/chat/ListaMensajes.svelte#L101) | La superficie muestra el hilo actual sin portada. |
| Estructura · abre en trabajo útil | Cumple | [`ListaMensajes.svelte:101`](../src/lib/modulos/chat/ListaMensajes.svelte#L101) | Abre los mensajes de la tarea y el compositor. |
| Estructura · ubicación y fila seleccionada | Cumple | [`ListaMensajes.svelte:83`](../src/lib/modulos/chat/ListaMensajes.svelte#L83) | El historial se ancla a la tarea activa en la barra de Proyecto. |
| Estructura · una primaria con `--boton-pri` | Cumple | [`ListaMensajes.svelte:123`](../src/lib/modulos/chat/ListaMensajes.svelte#L123) | Confirmar una acción es contextual. Mantener Enviar como primaria del compositor. |
| Estructura · propiedades en inspector | No cumple | [`ListaMensajes.svelte:123`](../src/lib/modulos/chat/ListaMensajes.svelte#L123) | El contexto se reparte entre el hilo y los controles superiores. |
| Estructura · divisores o superficies | Cumple | [`ListaMensajes.svelte:101`](../src/lib/modulos/chat/ListaMensajes.svelte#L101) | Las burbujas son mensajes y la confirmación representa una acción real. |
| Estructura · Ajustes en ventana propia | No cumple | [`navegacionModelo.ts:44`](../src/lib/shell/navegacionModelo.ts#L44) | Ajustes está en Cuenta y uso. Abrirlo en ventana propia con ⌘,. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`app.css:302`](../src/app.css#L302), [`ListaMensajes.svelte:101`](../src/lib/modulos/chat/ListaMensajes.svelte#L101) | Los artículos y el contenido de cada mensaje declaran selección. Falta probar copia con un hilo real. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No cumple | [`MenuTarea.svelte:102`](../src/lib/shell/MenuTarea.svelte#L102) | El menú de filas que existe es DOM. Montar el catálogo de acciones en un menú contextual nativo para las entidades de esta vista. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`lib.rs:49`](../src-tauri/src/lib.rs#L49) | El arranque no configura un menú nativo de comandos de vista. Integrarlos con sus aceleradores. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`ListaMensajes.svelte:174`](../src/lib/modulos/chat/ListaMensajes.svelte#L174) | Hay acción de volver a lo nuevo. Incorporar buscar en hilo con ⌘F y foco al resultado. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No se pudo comprobar por código | [`ListaMensajes.svelte:92`](../src/lib/modulos/chat/ListaMensajes.svelte#L92) | Medir apertura fría y restauración del historial. |
| Velocidad · navegación ≤150 ms | No se pudo comprobar por código | [`ListaMensajes.svelte:101`](../src/lib/modulos/chat/ListaMensajes.svelte#L101) | El motor anima la entrada del mensaje. Medir navegación por separado. |
| Velocidad · carga localizada | Cumple | [`ListaMensajes.svelte:167`](../src/lib/modulos/chat/ListaMensajes.svelte#L167) | El procesamiento se representa dentro del hilo. |
| ADE · decisión, ejecución y VERIFIED a primera vista | No cumple | [`ListaMensajes.svelte:158`](../src/lib/modulos/chat/ListaMensajes.svelte#L158) | Se distingue la confirmación del resto. Exponer estado de fase persistente junto al hilo. |
| ADE · tres estados reales por agente | No cumple | [`ListaMensajes.svelte:106`](../src/lib/modulos/chat/ListaMensajes.svelte#L106) | Tiene etiqueta de autor. Falta el estado operativo por agente. |
| ADE · ver qué se hará o cambió antes de aprobar | Cumple | [`ListaMensajes.svelte:123`](../src/lib/modulos/chat/ListaMensajes.svelte#L123) | La confirmación describe la acción en la conversación. |
| ADE · veredicto, criterios, evidencia y salto al diff | No cumple | [`ListaMensajes.svelte:123`](../src/lib/modulos/chat/ListaMensajes.svelte#L123) | Llevar de la decisión al veredicto y su evidencia con contexto. |
| ADE · separar ruido y devolver notas por línea | No se pudo comprobar por código | [`DiffTarea.svelte:109`](../src/lib/modulos/proyecto/DiffTarea.svelte#L109) | El editor de notas y su envío se revisan en Cambios. Comprobar si este flujo presenta un parche. |
| ADE · hitos y traza completa bajo demanda | No cumple | [`ListaMensajes.svelte:101`](../src/lib/modulos/chat/ListaMensajes.svelte#L101) | Permitir alternar actividad resumida y traza sin salir del contexto. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No cumple | [`ListaMensajes.svelte:106`](../src/lib/modulos/chat/ListaMensajes.svelte#L106) | Anclar modelo, rama, estado del contexto y motivo de bloqueo. |
| ADE · caché y gasto nuevo distinguidos | No se pudo comprobar por código | [`PanelConsumo.svelte:34`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L34) | La separación de caché se revisa en Consumo. Comprobar integración si la vista presenta uso. |
| Identidad · colores con tokens | No se pudo comprobar por código | [`app.css:57`](../src/app.css#L57) | Usar los tokens del tema y comprobar fondos, estados locales y estilos de íconos en la vista renderizada. |
| Identidad · rojo para acciones, selección, foco y atención | No se pudo comprobar por código | [`app.css:74`](../src/app.css#L74) | Comprobar jerarquía del acento sobre controles y estados en claro y oscuro. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`ListaMensajes.svelte:101`](../src/lib/modulos/chat/ListaMensajes.svelte#L101) | Medir cambios con muchos mensajes y revisarlos en movimiento reducido. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | Cumple | [`ListaMensajes.svelte:106`](../src/lib/modulos/chat/ListaMensajes.svelte#L106) | Horas y metadatos aparecen junto al autor. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`ListaMensajes.svelte:101`](../src/lib/modulos/chat/ListaMensajes.svelte#L101) | Renderiza texto y fechas de los mensajes guardados. |
| Proyecto · controles funcionales | Cumple | [`ListaMensajes.svelte:133`](../src/lib/modulos/chat/ListaMensajes.svelte#L133) | Confirmar y descartar invocan el flujo real. |
| Proyecto · español neutro de Costa Rica | Cumple | [`ListaMensajes.svelte:81`](../src/lib/modulos/chat/ListaMensajes.svelte#L81) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

## Tarea · diff

**Datos.** Corridas y parches registrados, archivos, líneas agregadas o eliminadas, notas y preparación de PR.

**Referente ADE.** Conductor. Los comentarios por línea enviados al agente son la referencia. T3 Code resuelve alcance y Amp prioriza archivos relevantes.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | Cumple | [`DiffTarea.svelte:140`](../src/lib/modulos/proyecto/DiffTarea.svelte#L140) | La vista abre sobre cambios y entrega, sin portada adicional. |
| Estructura · abre en trabajo útil | Cumple | [`DiffTarea.svelte:166`](../src/lib/modulos/proyecto/DiffTarea.svelte#L166) | La selección determina qué archivos leer y mostrar. |
| Estructura · ubicación y fila seleccionada | Cumple | [`DiffTarea.svelte:122`](../src/lib/modulos/proyecto/DiffTarea.svelte#L122) | Lista maestra con selección de archivo. |
| Estructura · una primaria con `--boton-pri` | Cumple | [`DiffTarea.svelte:140`](../src/lib/modulos/proyecto/DiffTarea.svelte#L140) | La entrega es la acción principal cuando está disponible. |
| Estructura · propiedades en inspector | Cumple | [`DiffTarea.svelte:189`](../src/lib/modulos/proyecto/DiffTarea.svelte#L189) | El detalle está al lado de la lista. Conservarlo al anclar el inspector de auditoría. |
| Estructura · divisores o superficies | Cumple | [`DiffTarea.svelte:166`](../src/lib/modulos/proyecto/DiffTarea.svelte#L166) | Dos paneles de desplazamiento separan lista y cambios. |
| Estructura · Ajustes en ventana propia | No cumple | [`navegacionModelo.ts:44`](../src/lib/shell/navegacionModelo.ts#L44) | Ajustes está en Cuenta y uso. Abrirlo en ventana propia con ⌘,. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`ArchivoDiff.svelte:41`](../src/lib/modulos/proyecto/ArchivoDiff.svelte#L41), [`app.css:302`](../src/app.css#L302) | Cada línea de código va en code y la ruta está en la cabecera. Probar copia de un rango con y sin comentarios. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No cumple | [`MenuTarea.svelte:102`](../src/lib/shell/MenuTarea.svelte#L102) | El menú de filas que existe es DOM. Montar el catálogo de acciones en un menú contextual nativo para las entidades de esta vista. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`lib.rs:49`](../src-tauri/src/lib.rs#L49) | El arranque no configura un menú nativo de comandos de vista. Integrarlos con sus aceleradores. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`DiffTarea.svelte:122`](../src/lib/modulos/proyecto/DiffTarea.svelte#L122) | La lista permite navegación. Agregar cambio siguiente, notas y búsqueda al catálogo de teclado. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No cumple | [`DiffTarea.svelte:157`](../src/lib/modulos/proyecto/DiffTarea.svelte#L157) | Hay carga de parches después de abrir. Mantener lista disponible durante esa lectura. |
| Velocidad · navegación ≤150 ms | No se pudo comprobar por código | [`DiffTarea.svelte:189`](../src/lib/modulos/proyecto/DiffTarea.svelte#L189) | Medir la entrada de archivo y la selección por teclado. |
| Velocidad · carga localizada | Cumple | [`DiffTarea.svelte:159`](../src/lib/modulos/proyecto/DiffTarea.svelte#L159) | El error se muestra con detalle y reintento. |
| ADE · decisión, ejecución y VERIFIED a primera vista | No se pudo comprobar por código | [`navegacionModelo.ts:6`](../src/lib/shell/navegacionModelo.ts#L6) | La cola transversal se revisa en Hoy. Comprobar si este flujo debe destacar una decisión sin duplicar la bandeja. |
| ADE · tres estados reales por agente | No se pudo comprobar por código | [`RegistroAgentes.svelte:23`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L23) | El estado de cada corrida se verifica en Hoy y Agentes. Comprobar si hace falta exponerlo en este flujo. |
| ADE · ver qué se hará o cambió antes de aprobar | Cumple | [`DiffTarea.svelte:140`](../src/lib/modulos/proyecto/DiffTarea.svelte#L140) | Los archivos y los totales se ven antes de entrar a la entrega. Explicitar qué corridas incluye el conjunto. |
| ADE · veredicto, criterios, evidencia y salto al diff | No cumple | [`DiffTarea.svelte:140`](../src/lib/modulos/proyecto/DiffTarea.svelte#L140) | El veredicto no encabeza el diff. Enlazar criterio a archivo o línea donde haya evidencia. |
| ADE · separar ruido y devolver notas por línea | No cumple | [`DiffTarea.svelte:109`](../src/lib/modulos/proyecto/DiffTarea.svelte#L109), [`ArchivoDiff.svelte:41`](../src/lib/modulos/proyecto/ArchivoDiff.svelte#L41) | Los generados ya se contraen y las notas pasan a un borrador que la persona envía. Añadir alcance de fase y priorización semántica, incluidos cambios de formato. |
| ADE · hitos y traza completa bajo demanda | No se pudo comprobar por código | [`DiffTarea.svelte:159`](../src/lib/modulos/proyecto/DiffTarea.svelte#L159) | El diff enlaza corridas. La traza completa se revisa en Evidencia de la fase. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No cumple | [`DiffTarea.svelte:122`](../src/lib/modulos/proyecto/DiffTarea.svelte#L122) | Muestra la corrida en la fila. Persistir rama, modelo y estado del contexto al revisar. |
| ADE · caché y gasto nuevo distinguidos | No se pudo comprobar por código | [`PanelConsumo.svelte:34`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L34) | La separación de caché se revisa en Consumo. Comprobar integración si la vista presenta uso. |
| Identidad · colores con tokens | No se pudo comprobar por código | [`app.css:57`](../src/app.css#L57) | Usar los tokens del tema y comprobar fondos, estados locales y estilos de íconos en la vista renderizada. |
| Identidad · rojo para acciones, selección, foco y atención | No se pudo comprobar por código | [`app.css:74`](../src/app.css#L74) | Comprobar jerarquía del acento sobre controles y estados en claro y oscuro. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`movimientoModelo.ts:2`](../src/lib/ui/movimiento/movimientoModelo.ts#L2) | Comprobar en el WebView que las animaciones expresivas del flujo no dificultan operar los controles. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | Cumple | [`DiffTarea.svelte:141`](../src/lib/modulos/proyecto/DiffTarea.svelte#L141) | Totales y líneas se presentan con tipografía compacta. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`DiffTarea.svelte:76`](../src/lib/modulos/proyecto/DiffTarea.svelte#L76) | Los cambios vienen de las corridas y se identifican recortes. |
| Proyecto · controles funcionales | Cumple | [`DiffTarea.svelte:159`](../src/lib/modulos/proyecto/DiffTarea.svelte#L159) | Reintentar y abrir archivo tienen manejadores. |
| Proyecto · español neutro de Costa Rica | Cumple | [`DiffTarea.svelte:118`](../src/lib/modulos/proyecto/DiffTarea.svelte#L118) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

## Lienzo

**Datos.** Proyectos, fases, asignaciones y agentes activos del estado existente.

**Referente ADE.** Nimbalyst. Su tablero de sesiones es un referente para visualizar trabajo paralelo. Quimera puede usar su grafo con alcance acotado y selección estable.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | Cumple | [`Lienzo.svelte:243`](../src/lib/modulos/lienzo/Lienzo.svelte#L243) | Abre herramientas del plano y objetos reales. |
| Estructura · abre en trabajo útil | Cumple | [`Lienzo.svelte:250`](../src/lib/modulos/lienzo/Lienzo.svelte#L250) | El plano muestra proyectos disponibles o su estado de carga. |
| Estructura · ubicación y fila seleccionada | No cumple | [`Lienzo.svelte:268`](../src/lib/modulos/lienzo/Lienzo.svelte#L268) | El contexto del plano y el foco de nodo existen. Anclar la misma selección a la lista de fuentes. |
| Estructura · una primaria con `--boton-pri` | Cumple | [`Lienzo.svelte:243`](../src/lib/modulos/lienzo/Lienzo.svelte#L243) | La barra ofrece Nuevo proyecto como acción principal. |
| Estructura · propiedades en inspector | No cumple | [`Lienzo.svelte:320`](../src/lib/modulos/lienzo/Lienzo.svelte#L320) | El detalle aparece en el plano. Mover propiedades del nodo al inspector. |
| Estructura · divisores o superficies | No cumple | [`Lienzo.svelte:301`](../src/lib/modulos/lienzo/Lienzo.svelte#L301) | Los nodos son objetos útiles pero las acciones flotantes dispersan la jerarquía. |
| Estructura · Ajustes en ventana propia | No cumple | [`navegacionModelo.ts:44`](../src/lib/shell/navegacionModelo.ts#L44) | Ajustes está en Cuenta y uso. Abrirlo en ventana propia con ⌘,. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`app.css:302`](../src/app.css#L302) | Los bloques útiles declaran selección de texto. Probar arrastre y ⌘C con contenido real. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No cumple | [`Lienzo.svelte:326`](../src/lib/modulos/lienzo/Lienzo.svelte#L326) | El menú contextual es DOM. Trasladar acciones del nodo al menú nativo. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`lib.rs:49`](../src-tauri/src/lib.rs#L49) | El arranque no configura un menú nativo de comandos de vista. Integrarlos con sus aceleradores. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`Lienzo.svelte:268`](../src/lib/modulos/lienzo/Lienzo.svelte#L268) | Hay navegador de nodos y retorno de foco. Completar búsqueda y atajos en el sistema. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No cumple | [`Lienzo.svelte:255`](../src/lib/modulos/lienzo/Lienzo.svelte#L255) | El plano frío usa carga en el área de trabajo. |
| Velocidad · navegación ≤150 ms | No cumple | [`Lienzo.svelte:271`](../src/lib/modulos/lienzo/Lienzo.svelte#L271) | La capa de líneas declara 250 ms. Limitar navegación, medir gestos del plano aparte. |
| Velocidad · carga localizada | Cumple | [`Lienzo.svelte:251`](../src/lib/modulos/lienzo/Lienzo.svelte#L251) | Reintentar queda en el plano. |
| ADE · decisión, ejecución y VERIFIED a primera vista | No cumple | [`Lienzo.svelte:281`](../src/lib/modulos/lienzo/Lienzo.svelte#L281) | Priorizar nodos bloqueados y verificados sin obligar a recorrer el grafo. |
| ADE · tres estados reales por agente | No cumple | [`Lienzo.svelte:301`](../src/lib/modulos/lienzo/Lienzo.svelte#L301) | Los agentes activos son visibles. Agregar reposo y requiere atención con estado del motor. |
| ADE · ver qué se hará o cambió antes de aprobar | No se pudo comprobar por código | [`FasesResumen.svelte:229`](../src/lib/modulos/persistente/FasesResumen.svelte#L229) | El control de compuerta se revisa en Fases. Determinar si este flujo muestra aprobaciones propias. |
| ADE · veredicto, criterios, evidencia y salto al diff | No se pudo comprobar por código | [`FasesResumen.svelte:299`](../src/lib/modulos/persistente/FasesResumen.svelte#L299) | El contrato de verificación se revisa en Fases y Cambios. Comprobar si procede un enlace contextual. |
| ADE · separar ruido y devolver notas por línea | No se pudo comprobar por código | [`DiffTarea.svelte:109`](../src/lib/modulos/proyecto/DiffTarea.svelte#L109) | El editor de notas y su envío se revisan en Cambios. Comprobar si este flujo presenta un parche. |
| ADE · hitos y traza completa bajo demanda | No cumple | [`Lienzo.svelte:301`](../src/lib/modulos/lienzo/Lienzo.svelte#L301) | Abrir hito o traza sin perder selección. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No cumple | [`Lienzo.svelte:281`](../src/lib/modulos/lienzo/Lienzo.svelte#L281) | Mostrar fase, worktree y bloqueo en el inspector. |
| ADE · caché y gasto nuevo distinguidos | No se pudo comprobar por código | [`PanelConsumo.svelte:34`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L34) | La separación de caché se revisa en Consumo. Comprobar integración si la vista presenta uso. |
| Identidad · colores con tokens | No cumple | [`Lienzo.svelte:349`](../src/lib/modulos/lienzo/Lienzo.svelte#L349) | Hay valores de color locales o valores literales en superficies compartidas. Revisarlos con sus usos y el contraste antes de tokenizar. |
| Identidad · rojo para acciones, selección, foco y atención | No se pudo comprobar por código | [`app.css:74`](../src/app.css#L74) | Comprobar jerarquía del acento sobre controles y estados en claro y oscuro. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`Lienzo.svelte:271`](../src/lib/modulos/lienzo/Lienzo.svelte#L271) | Medir arrastre y animación de ramas en WebKit. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | No se pudo comprobar por código | [`Lienzo.svelte:301`](../src/lib/modulos/lienzo/Lienzo.svelte#L301) | Comprobar legibilidad del plano al escalar y a tamaño mínimo. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`Lienzo.svelte:6`](../src/lib/modulos/lienzo/Lienzo.svelte#L6) | Usa proyectos, avances y asignaciones reales. |
| Proyecto · controles funcionales | Cumple | [`Lienzo.svelte:327`](../src/lib/modulos/lienzo/Lienzo.svelte#L327) | Los nodos y acciones de proyecto tienen manejadores. |
| Proyecto · español neutro de Costa Rica | Cumple | [`Lienzo.svelte:243`](../src/lib/modulos/lienzo/Lienzo.svelte#L243) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

## Coordinar

**Datos.** Proyecto elegido, agentes detectados, plan generado o editado, objetivos vinculados y avances del motor.

**Referente ADE.** Factory Missions. Su contrato de validación ayuda a separar plan, ejecución y validación. Augment Intent también resuelve la coordinación por oleadas.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | No cumple | [`Coordinador.svelte:153`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L153) | Selección, pedido y seguimiento aparecen como tarjetas apiladas. |
| Estructura · abre en trabajo útil | Cumple | [`Coordinador.svelte:153`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L153) | Abre el trabajo de planificación y el seguimiento correspondiente. |
| Estructura · ubicación y fila seleccionada | Cumple | [`Coordinador.svelte:144`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L144) | El modo está seleccionado en Bot Quimera y tiene encabezado propio. |
| Estructura · una primaria con `--boton-pri` | No cumple | [`Coordinador.svelte:189`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L189) | La acción depende del paso. Centralizarla en la barra o inspector para que no compita. |
| Estructura · propiedades en inspector | No cumple | [`Coordinador.svelte:214`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L214) | Anclar contrato, plan y avance al objeto seleccionado. |
| Estructura · divisores o superficies | No cumple | [`Coordinador.svelte:153`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L153) | Sustituir tarjetas apiladas por superficies de trabajo con divisores. |
| Estructura · Ajustes en ventana propia | No cumple | [`navegacionModelo.ts:44`](../src/lib/shell/navegacionModelo.ts#L44) | Ajustes está en Cuenta y uso. Abrirlo en ventana propia con ⌘,. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`app.css:302`](../src/app.css#L302) | Los bloques útiles declaran selección de texto. Probar arrastre y ⌘C con contenido real. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No cumple | [`MenuTarea.svelte:102`](../src/lib/shell/MenuTarea.svelte#L102) | El menú de filas que existe es DOM. Montar el catálogo de acciones en un menú contextual nativo para las entidades de esta vista. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`lib.rs:49`](../src-tauri/src/lib.rs#L49) | El arranque no configura un menú nativo de comandos de vista. Integrarlos con sus aceleradores. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`Coordinador.svelte:153`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L153) | Se puede tabular por los controles del plan. Agregar navegación de proyectos y compuertas en el catálogo. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No cumple | [`Asistente.svelte:347`](../src/lib/modulos/asistente/Asistente.svelte#L347) | El coordinador se importa al seleccionar su modo y la superficie muestra carga al abrir. |
| Velocidad · navegación ≤150 ms | No se pudo comprobar por código | [`Coordinador.svelte:144`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L144) | Medir cambios de modalidad y apertura del editor de plan. |
| Velocidad · carga localizada | Cumple | [`Coordinador.svelte:210`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L210) | Fallos visibles en el mismo flujo. |
| ADE · decisión, ejecución y VERIFIED a primera vista | No cumple | [`Coordinador.svelte:214`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L214) | El seguimiento lista objetivos vinculados sin cola de decisiones por estado. |
| ADE · tres estados reales por agente | No cumple | [`Coordinador.svelte:45`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L45) | Detectar disponibilidad del CLI es distinto del estado de corrida. Combinarlo con señales reales del motor. |
| ADE · ver qué se hará o cambió antes de aprobar | Cumple | [`Coordinador.svelte:189`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L189) | El usuario puede revisar y editar el plan antes de ejecutarlo. |
| ADE · veredicto, criterios, evidencia y salto al diff | No cumple | [`Coordinador.svelte:214`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L214) | Mostrar el resultado del auditor para cada objetivo vinculado. |
| ADE · separar ruido y devolver notas por línea | No se pudo comprobar por código | [`DiffTarea.svelte:109`](../src/lib/modulos/proyecto/DiffTarea.svelte#L109) | El editor de notas y su envío se revisan en Cambios. Comprobar si este flujo presenta un parche. |
| ADE · hitos y traza completa bajo demanda | No cumple | [`Coordinador.svelte:214`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L214) | Enlazar los hitos y la traza completa de cada agente. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No cumple | [`Coordinador.svelte:144`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L144) | Mantener modelo, rama, contexto y bloqueo visibles durante la ejecución. |
| ADE · caché y gasto nuevo distinguidos | No se pudo comprobar por código | [`PanelConsumo.svelte:34`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L34) | La separación de caché se revisa en Consumo. Comprobar integración si la vista presenta uso. |
| Identidad · colores con tokens | No se pudo comprobar por código | [`app.css:57`](../src/app.css#L57) | Usar los tokens del tema y comprobar fondos, estados locales y estilos de íconos en la vista renderizada. |
| Identidad · rojo para acciones, selección, foco y atención | No se pudo comprobar por código | [`app.css:74`](../src/app.css#L74) | Comprobar jerarquía del acento sobre controles y estados en claro y oscuro. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`movimientoModelo.ts:2`](../src/lib/ui/movimiento/movimientoModelo.ts#L2) | Comprobar en el WebView que las animaciones expresivas del flujo no dificultan operar los controles. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | No cumple | [`Coordinador.svelte:250`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L250) | Compactar la lista de proyectos y mantener el límite de altura. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`Coordinador.svelte:116`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L116) | Persiste objetivos y actualiza tareas con servicios existentes. |
| Proyecto · controles funcionales | Cumple | [`Coordinador.svelte:122`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L122) | Continuar y detener actúan sobre el objetivo. |
| Proyecto · español neutro de Costa Rica | Cumple | [`Coordinador.svelte:144`](../src/lib/modulos/asistente/coordinador/Coordinador.svelte#L144) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

## Conversar · bot, orbe y voz

**Datos.** Conversaciones del dispositivo, proyectos y sugerencias reales, proveedores configurados y transcripción del micrófono.

**Referente ADE.** Claude Code Desktop. Sus hilos y paneles auxiliares preservan el contexto. La comparativa no describe un orbe equivalente. El orbe de Quimera puede seguir como herramienta expresiva local.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | No cumple | [`Asistente.svelte:380`](../src/lib/modulos/asistente/Asistente.svelte#L380) | El hilo vacío usa saludo. Abrir en el último contexto útil o en una acción concreta del bot. |
| Estructura · abre en trabajo útil | No cumple | [`Asistente.svelte:300`](../src/lib/modulos/asistente/Asistente.svelte#L300) | Sin conversación hay accesos rápidos y modos; reanudar el último hilo elegible. |
| Estructura · ubicación y fila seleccionada | Cumple | [`Asistente.svelte:339`](../src/lib/modulos/asistente/Asistente.svelte#L339) | Hay barra de conversaciones y modo activo. |
| Estructura · una primaria con `--boton-pri` | Cumple | [`Asistente.svelte:452`](../src/lib/modulos/asistente/Asistente.svelte#L452) | Mantener la acción principal en el compositor. Propuesta conserva su confirmación contextual. |
| Estructura · propiedades en inspector | No cumple | [`Asistente.svelte:392`](../src/lib/modulos/asistente/Asistente.svelte#L392) | Una propuesta aparece en el centro. Mostrar sus propiedades en inspector cuando esté seleccionada. |
| Estructura · divisores o superficies | Cumple | [`Asistente.svelte:339`](../src/lib/modulos/asistente/Asistente.svelte#L339) | Hay lista y área de conversación diferenciadas. |
| Estructura · Ajustes en ventana propia | No cumple | [`navegacionModelo.ts:44`](../src/lib/shell/navegacionModelo.ts#L44) | Ajustes está en Cuenta y uso. Abrirlo en ventana propia con ⌘,. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`app.css:302`](../src/app.css#L302) | Los bloques útiles declaran selección de texto. Probar arrastre y ⌘C con contenido real. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No cumple | [`MenuTarea.svelte:102`](../src/lib/shell/MenuTarea.svelte#L102) | El menú de filas que existe es DOM. Montar el catálogo de acciones en un menú contextual nativo para las entidades de esta vista. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`lib.rs:49`](../src-tauri/src/lib.rs#L49) | El arranque no configura un menú nativo de comandos de vista. Integrarlos con sus aceleradores. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`Asistente.svelte:318`](../src/lib/modulos/asistente/Asistente.svelte#L318) | Hay navegación de filas y modos. Completar ⌘F y volver al compositor desde los resultados. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No cumple | [`Asistente.svelte:347`](../src/lib/modulos/asistente/Asistente.svelte#L347) | La carga diferida muestra estado de apertura al alternar a Coordinar. |
| Velocidad · navegación ≤150 ms | No cumple | [`Asistente.svelte:44`](../src/lib/modulos/asistente/Asistente.svelte#L44) | El fundido del cambio por puntero usa control de 280 ms. |
| Velocidad · carga localizada | Cumple | [`Asistente.svelte:362`](../src/lib/modulos/asistente/Asistente.svelte#L362) | El fallo de historial queda en el panel y puede reintentarse. |
| ADE · decisión, ejecución y VERIFIED a primera vista | No cumple | [`Asistente.svelte:392`](../src/lib/modulos/asistente/Asistente.svelte#L392) | La propuesta requiere decisión pero no recoge los estados de ejecución del resto del entorno. |
| ADE · tres estados reales por agente | No cumple | [`Asistente.svelte:274`](../src/lib/modulos/asistente/Asistente.svelte#L274) | El modo de conversación y la voz no identifican los tres estados operativos del agente. |
| ADE · ver qué se hará o cambió antes de aprobar | Cumple | [`Asistente.svelte:392`](../src/lib/modulos/asistente/Asistente.svelte#L392) | Revisar la propuesta antes de crear una tarea. |
| ADE · veredicto, criterios, evidencia y salto al diff | No se pudo comprobar por código | [`FasesResumen.svelte:299`](../src/lib/modulos/persistente/FasesResumen.svelte#L299) | El contrato de verificación se revisa en Fases y Cambios. Comprobar si procede un enlace contextual. |
| ADE · separar ruido y devolver notas por línea | No se pudo comprobar por código | [`DiffTarea.svelte:109`](../src/lib/modulos/proyecto/DiffTarea.svelte#L109) | El editor de notas y su envío se revisan en Cambios. Comprobar si este flujo presenta un parche. |
| ADE · hitos y traza completa bajo demanda | No cumple | [`Asistente.svelte:369`](../src/lib/modulos/asistente/Asistente.svelte#L369) | Separar hitos del hilo de la información técnica que hoy requiere otro panel. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No cumple | [`Asistente.svelte:473`](../src/lib/modulos/asistente/Asistente.svelte#L473) | Mostrar modelo y contexto del hilo junto al compositor. Agregar bloqueo y rama cuando apliquen. |
| ADE · caché y gasto nuevo distinguidos | No se pudo comprobar por código | [`PanelConsumo.svelte:34`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L34) | La separación de caché se revisa en Consumo. Comprobar integración si la vista presenta uso. |
| Identidad · colores con tokens | No cumple | [`Asistente.svelte:515`](../src/lib/modulos/asistente/Asistente.svelte#L515) | El compositor de portada usa una sombra literal. Reusar el token de superficie al refinar la portada. |
| Identidad · rojo para acciones, selección, foco y atención | No se pudo comprobar por código | [`app.css:74`](../src/app.css#L74) | Comprobar jerarquía del acento sobre controles y estados en claro y oscuro. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`Asistente.svelte:273`](../src/lib/modulos/asistente/Asistente.svelte#L273) | El orbe acompaña estado y mensajes. Comprobar la animación y el dictado con movimiento reducido y durante el uso del micrófono. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | Cumple | [`Asistente.svelte:339`](../src/lib/modulos/asistente/Asistente.svelte#L339) | Etiquetas compactas en lista y compositor. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`Asistente.svelte:48`](../src/lib/modulos/asistente/Asistente.svelte#L48) | Usa historial y preferencias locales. |
| Proyecto · controles funcionales | Cumple | [`Asistente.svelte:452`](../src/lib/modulos/asistente/Asistente.svelte#L452) | El compositor usa proveedores y voz configurados. |
| Proyecto · español neutro de Costa Rica | Cumple | [`Asistente.svelte:271`](../src/lib/modulos/asistente/Asistente.svelte#L271) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

El orbe tiene una etiqueta para lectores de pantalla cuando expresa estado y se oculta de accesibilidad cuando es decorativo. El dictado distingue escucha, descarga y transcripción local. Los controles son operativos por código. Falta comprobar permisos, retorno de foco y el modo reducido con voz real. [Orbe.svelte:86](../src/lib/ui/orbe/Orbe.svelte#L86), [ControlDictado.svelte:126](../src/lib/ui/voz/ControlDictado.svelte#L126), [Asistente.svelte:458](../src/lib/modulos/asistente/Asistente.svelte#L458).

## Agentes

**Datos.** Registro local de CLI, proveedor, autenticación, versiones disponibles y configuración del agente personalizado.

**Referente ADE.** Warp. Agent Management aporta estados de actividad y atención en pestañas. Aquí el registro detecta capacidades de instalación y Hoy informa corridas activas.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | No cumple | [`RegistroAgentes.svelte:23`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L23) | El registro aparece dentro de una tarjeta de Ajustes. |
| Estructura · abre en trabajo útil | Cumple | [`RegistroAgentes.svelte:26`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L26) | Muestra inmediatamente diagnóstico e instalación detectada. |
| Estructura · ubicación y fila seleccionada | No cumple | [`RegistroAgentes.svelte:23`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L23) | La ubicación es Ajustes. Falta una lista de fuentes de Agentes con selección propia. |
| Estructura · una primaria con `--boton-pri` | Cumple | [`RegistroAgentes.svelte:44`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L44) | Volver a detectar es la acción visible del registro. La configuración tiene su propio formulario. |
| Estructura · propiedades en inspector | No cumple | [`RegistroAgentes.svelte:46`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L46) | El agente editable vive debajo de la lista. |
| Estructura · divisores o superficies | No cumple | [`RegistroAgentes.svelte:23`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L23) | Separar inventario y editor con divisor. |
| Estructura · Ajustes en ventana propia | No cumple | [`navegacionModelo.ts:44`](../src/lib/shell/navegacionModelo.ts#L44) | Ajustes está en Cuenta y uso. Abrirlo en ventana propia con ⌘,. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`app.css:302`](../src/app.css#L302) | Los bloques útiles declaran selección de texto. Probar arrastre y ⌘C con contenido real. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No cumple | [`MenuTarea.svelte:102`](../src/lib/shell/MenuTarea.svelte#L102) | El menú de filas que existe es DOM. Montar el catálogo de acciones en un menú contextual nativo para las entidades de esta vista. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`lib.rs:49`](../src-tauri/src/lib.rs#L49) | El arranque no configura un menú nativo de comandos de vista. Integrarlos con sus aceleradores. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`RegistroAgentes.svelte:44`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L44) | Hay controles nativos de formulario. Agregar selección y navegación de agentes por fila. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No se pudo comprobar por código | [`RegistroAgentes.svelte:24`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L24) | Medir la primera detección y mantener disponible el registro previo. |
| Velocidad · navegación ≤150 ms | No se pudo comprobar por código | [`RegistroAgentes.svelte:23`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L23) | Hereda navegación de Ajustes. |
| Velocidad · carga localizada | Cumple | [`RegistroAgentes.svelte:25`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L25) | El error ofrece reintentar en el registro. |
| ADE · decisión, ejecución y VERIFIED a primera vista | No cumple | [`RegistroAgentes.svelte:26`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L26) | El diagnóstico estático no dice qué ejecución espera decisión. |
| ADE · tres estados reales por agente | No cumple | [`RegistroAgentes.svelte:26`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L26) | Hay instalado y autenticado. Faltan trabajando, en reposo y requiere atención por agente. |
| ADE · ver qué se hará o cambió antes de aprobar | No se pudo comprobar por código | [`FasesResumen.svelte:229`](../src/lib/modulos/persistente/FasesResumen.svelte#L229) | El control de compuerta se revisa en Fases. Determinar si este flujo muestra aprobaciones propias. |
| ADE · veredicto, criterios, evidencia y salto al diff | No se pudo comprobar por código | [`FasesResumen.svelte:299`](../src/lib/modulos/persistente/FasesResumen.svelte#L299) | El contrato de verificación se revisa en Fases y Cambios. Comprobar si procede un enlace contextual. |
| ADE · separar ruido y devolver notas por línea | No se pudo comprobar por código | [`DiffTarea.svelte:109`](../src/lib/modulos/proyecto/DiffTarea.svelte#L109) | El editor de notas y su envío se revisan en Cambios. Comprobar si este flujo presenta un parche. |
| ADE · hitos y traza completa bajo demanda | No cumple | [`RegistroAgentes.svelte:44`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L44) | Conectar cada agente con sus hitos y última traza. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No cumple | [`RegistroAgentes.svelte:26`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L26) | Añadir modelo activo, worktree y diagnóstico de bloqueo operativo donde el motor lo informe. |
| ADE · caché y gasto nuevo distinguidos | No se pudo comprobar por código | [`PanelConsumo.svelte:34`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L34) | La separación de caché se revisa en Consumo. Comprobar integración si la vista presenta uso. |
| Identidad · colores con tokens | No se pudo comprobar por código | [`app.css:57`](../src/app.css#L57) | Usar los tokens del tema y comprobar fondos, estados locales y estilos de íconos en la vista renderizada. |
| Identidad · rojo para acciones, selección, foco y atención | No se pudo comprobar por código | [`app.css:74`](../src/app.css#L74) | Comprobar jerarquía del acento sobre controles y estados en claro y oscuro. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`movimientoModelo.ts:2`](../src/lib/ui/movimiento/movimientoModelo.ts#L2) | Comprobar en el WebView que las animaciones expresivas del flujo no dificultan operar los controles. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | No se pudo comprobar por código | [`RegistroAgentes.svelte:26`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L26) | Comprobar etiquetas de proveedores y versiones largas en ventana estrecha. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`RegistroAgentes.svelte:14`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L14) | Usa detección local y estados de disponibilidad. |
| Proyecto · controles funcionales | Cumple | [`RegistroAgentes.svelte:44`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L44) | Redetectar actualiza el registro. |
| Proyecto · español neutro de Costa Rica | Cumple | [`RegistroAgentes.svelte:23`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L23) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

Hoy calcula agentes activos por misión. El registro de Ajustes y Diagnóstico de proveedores aportan disponibilidad y autenticación. Una lista dedicada necesitaría cruzar ambos datos y comprobar si el motor expone un motivo fiable de atención por agente. [agentesActivos.svelte.ts](../src/lib/modulos/hoy/agentesActivos.svelte.ts), [DiagnosticoProveedores.svelte](../src/lib/modulos/persistente/DiagnosticoProveedores.svelte).

## Skills

**Datos.** Inventario local y catálogo, orígenes, rankings, permisos y análisis de seguridad de propuestas.

**Referente ADE.** AWS Kiro. Steering y Hooks exponen la configuración del agente junto a su trabajo. La biblioteca de Quimera añade inventario, revisión de archivos y aprobación.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | No cumple | [`Skills.svelte:288`](../src/lib/modulos/skills/Skills.svelte#L288) | La biblioteca incluye portada y catálogo de tarjetas. Abrir en inventario o último objeto. |
| Estructura · abre en trabajo útil | No cumple | [`Skills.svelte:310`](../src/lib/modulos/skills/Skills.svelte#L310) | La portada es contexto general. Preferir selección previa o instalación pendiente. |
| Estructura · ubicación y fila seleccionada | Cumple | [`Skills.svelte:288`](../src/lib/modulos/skills/Skills.svelte#L288) | Cabecera con secciones y proyecto activo. |
| Estructura · una primaria con `--boton-pri` | No cumple | [`Skills.svelte:310`](../src/lib/modulos/skills/Skills.svelte#L310) | Las acciones cambian por categoría. Elegir primaria por objeto seleccionado. |
| Estructura · propiedades en inspector | Cumple | [`Skills.svelte:288`](../src/lib/modulos/skills/Skills.svelte#L288) | Ya hay inspector de biblioteca. Mantener su selección al cambiar de vista. |
| Estructura · divisores o superficies | No cumple | [`Skills.svelte:329`](../src/lib/modulos/skills/Skills.svelte#L329) | Las categorías intercalan fichas grandes y listas. Unificar densidad con divisores. |
| Estructura · Ajustes en ventana propia | No cumple | [`navegacionModelo.ts:44`](../src/lib/shell/navegacionModelo.ts#L44) | Ajustes está en Cuenta y uso. Abrirlo en ventana propia con ⌘,. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`app.css:302`](../src/app.css#L302) | Los bloques útiles declaran selección de texto. Probar arrastre y ⌘C con contenido real. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No cumple | [`MenuTarea.svelte:102`](../src/lib/shell/MenuTarea.svelte#L102) | El menú de filas que existe es DOM. Montar el catálogo de acciones en un menú contextual nativo para las entidades de esta vista. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`lib.rs:49`](../src-tauri/src/lib.rs#L49) | El arranque no configura un menú nativo de comandos de vista. Integrarlos con sus aceleradores. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`Skills.svelte:288`](../src/lib/modulos/skills/Skills.svelte#L288) | Las secciones y diálogos son operables parcialmente. Integrar búsqueda, menú y acciones del inventario. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No se pudo comprobar por código | [`Skills.svelte:139`](../src/lib/modulos/skills/Skills.svelte#L139) | Medir entrada con inventario frío y cálido. |
| Velocidad · navegación ≤150 ms | No cumple | [`Skills.svelte:249`](../src/lib/modulos/skills/Skills.svelte#L249) | El fundido declara duración de control de 280 ms. |
| Velocidad · carga localizada | Cumple | [`Skills.svelte:329`](../src/lib/modulos/skills/Skills.svelte#L329) | Cada inventario puede actualizarse por separado. |
| ADE · decisión, ejecución y VERIFIED a primera vista | No cumple | [`Skills.svelte:156`](../src/lib/modulos/skills/Skills.svelte#L156) | Hay aprobación de instalaciones. Mostrar pendientes sin abrir categorías. |
| ADE · tres estados reales por agente | No se pudo comprobar por código | [`RegistroAgentes.svelte:23`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L23) | El estado de cada corrida se verifica en Hoy y Agentes. Comprobar si hace falta exponerlo en este flujo. |
| ADE · ver qué se hará o cambió antes de aprobar | Cumple | [`Skills.svelte:156`](../src/lib/modulos/skills/Skills.svelte#L156) | Se descargan los archivos para revisión antes de instalar. |
| ADE · veredicto, criterios, evidencia y salto al diff | No cumple | [`Skills.svelte:156`](../src/lib/modulos/skills/Skills.svelte#L156) | El análisis de seguridad de una skill debe enlazar al archivo o hallazgo revisable. |
| ADE · separar ruido y devolver notas por línea | No cumple | [`Skills.svelte:156`](../src/lib/modulos/skills/Skills.svelte#L156) | La revisión de archivos previa a instalar no incorpora comentarios enviados al agente. |
| ADE · hitos y traza completa bajo demanda | No se pudo comprobar por código | [`ActividadEnVivo.svelte:185`](../src/lib/modulos/persistente/ActividadEnVivo.svelte#L185) | La traza de corridas se revisa en Fases. Comprobar si este flujo consume eventos técnicos. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No cumple | [`Skills.svelte:310`](../src/lib/modulos/skills/Skills.svelte#L310) | Mantener proyecto, origen y causa de bloqueo visibles. |
| ADE · caché y gasto nuevo distinguidos | No se pudo comprobar por código | [`PanelConsumo.svelte:34`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L34) | La separación de caché se revisa en Consumo. Comprobar integración si la vista presenta uso. |
| Identidad · colores con tokens | No se pudo comprobar por código | [`app.css:57`](../src/app.css#L57) | Usar los tokens del tema y comprobar fondos, estados locales y estilos de íconos en la vista renderizada. |
| Identidad · rojo para acciones, selección, foco y atención | No se pudo comprobar por código | [`app.css:74`](../src/app.css#L74) | Comprobar jerarquía del acento sobre controles y estados en claro y oscuro. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`movimientoModelo.ts:2`](../src/lib/ui/movimiento/movimientoModelo.ts#L2) | Comprobar en el WebView que las animaciones expresivas del flujo no dificultan operar los controles. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | No se pudo comprobar por código | [`Skills.svelte:288`](../src/lib/modulos/skills/Skills.svelte#L288) | Comparar densidad de ranking, inventario y catálogo. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`Skills.svelte:88`](../src/lib/modulos/skills/Skills.svelte#L88) | Carga inventario del proyecto activo y distingue errores de lectura. |
| Proyecto · controles funcionales | Cumple | [`Skills.svelte:353`](../src/lib/modulos/skills/Skills.svelte#L353) | Actualizar y aprobar conectan con la biblioteca. |
| Proyecto · español neutro de Costa Rica | Cumple | [`Skills.svelte:288`](../src/lib/modulos/skills/Skills.svelte#L288) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

## Consumo

**Datos.** Recibos, tokens por tipo, costos estimados con precios configurados y faltantes explícitos.

**Referente ADE.** Cline. Su cabecera muestra costo y tokens en vivo. Quimera ya separa tokens nuevos, reutilizados y escritos en caché.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | No cumple | [`PanelConsumo.svelte:101`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L101) | Resumen y detalle usan tarjetas apiladas. Conservar tabla e inspector, llevar el dato vivo a la barra de estado. |
| Estructura · abre en trabajo útil | Cumple | [`PanelConsumo.svelte:85`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L85) | Abre en período y recibos de uso real. |
| Estructura · ubicación y fila seleccionada | Cumple | [`PanelConsumo.svelte:112`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L112) | Lista de proveedores con aria-current. |
| Estructura · una primaria con `--boton-pri` | No cumple | [`PanelConsumo.svelte:90`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L90) | Actualizar, ver cuotas y editar precios tienen el mismo nivel visual. Dar prioridad según contexto. |
| Estructura · propiedades en inspector | Cumple | [`PanelConsumo.svelte:130`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L130) | Tiene un área de detalle por proveedor. |
| Estructura · divisores o superficies | No cumple | [`PanelConsumo.svelte:108`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L108) | Las superficies se separan con tarjetas. Usar divisores. |
| Estructura · Ajustes en ventana propia | No cumple | [`navegacionModelo.ts:44`](../src/lib/shell/navegacionModelo.ts#L44) | Ajustes está en Cuenta y uso. Abrirlo en ventana propia con ⌘,. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`app.css:302`](../src/app.css#L302) | Los bloques útiles declaran selección de texto. Probar arrastre y ⌘C con contenido real. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No cumple | [`MenuTarea.svelte:102`](../src/lib/shell/MenuTarea.svelte#L102) | El menú de filas que existe es DOM. Montar el catálogo de acciones en un menú contextual nativo para las entidades de esta vista. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`lib.rs:49`](../src-tauri/src/lib.rs#L49) | El arranque no configura un menú nativo de comandos de vista. Integrarlos con sus aceleradores. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`PanelConsumo.svelte:109`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L109) | Las filas navegan con teclado. Incorporar búsqueda de recibos y abrir desde el menú nativo. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No se pudo comprobar por código | [`PanelConsumo.svelte:111`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L111) | Verificar retorno con los datos de la consulta anterior. |
| Velocidad · navegación ≤150 ms | No cumple | [`PanelConsumo.svelte:50`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L50) | El detalle declara duración de control por selección con puntero. |
| Velocidad · carga localizada | Cumple | [`PanelConsumo.svelte:98`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L98) | Mantiene datos disponibles al fallar y los marca sin actualizar. |
| ADE · decisión, ejecución y VERIFIED a primera vista | No se pudo comprobar por código | [`navegacionModelo.ts:6`](../src/lib/shell/navegacionModelo.ts#L6) | La cola transversal se revisa en Hoy. Comprobar si este flujo debe destacar una decisión sin duplicar la bandeja. |
| ADE · tres estados reales por agente | No se pudo comprobar por código | [`PanelConsumo.svelte:109`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L109) | Los proveedores se listan por consumo. Esta vista no mide estado de las corridas. |
| ADE · ver qué se hará o cambió antes de aprobar | No se pudo comprobar por código | [`FasesResumen.svelte:229`](../src/lib/modulos/persistente/FasesResumen.svelte#L229) | El control de compuerta se revisa en Fases. Determinar si este flujo muestra aprobaciones propias. |
| ADE · veredicto, criterios, evidencia y salto al diff | No se pudo comprobar por código | [`FasesResumen.svelte:299`](../src/lib/modulos/persistente/FasesResumen.svelte#L299) | El contrato de verificación se revisa en Fases y Cambios. Comprobar si procede un enlace contextual. |
| ADE · separar ruido y devolver notas por línea | No se pudo comprobar por código | [`DiffTarea.svelte:109`](../src/lib/modulos/proyecto/DiffTarea.svelte#L109) | El editor de notas y su envío se revisan en Cambios. Comprobar si este flujo presenta un parche. |
| ADE · hitos y traza completa bajo demanda | Cumple | [`PanelConsumo.svelte:149`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L149) | Recibos detallados se despliegan bajo demanda. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No cumple | [`PanelConsumo.svelte:157`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L157) | Puede mostrar modelo cuando el recibo lo trae. Completar enlace a la fase, la rama y su diagnóstico. |
| ADE · caché y gasto nuevo distinguidos | Cumple | [`PanelConsumo.svelte:34`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L34) | Caché de lectura y escritura son métricas separadas y el costo estimado declara su cobertura. |
| Identidad · colores con tokens | No se pudo comprobar por código | [`app.css:57`](../src/app.css#L57) | Usar los tokens del tema y comprobar fondos, estados locales y estilos de íconos en la vista renderizada. |
| Identidad · rojo para acciones, selección, foco y atención | No se pudo comprobar por código | [`app.css:74`](../src/app.css#L74) | Comprobar jerarquía del acento sobre controles y estados en claro y oscuro. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`movimientoModelo.ts:2`](../src/lib/ui/movimiento/movimientoModelo.ts#L2) | Comprobar en el WebView que las animaciones expresivas del flujo no dificultan operar los controles. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | Cumple | [`PanelConsumo.svelte:217`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L217) | Usa cifras tabulares en métricas y detalle de proveedores. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`PanelConsumo.svelte:178`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L178) | Se informa qué datos faltan y cómo se estima el costo. |
| Proyecto · controles funcionales | Cumple | [`PanelConsumo.svelte:90`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L90) | Actualizar consulta y Ver cuotas navega al desglose real. |
| Proyecto · español neutro de Costa Rica | Cumple | [`PanelConsumo.svelte:85`](../src/lib/modulos/ajustes/PanelConsumo.svelte#L85) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

## Ajustes

**Datos.** Perfil, cuentas detectadas, permisos, concurrencia y preferencias de accesibilidad guardadas.

**Referente ADE.** Conductor. Sus convenciones ⌘, y su configuración separada del flujo de trabajo son el punto de comparación para una ventana dedicada de Quimera.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | No cumple | [`Ajustes.svelte:107`](../src/lib/modulos/ajustes/Ajustes.svelte#L107) | Métricas y tarjetas crean una portada en la configuración. Abrir directamente en preferencias. |
| Estructura · abre en trabajo útil | Cumple | [`Ajustes.svelte:111`](../src/lib/modulos/ajustes/Ajustes.svelte#L111) | Controles reales de la cuenta y preferencias en la primera vista. |
| Estructura · ubicación y fila seleccionada | Cumple | [`Ajustes.svelte:80`](../src/lib/modulos/ajustes/Ajustes.svelte#L80) | Hay menú de categorías y selección. |
| Estructura · una primaria con `--boton-pri` | No cumple | [`Ajustes.svelte:147`](../src/lib/modulos/ajustes/Ajustes.svelte#L147) | Varias acciones de cuenta y permisos compiten. Definir una primaria por categoría cuando corresponda. |
| Estructura · propiedades en inspector | Cumple | [`Ajustes.svelte:120`](../src/lib/modulos/ajustes/Ajustes.svelte#L120) | El detalle responde a la categoría seleccionada. |
| Estructura · divisores o superficies | No cumple | [`Ajustes.svelte:157`](../src/lib/modulos/ajustes/Ajustes.svelte#L157) | Las cuentas se apilan en tarjetas; usar separadores y filas. |
| Estructura · Ajustes en ventana propia | No cumple | [`Ajustes.svelte:80`](../src/lib/modulos/ajustes/Ajustes.svelte#L80) | Ajustes vive en Cuenta y uso. Trasladar con ⌘, y restaurar la categoría. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`app.css:302`](../src/app.css#L302) | Los bloques útiles declaran selección de texto. Probar arrastre y ⌘C con contenido real. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No cumple | [`MenuTarea.svelte:102`](../src/lib/shell/MenuTarea.svelte#L102) | El menú de filas que existe es DOM. Montar el catálogo de acciones en un menú contextual nativo para las entidades de esta vista. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`lib.rs:49`](../src-tauri/src/lib.rs#L49) | El arranque no configura un menú nativo de comandos de vista. Integrarlos con sus aceleradores. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`Ajustes.svelte:86`](../src/lib/modulos/ajustes/Ajustes.svelte#L86) | La búsqueda tiene Esc. Falta ⌘, como comando de ventana y ⌘F para enfocar. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No se pudo comprobar por código | [`Ajustes.svelte:63`](../src/lib/modulos/ajustes/Ajustes.svelte#L63) | Medir importación y lectura de ajustes en frío. |
| Velocidad · navegación ≤150 ms | No cumple | [`Ajustes.svelte:41`](../src/lib/modulos/ajustes/Ajustes.svelte#L41) | El inspector tiene 280 ms para puntero. |
| Velocidad · carga localizada | Cumple | [`Ajustes.svelte:97`](../src/lib/modulos/ajustes/Ajustes.svelte#L97) | Se indican permisos y errores en su sección. |
| ADE · decisión, ejecución y VERIFIED a primera vista | No se pudo comprobar por código | [`navegacionModelo.ts:6`](../src/lib/shell/navegacionModelo.ts#L6) | La cola transversal se revisa en Hoy. Comprobar si este flujo debe destacar una decisión sin duplicar la bandeja. |
| ADE · tres estados reales por agente | No cumple | [`Ajustes.svelte:146`](../src/lib/modulos/ajustes/Ajustes.svelte#L146) | El registro identifica disponibilidad, no estado de trabajo. |
| ADE · ver qué se hará o cambió antes de aprobar | Cumple | [`Ajustes.svelte:147`](../src/lib/modulos/ajustes/Ajustes.svelte#L147) | Las políticas son configurables antes de ejecutar tareas. |
| ADE · veredicto, criterios, evidencia y salto al diff | No se pudo comprobar por código | [`FasesResumen.svelte:299`](../src/lib/modulos/persistente/FasesResumen.svelte#L299) | El contrato de verificación se revisa en Fases y Cambios. Comprobar si procede un enlace contextual. |
| ADE · separar ruido y devolver notas por línea | No se pudo comprobar por código | [`DiffTarea.svelte:109`](../src/lib/modulos/proyecto/DiffTarea.svelte#L109) | El editor de notas y su envío se revisan en Cambios. Comprobar si este flujo presenta un parche. |
| ADE · hitos y traza completa bajo demanda | No se pudo comprobar por código | [`ActividadEnVivo.svelte:185`](../src/lib/modulos/persistente/ActividadEnVivo.svelte#L185) | La traza de corridas se revisa en Fases. Comprobar si este flujo consume eventos técnicos. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No se pudo comprobar por código | [`FasesResumen.svelte:256`](../src/lib/modulos/persistente/FasesResumen.svelte#L256) | Modelo, rama y bloqueo son campos de la tarea. Este flujo necesita confirmación de alcance antes de incorporar ese contexto. |
| ADE · caché y gasto nuevo distinguidos | No cumple | [`Ajustes.svelte:170`](../src/lib/modulos/ajustes/Ajustes.svelte#L170) | El uso se consulta aparte. Enlazar el consumo y cuota reales de la cuenta elegida. |
| Identidad · colores con tokens | No se pudo comprobar por código | [`app.css:57`](../src/app.css#L57) | Usar los tokens del tema y comprobar fondos, estados locales y estilos de íconos en la vista renderizada. |
| Identidad · rojo para acciones, selección, foco y atención | No se pudo comprobar por código | [`app.css:74`](../src/app.css#L74) | Comprobar jerarquía del acento sobre controles y estados en claro y oscuro. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`movimientoModelo.ts:2`](../src/lib/ui/movimiento/movimientoModelo.ts#L2) | Comprobar en el WebView que las animaciones expresivas del flujo no dificultan operar los controles. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | Cumple | [`Ajustes.svelte:194`](../src/lib/modulos/ajustes/Ajustes.svelte#L194) | Buscador, lista y controles usan la escala del sistema. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`Ajustes.svelte:63`](../src/lib/modulos/ajustes/Ajustes.svelte#L63) | Cuenta y preferencias se leen del estado y servicios. |
| Proyecto · controles funcionales | Cumple | [`Ajustes.svelte:153`](../src/lib/modulos/ajustes/Ajustes.svelte#L153) | Guardar y reintentar tienen efectos reales. |
| Proyecto · español neutro de Costa Rica | Cumple | [`Ajustes.svelte:80`](../src/lib/modulos/ajustes/Ajustes.svelte#L80) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

## Ajustes · API keys

**Datos.** Proveedores, alias y estado de llaves almacenadas, verificación y guardado por el backend.

**Referente ADE.** Cline. Su configuración por proveedor informa autenticación y modo de trabajo. El objetivo aquí es mostrar estado y validación por proveedor sin mezclar credenciales con el chat.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | Cumple | [`ApiKeys.svelte:93`](../src/lib/modulos/ajustes/ApiKeys.svelte#L93) | Abre en el listado y formulario de credenciales, sin portada propia. |
| Estructura · abre en trabajo útil | Cumple | [`ApiKeys.svelte:93`](../src/lib/modulos/ajustes/ApiKeys.svelte#L93) | Muestra estado de proveedores y permite gestionar llaves. |
| Estructura · ubicación y fila seleccionada | No cumple | [`ApiKeys.svelte:93`](../src/lib/modulos/ajustes/ApiKeys.svelte#L93) | Es contenido de una categoría de Ajustes. Mantener selección de proveedor explícita. |
| Estructura · una primaria con `--boton-pri` | Cumple | [`ApiKeys.svelte:105`](../src/lib/modulos/ajustes/ApiKeys.svelte#L105) | Agregar o guardar es la acción del formulario. |
| Estructura · propiedades en inspector | No cumple | [`ApiKeys.svelte:93`](../src/lib/modulos/ajustes/ApiKeys.svelte#L93) | Cada proveedor se edita en bloque. Usar el detalle del proveedor seleccionado. |
| Estructura · divisores o superficies | No cumple | [`ApiKeys.svelte:93`](../src/lib/modulos/ajustes/ApiKeys.svelte#L93) | El panel usa una tarjeta. Separar inventario y editor mediante línea. |
| Estructura · Ajustes en ventana propia | No cumple | [`navegacionModelo.ts:44`](../src/lib/shell/navegacionModelo.ts#L44) | Ajustes está en Cuenta y uso. Abrirlo en ventana propia con ⌘,. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`app.css:302`](../src/app.css#L302) | Los bloques útiles declaran selección de texto. Probar arrastre y ⌘C con contenido real. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No cumple | [`MenuTarea.svelte:102`](../src/lib/shell/MenuTarea.svelte#L102) | El menú de filas que existe es DOM. Montar el catálogo de acciones en un menú contextual nativo para las entidades de esta vista. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`lib.rs:49`](../src-tauri/src/lib.rs#L49) | El arranque no configura un menú nativo de comandos de vista. Integrarlos con sus aceleradores. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`ApiKeys.svelte:105`](../src/lib/modulos/ajustes/ApiKeys.svelte#L105) | Hay acción de teclado en el campo. Completar selección y volver a la fila al cerrar. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No se pudo comprobar por código | [`ApiKeys.svelte:43`](../src/lib/modulos/ajustes/ApiKeys.svelte#L43) | Medir carga inicial sin abrir ni enviar una llave. |
| Velocidad · navegación ≤150 ms | No se pudo comprobar por código | [`ApiKeys.svelte:93`](../src/lib/modulos/ajustes/ApiKeys.svelte#L93) | Hereda la navegación de Ajustes. |
| Velocidad · carga localizada | Cumple | [`ApiKeys.svelte:138`](../src/lib/modulos/ajustes/ApiKeys.svelte#L138) | Se explica el error y se puede reintentar la lectura. |
| ADE · decisión, ejecución y VERIFIED a primera vista | No se pudo comprobar por código | [`navegacionModelo.ts:6`](../src/lib/shell/navegacionModelo.ts#L6) | La cola transversal se revisa en Hoy. Comprobar si este flujo debe destacar una decisión sin duplicar la bandeja. |
| ADE · tres estados reales por agente | No se pudo comprobar por código | [`RegistroAgentes.svelte:23`](../src/lib/modulos/ajustes/RegistroAgentes.svelte#L23) | El estado de cada corrida se verifica en Hoy y Agentes. Comprobar si hace falta exponerlo en este flujo. |
| ADE · ver qué se hará o cambió antes de aprobar | Cumple | [`ApiKeys.svelte:105`](../src/lib/modulos/ajustes/ApiKeys.svelte#L105) | El usuario elige proveedor y credencial antes de guardar. |
| ADE · veredicto, criterios, evidencia y salto al diff | No se pudo comprobar por código | [`FasesResumen.svelte:299`](../src/lib/modulos/persistente/FasesResumen.svelte#L299) | El contrato de verificación se revisa en Fases y Cambios. Comprobar si procede un enlace contextual. |
| ADE · separar ruido y devolver notas por línea | No se pudo comprobar por código | [`DiffTarea.svelte:109`](../src/lib/modulos/proyecto/DiffTarea.svelte#L109) | El editor de notas y su envío se revisan en Cambios. Comprobar si este flujo presenta un parche. |
| ADE · hitos y traza completa bajo demanda | No se pudo comprobar por código | [`ActividadEnVivo.svelte:185`](../src/lib/modulos/persistente/ActividadEnVivo.svelte#L185) | La traza de corridas se revisa en Fases. Comprobar si este flujo consume eventos técnicos. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No cumple | [`ApiKeys.svelte:93`](../src/lib/modulos/ajustes/ApiKeys.svelte#L93) | Exponer si una ejecución usa llave o suscripción desde el contexto de fase, sin revelar el valor. |
| ADE · caché y gasto nuevo distinguidos | No se pudo comprobar por código | [`ApiKeys.svelte:93`](../src/lib/modulos/ajustes/ApiKeys.svelte#L93) | Las cuotas y el costo viven en otras vistas. |
| Identidad · colores con tokens | No se pudo comprobar por código | [`app.css:57`](../src/app.css#L57) | Usar los tokens del tema y comprobar fondos, estados locales y estilos de íconos en la vista renderizada. |
| Identidad · rojo para acciones, selección, foco y atención | No se pudo comprobar por código | [`app.css:74`](../src/app.css#L74) | Comprobar jerarquía del acento sobre controles y estados en claro y oscuro. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`movimientoModelo.ts:2`](../src/lib/ui/movimiento/movimientoModelo.ts#L2) | Comprobar en el WebView que las animaciones expresivas del flujo no dificultan operar los controles. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | Cumple | [`ApiKeys.svelte:105`](../src/lib/modulos/ajustes/ApiKeys.svelte#L105) | Campos y acciones usan los controles de la casa. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`ApiKeys.svelte:39`](../src/lib/modulos/ajustes/ApiKeys.svelte#L39) | Lista real del servicio y campo protegido. |
| Proyecto · controles funcionales | Cumple | [`ApiKeys.svelte:138`](../src/lib/modulos/ajustes/ApiKeys.svelte#L138) | Reintentar vuelve a consultar las llaves. |
| Proyecto · español neutro de Costa Rica | Cumple | [`ApiKeys.svelte:93`](../src/lib/modulos/ajustes/ApiKeys.svelte#L93) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

## Armazón · barra lateral, barra superior, ventana y menús

**Datos.** Navegación, preferencias locales, proyectos fijados y estado real de sesión.

**Referente ADE.** Zed. Sus paneles y menús nativos son el referente de integración con macOS. Codex complementa con lista de fuentes, paleta e inspector.

| Punto de la lista | Estado | Archivo y línea | Arreglo propuesto |
| --- | --- | --- | --- |
| Estructura · sin portada, lema, tarjetas flotantes ni «Ver todos» | Cumple | [`BarraLateral.svelte:195`](../src/lib/ui/BarraLateral.svelte#L195) | La barra lateral usa filas compactas y el armazón no abre una portada. |
| Estructura · abre en trabajo útil | Cumple | [`BarraLateral.svelte:121`](../src/lib/ui/BarraLateral.svelte#L121) | Conserva contexto mediante destinos, pestañas y fijados. |
| Estructura · ubicación y fila seleccionada | Cumple | [`BarraLateral.svelte:201`](../src/lib/ui/BarraLateral.svelte#L201) | aria-current y aria-pressed identifican selección. |
| Estructura · una primaria con `--boton-pri` | No cumple | [`BarraLateral.svelte:209`](../src/lib/ui/BarraLateral.svelte#L209) | Hay acciones repartidas en barra superior y pie. Definir la primaria por vista. |
| Estructura · propiedades en inspector | No cumple | [`BarraLateral.svelte:185`](../src/lib/ui/BarraLateral.svelte#L185) | El armazón solo reserva el contenido central. Incorporar inspector global colapsable. |
| Estructura · divisores o superficies | Cumple | [`BarraLateral.svelte:196`](../src/lib/ui/BarraLateral.svelte#L196) | Un borde separa barra lateral y trabajo. |
| Estructura · Ajustes en ventana propia | No cumple | [`BarraLateral.svelte:222`](../src/lib/ui/BarraLateral.svelte#L222) | Cuenta y uso mantiene Ajustes en la navegación interior. |
| Puntero · flecha en controles y mano en enlaces externos | Cumple | [`app.css:306`](../src/app.css#L306) | La hoja base usa flecha en controles. Las declaraciones de mano del escritorio quedaron limitadas a enlaces externos. |
| Selección · barras, títulos, etiquetas y botones | Cumple | [`app.css:310`](../src/app.css#L310) | La hoja base desactiva la selección de controles, etiquetas y barras. Comprobar el arrastre en WebKit. |
| Selección · mensajes, errores, código, rutas y registros | No se pudo comprobar por código | [`app.css:302`](../src/app.css#L302) | Los bloques útiles declaran selección de texto. Probar arrastre y ⌘C con contenido real. |
| Ventana · rebote y zoom de teclado o pellizco | No se pudo comprobar por código | [`app.css:242`](../src/app.css#L242), [`tauri.conf.json:24`](../src-tauri/tauri.conf.json#L24) | La raíz corta el rebote y excluye el zoom por gesto de página. Tauri deshabilita los atajos. Comprobar trackpad y teclado en el WebView. |
| Ventana · arrastre en la barra superior y semáforos libres | No cumple | [`tauri.conf.json:12`](../src-tauri/tauri.conf.json#L12), [`BarraHerramientas.svelte:1`](../src/lib/ui/BarraHerramientas.svelte#L1) | La barra de título del sistema está separada de la barra de herramientas. Integrarlas con Overlay y zonas de arrastre libres de controles. |
| Sistema · menú contextual nativo | No cumple | [`BarraLateral.svelte:95`](../src/lib/ui/BarraLateral.svelte#L95) | El clic derecho en fijados abre MenuTarea DOM. |
| Sistema · menú nativo de acciones y atajos | No cumple | [`BarraLateral.svelte:95`](../src/lib/ui/BarraLateral.svelte#L95) | Añadir menú nativo con comandos de la vista y reutilizar sus acciones en clic derecho. |
| Teclado · ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No cumple | [`BarraLateral.svelte:82`](../src/lib/ui/BarraLateral.svelte#L82) | ⌘K y ⌘J abren hoy la misma paleta desde Paleta.svelte. Falta ⌘F, ⌘, y ⌘1–⌘5 con cobertura común. |
| Teclado · anillo con `:focus-visible` | Cumple | [`app.css:322`](../src/app.css#L322) | Anillo base de token con :focus-visible. Verificar foco efectivo y posibles excepciones del componente. |
| Ventana · selección y acentos inactivos | No se pudo comprobar por código | [`App.svelte:79`](../src/App.svelte#L79), [`app.css:328`](../src/app.css#L328) | Suscripción de foco y estilos inactivos implementados. Comprobar con otra ventana en primer plano. |
| Sistema · tema, transparencia y movimiento reducido | No cumple | [`tema.svelte.ts:4`](../src/lib/estado/tema.svelte.ts#L4), [`accesibilidad.svelte.ts:14`](../src/lib/estado/accesibilidad.svelte.ts#L14) | Se respeta la preferencia de movimiento y hay soporte para transparencia reducida. El tema usa preferencia guardada con oscuro predeterminado, sin seguir el sistema. |
| Velocidad · cambiar vista sin spinner ni recarga | No cumple | [`BarraLateral.svelte:185`](../src/lib/ui/BarraLateral.svelte#L185) | Las secciones diferidas pueden mostrar carga al cambiar de destino. Mantener la carcasa y precargar lo frecuente. |
| Velocidad · navegación ≤150 ms | No cumple | [`BarraLateral.svelte:74`](../src/lib/ui/BarraLateral.svelte#L74) | El control de la barra declara 280 ms. Dar prioridad a la respuesta instantánea del teclado. |
| Velocidad · carga localizada | Cumple | [`BarraLateral.svelte:185`](../src/lib/ui/BarraLateral.svelte#L185) | El armazón y la navegación conservan su área al cargar una sección. |
| ADE · decisión, ejecución y VERIFIED a primera vista | No cumple | [`BarraLateral.svelte:220`](../src/lib/ui/BarraLateral.svelte#L220) | Los contadores no identifican en conjunto decisiones, activos y verificados. |
| ADE · tres estados reales por agente | No cumple | [`BarraLateral.svelte:205`](../src/lib/ui/BarraLateral.svelte#L205) | No hay fila por agente con uno de los tres estados operativos. |
| ADE · ver qué se hará o cambió antes de aprobar | No se pudo comprobar por código | [`FasesResumen.svelte:229`](../src/lib/modulos/persistente/FasesResumen.svelte#L229) | El control de compuerta se revisa en Fases. Determinar si este flujo muestra aprobaciones propias. |
| ADE · veredicto, criterios, evidencia y salto al diff | No se pudo comprobar por código | [`FasesResumen.svelte:299`](../src/lib/modulos/persistente/FasesResumen.svelte#L299) | El contrato de verificación se revisa en Fases y Cambios. Comprobar si procede un enlace contextual. |
| ADE · separar ruido y devolver notas por línea | No se pudo comprobar por código | [`DiffTarea.svelte:109`](../src/lib/modulos/proyecto/DiffTarea.svelte#L109) | El editor de notas y su envío se revisan en Cambios. Comprobar si este flujo presenta un parche. |
| ADE · hitos y traza completa bajo demanda | No se pudo comprobar por código | [`ActividadEnVivo.svelte:185`](../src/lib/modulos/persistente/ActividadEnVivo.svelte#L185) | La traza de corridas se revisa en Fases. Comprobar si este flujo consume eventos técnicos. |
| ADE · modelo, rama/worktree, contexto y bloqueo visibles | No cumple | [`BarraLateral.svelte:195`](../src/lib/ui/BarraLateral.svelte#L195) | Incluir rama y contexto en barra o inspector de la tarea activa. |
| ADE · caché y gasto nuevo distinguidos | No cumple | [`BarraLateral.svelte:222`](../src/lib/ui/BarraLateral.svelte#L222) | No hay costo, cuota ni distinción de caché en una barra de estado. |
| Identidad · colores con tokens | No se pudo comprobar por código | [`BarraLateral.svelte:195`](../src/lib/ui/BarraLateral.svelte#L195) | Hay valores de color locales o valores literales en superficies compartidas. Revisarlos con sus usos y el contraste antes de tokenizar. |
| Identidad · rojo para acciones, selección, foco y atención | Cumple | [`BarraLateral.svelte:201`](../src/lib/ui/BarraLateral.svelte#L201) | Los acentos de navegación marcan la selección. |
| Identidad · animaciones expresivas localizadas | No se pudo comprobar por código | [`BarraLateral.svelte:74`](../src/lib/ui/BarraLateral.svelte#L74) | Medir plegado y cambios rápidos de sección con movimiento reducido. |
| Identidad · 13 px, metadatos 11–12 px y cifras tabulares | Cumple | [`BarraLateral.svelte:199`](../src/lib/ui/BarraLateral.svelte#L199) | Usa filas de 32 px y etiquetas compactas. |
| Proyecto · datos reales y vacíos explícitos | Cumple | [`BarraLateral.svelte:31`](../src/lib/ui/BarraLateral.svelte#L31) | Estado y preferencias reales de la app. |
| Proyecto · controles funcionales | Cumple | [`BarraLateral.svelte:82`](../src/lib/ui/BarraLateral.svelte#L82) | Plegado y acciones de fila tienen manejadores. |
| Proyecto · español neutro de Costa Rica | Cumple | [`BarraLateral.svelte:195`](../src/lib/ui/BarraLateral.svelte#L195) | Las etiquetas de interfaz revisadas están en español neutro. Los errores técnicos pueden conservar el original del proveedor. |
| Proyecto · roles accesibles y contraste | No se pudo comprobar por código | [`contraste.ts:1`](../scripts/contraste.ts#L1) | La paleta supera los 98 pares comprobados. Revisar árbol accesible, nombres de controles y contraste efectivo de la vista en macOS. |
| Proyecto · ≤950 líneas y sin nuevas dependencias | Cumple | [`lineas.ts:1`](../scripts/lineas.ts#L1) | El control de líneas pasa y el cambio usa las dependencias instaladas. |

## Resultado por pantalla

Las correcciones transversales actúan sobre las vistas y los datos que ya entrega la app. La selección, el foco y la atenuación son inmediatos y no agregan animaciones. El acordeón de Hoy sigue usando la acción `desplegarAcordeon` del motor.

| Pantalla | Corrección aplicada sobre datos existentes | Pendiente principal |
| --- | --- | --- |
| Login | Flecha, foco y selección de errores de autenticación. | Verificar OAuth y retorno de foco en macOS. |
| Hoy | El grupo de cierres muestra todos los resultados fechados de la bitácora al abrirse. Se quitó «Ver todas». | Dar prioridad a la decisión de fase y mostrar criterios antes de autorizar. |
| Proyectos · lista | Reglas base de flecha, foco y cifras sobre proyectos, conteos y pendientes. | Mostrar propiedades de la selección en inspector. |
| Proyectos · vista de proyecto | Flecha en acciones de fila y menús de tareas reales. Rutas y diagnóstico siguen la regla de contenido seleccionable. | Anclar el contrato de la fase y conservar la selección de tarea. |
| Tarea · Fases | Flecha en resúmenes de evidencia y selección de errores, salida, trazas y pasos registrados. | Veredicto en primer plano y vínculo por criterio a Cambios. |
| Tarea · chat | Flecha en el menú de mensajes en cola y selección de mensajes y contexto real. | Búsqueda contextual y acceso a traza completa desde el hilo. |
| Tarea · diff | Flecha en sus acciones y foco del editor de notas con el token. Selección de código y rutas de parches registrados. | Agregar alcance por fase y distinguir lógica de formato. Mantener el envío explícito al agente. |
| Lienzo | Flecha en acciones de la traza. Las cifras muestran tiempos y estados provenientes del motor. | Inspector para el nodo seleccionado y estados por agente. |
| Coordinar | Flecha en detalles del plan y selección de errores informados por los servicios. | Reunir plan, auditoría y acción de fase en el inspector. |
| Conversar | Flecha en resúmenes, selección del historial y cifras tabulares para el tiempo de dictado. | Probar micrófono, orbe y movimiento reducido en la app. |
| Agentes | Reglas base sobre detección, versiones y errores del registro local. | Confirmar la disponibilidad de los tres estados operativos por agente. |
| Skills | Flecha en las aprobaciones y botones del inventario. | Abrir en el último objeto o inventario y enlazar hallazgos a archivos. |
| Consumo | Flecha en secciones desplegables y cifras tabulares sobre llamadas, recibos y precios existentes. | Exponer consumo del día y cuotas disponibles en la barra de estado. |
| Ajustes | Foco visible del buscador y flecha en la preferencia de accesibilidad. | Ventana propia y comando ⌘,. |
| API keys | Reglas base de puntero, foco y errores de validación en los formularios de credenciales. | Mantener el proveedor seleccionado al editar y volver a la lista. |
| Armazón | Raíz sin rebote, zoom por teclado deshabilitado, foco de ventana de Tauri y acentos atenuados al quedar inactiva. | Comprobar los estados y gestos en WebKit. |

## Cambios de estructura propuestos

Orden propuesto para Jared. Estas etapas corresponden a trabajo posterior al brief.

| Orden | Propuesta | Archivos previstos | Riesgo y verificación |
| --- | --- | --- | --- |
| 1 | Barra de título Overlay con semáforos, título oculto y arrastre fuera de los controles. | `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`, `src/App.svelte`, `src/lib/ui/BarraHerramientas.svelte` y `BarraLateral.svelte`. | Alto. Comprobar solape en ventana mínima, doble clic, pantalla completa, foco y escalas de texto en macOS Intel. |
| 2 | Lista de fuentes con Hoy, Conversar y Proyectos activos o fijados. Capacidades plegables agrupa Agentes y Skills. | `src/lib/shell/{navegacionModelo.ts,Principal.svelte,cargadoresSecciones.ts}`, `src/lib/ui/BarraLateral.svelte`, `src/lib/modulos/hoy/Hoy.svelte` y `ajustes/RegistroAgentes.svelte`. | Medio. Migrar destinos guardados, conservar enlaces internos y acordar el estado real de cada agente antes de dibujar sus puntos. |
| 3 | Inspector derecho colapsable para proyecto, fase, agente y skill. Primero contrato y veredicto, luego evidencia y diff. | `src/lib/shell/Principal.svelte`, `src/lib/ui/panelEscritorio.css`, `src/lib/modulos/proyecto/{Proyecto,TableroProyecto,DiffTarea,ArchivoDiff}.svelte`, `persistente/FasesResumen.svelte`, `skills/InspectorBiblioteca.svelte`. | Alto. Mantener las compuertas actuales, el enlace a las notas y el foco al plegar. Probar ventana mínima y archivos grandes. |
| 4 | Ajustes en ventana propia con ⌘,, etiqueta estable y restauración de categoría. | `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src/App.svelte`, `src/lib/modulos/ajustes/{Ajustes,ApiKeys}.svelte`, `src/lib/shell/navegacionModelo.ts`. | Alto. Aislar permisos y datos sensibles, reutilizar la ventana, recuperar foco y comprobar cierre y reapertura sin duplicar suscripciones. |
| 5 | Consumo en la barra de estado con motor, verificadas, uso del día y cuota cuando exista. Clic abre el desglose. | `src/lib/shell/Principal.svelte`, `src/lib/modulos/ajustes/PanelConsumo.svelte`, `src/lib/modulos/cuotas/PanelCuotas.svelte`, `src/lib/servicios/consumo.ts`. | Medio. Evitar lecturas duplicadas, indicar datos sin actualizar y comprobar que caché, costo estimado y cuota se distingan. |
| 6 | Menú nativo completo a partir de un registro de comandos, con estados habilitado y deshabilitado. | `src-tauri/src/lib.rs`, `src-tauri/capabilities/default.json`, `src/lib/shell/{accionesSeccion.ts,Paleta.svelte}`. | Medio. Verificar edición estándar, contexto de la vista, foco en campos y accesibilidad de los aceleradores. |
| 7 | Clic derecho nativo en proyectos, tareas, conversaciones, agentes y Skills, reutilizando el registro. | `src/lib/shell/MenuTarea.svelte`, `src/lib/ui/BarraLateral.svelte`, `src/lib/modulos/{proyecto/Lista,lienzo/Lienzo,asistente/Asistente,ajustes/RegistroAgentes,skills/Skills}.svelte`, capacidades de menú. | Medio. Preservar la selección, la salida con Esc y las confirmaciones. Comprobar el menú de edición de texto. |
| 8 | Extender la paleta ⌘K para buscar y ejecutar el registro. Reservar ⌘J para el panda y sumar ⌘F contextual. | `src/lib/shell/{Paleta.svelte,accionesSeccion.ts,Principal.svelte}`, `src/lib/modulos/asistente/Asistente.svelte`. | Medio. ⌘K ya funciona. Conservar navegación y retorno de foco. Probar conflictos con campos, diálogos y terminal. |
| 9 | Atajos ⌘1–⌘5 para Hoy, Conversar, Proyectos, Agentes y Skills, respectivamente. | `src/lib/shell/{navegacionModelo.ts,Paleta.svelte,Principal.svelte}`, `src-tauri/src/lib.rs`. | Bajo tras fijar la lista de fuentes y el registro. Probar foco en edición y restauración por destino. |

## Verificación

- `bun test src` pasó con 814 pruebas y sin fallos, incluido el inventario de movimiento.
- `bun run check` terminó con 0 errores y 0 avisos.
- `bun scripts/lineas.ts` confirmó que ningún archivo de código revisado supera 950 líneas.
- `bun scripts/contraste.ts` comprobó 98 pares de la paleta sin fallos.
- El puente de UI devolvió `EPERM` al intentar la conexión local. Queda pendiente comprobar foco nativo, gestos del trackpad, copia con ⌘C de un error de agente real y tiempos percibidos en macOS.
- Para un trabajo posterior, confirmar cobertura de los estados por agente y el vínculo de criterios a archivos o líneas antes de diseñar un comando nuevo. También verificar qué proveedores ofrecen cuota, renovación y contexto en tiempo real.

