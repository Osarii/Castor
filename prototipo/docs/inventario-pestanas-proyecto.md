# Inventario de las pestañas del proyecto antes del rediseño

Fuente: `src/lib/modulos/proyecto/`, `persistente/`, `chat/`, `design/` e `inspector/` en `0bd1002d`. «Destino» es lo que muestra `propuesta-pestanas-proyecto.html`. Lo marcado **por aprobar** no se toca sin el visto bueno de Jared.

## Cómo está armado hoy

La misma barra de pestañas sirve para dos pantallas distintas: el **proyecto** (sin tarea elegida) y la **tarea**. La Portada cambia por completo de una a otra. Chat, sin tarea, muestra una lista para elegirla. Fases ya elige una sola (`resolverTareaFases`).

## Cabecera y barra de pestañas (`Proyecto.svelte`, `PestanasSeccion.svelte`)

| Función actual | Destino |
|---|---|
| Volver: a la lista, al lienzo, al proyecto o a proyectos, según de dónde se vino | Igual, flecha a la izquierda |
| Nombre del proyecto o de la tarea; rama o commit base; cantidad de tareas | Nombre del proyecto. Rama y base pasan a la ayuda del nombre |
| «Fase N de M» en el subtítulo | Figura pequeña con el estado, a la derecha. En Portada no sale: ya está en grande |
| Pasar de una tarea a otra volviendo al proyecto | Selector de tarea junto al nombre, solo si hay más de una |
| Abrir terminal; error si no abre | Igual, en «Opciones» |
| «N cambios sin guardar» abre los cambios de Git | Número junto a la pestaña Código, con la misma ayuda (por subir y por bajar) |
| Opciones del proyecto: automatizaciones, fijar, límite de cinco fijados | Igual, en «Opciones» |
| Opciones de la tarea: Claves privadas, Permisos y autonomía, Administrar tarea (diálogos) | Igual, en «Opciones» |
| Ver informe / Ver tareas, en proyectos importados | Igual, en «Opciones». El informe sin aceptar sigue abriendo solo en Portada |
| Nueva tarea (⌘N) | Igual, botón a la derecha |
| Pestañas con flechas, tabulador, `role="tab"` y subrayado que se desliza | Igual. Sin iconos y con el subrayado del color del título |
| Recordar la última pestaña de cada tarea | Igual |
| Proyecto que ya no existe | Igual, con el estilo nuevo |

## Portada (`TableroProyecto.svelte`, `PortadaApp.svelte`, `cierre/`)

| Función actual | Destino |
|---|---|
| Aviso de lo que falló o te necesita, con su causa y su acción | Foco grande con caminos rojos |
| Reintentar, reanudar el proyecto, volver a auditar, ajustar el próximo intento | Botones del foco; el ajuste, debajo |
| Tarjetas de cifras: en curso, te necesitan, terminadas; fases y verificadas | Se quitan: lo dice la figura |
| Filtrar tareas por estado, páginas de 40, recordar filtro y página | Igual, sobre «Otras tareas», cuando hay más de una |
| Lista de tareas: estado, fase, agente, identificador | Filas con figura. El identificador pasa a la ayuda |
| Desplegar una tarea y ver sus fases, con motivo y duración | Clic en la fila la pone en el foco; sus fases, en la pestaña Fases |
| Acciones de una tarea: revisar fases, ver cambios, abrir chat, reanudar proyecto, reanudar fase, recuperar última entrega | Igual, al pasar el mouse o con el teclado |
| Primeras seis fases de la tarea | Se quitan: están completas en Fases (**por aprobar**) |
| Evidencia de cada fase, con capturas | «Lo último»: las tres más recientes, y el resto en Fases |
| Avisos de escrituras bloqueadas («Ver fase») | Igual, en «Lo último» |
| Notas, pendientes, crear tarea desde un pendiente, guardado en este equipo | Igual, a la derecha |
| Preparación del entorno: aprobar o revocar comandos, red y hashes | Línea «Falta aprobar la preparación», que se despliega |
| Proyecto terminado: Ver recorrido, Copiar resumen, Guardar como…, Verificar aplicación completa, Volver a verificar, resumen | Foco «Terminado» y el resumen debajo |
| Informe de importación | Igual |
| Sin tareas | «Todavía no hay tareas» y «Nueva tarea» |

## Tablero (`VistaTableroIAs.svelte`, `TarjetaFaseTablero.svelte`, `TarjetasManualesTablero.svelte`)

| Función actual | Destino |
|---|---|
| Cinco columnas: Por hacer, Haciendo, En revisión, Falla o te espera, Hecho | Igual, sin cajas. Las columnas vacías se angostan |
| Fases de **todas** las tareas del proyecto, con el nombre de la tarea | Igual; el nombre de la tarea solo si hay más de una |
| Agente, revisor, paso actual, motivo del fallo, ahorro de tokens | Igual |
| Desplegar: pasos, notas de los agentes, propuestas (Aceptar, Descartar), Abrir fase | Igual |
| Tarjetas manuales: añadir, editar, comentar, crear tarea, subir, bajar, arrastrar, borrar | Igual |
| Error si no se pudo guardar; anuncios para lector de pantalla; desplazar con teclado | Igual |

## Chat (`chat/`, `TarjetaAprobacion.svelte`)

| Función actual | Destino |
|---|---|
| Elegir tarea cuando no hay una | Se quita: la tarea se elige en la cabecera |
| Aviso de fase detenida o proyecto en pausa: Ver cambios, reintentar, reanudar | Una línea con texto rojo y su botón, arriba |
| Aviso de corrida detenida al despertar: Reanudar, Cancelar | Igual, en la misma línea |
| Contexto y alcance: repositorio, commit base, pruebas, documentos, archivos, errores | Igual, botón «Contexto» |
| Mensajes tuyos, del agente y del sistema, con la hora; «Mensajes nuevos»; «Consultando…» | Igual. Lo tuyo a la derecha, el agente sin caja |
| Plan propuesto: título, criterios editables, archivos, prompt, roles y modelos, Revisar fases | Igual, con la línea de rombos |
| Confirmar o descartar «continuar» y «cancelar» | Igual |
| Nota para el siguiente turno: encolar, fase, editar, cancelar, entregadas | Igual, junto al campo |
| Escribir y enviar, borrador guardado, comentarios traídos de Código, ajuste de una fase | Igual |
| Conversación vacía | Título corto y qué se puede pedir |

## Fases (`TrabajoPersistente.svelte`, `DetalleObjetivo.svelte`, `FasesResumen.svelte`, `AccionesFase.svelte`)

| Función actual | Destino |
|---|---|
| Plan de fases y resumen del avance; reanudar proyecto | Línea de rombos a la izquierda, con el título completo |
| Elegir fase con clic, flechas o J/K; abrir en la que está en curso o te necesita | Igual |
| Estado, área, agente, duración, ahorro de tokens, por integrar | Una línea bajo el título de la fase elegida |
| Motivo, explicación del destrabador, resumen de arranque, paso en vivo y silencio | Igual, bajo el título |
| Reintentar, continuar, volver a auditar, revisar e integrar, confirmar base, recuperar, reanudar fase | Botón principal de la fase |
| Dividir, preparar reversión, descartar, cancelar, reejecutar, permitir todo el proyecto, cancelar corrida detenida | «Más acciones» |
| Ajuste para el próximo intento | Igual |
| Paneles: Actividad, Cambios, Consigna, Uso, Evidencia; elegir intento | Igual |
| Actividad en vivo: línea de tiempo por etapas y pasos, reloj, repaso, mover el cabezal, plegar, detalle, menú contextual, teclado, consumo, resumen de hechos y reintento de lectura | Igual, sin cajas; Portada la abre con «Ver en vivo» |
| Archivos y parches; adjuntar capturas; veredicto e integración | Igual |
| Clic derecho en la fase, con «Pedir ajuste…» que lleva a Chat | Igual |
| Avisos del motor, instalación de dependencias, preparación del entorno, corrida detenida | Igual, arriba y solo si hay algo |
| Panel lateral con la evidencia de la fase abierta | Igual |
| Error, reintentar y últimos datos | Igual |

## Diseño (`design/`)

| Función actual | Destino |
|---|---|
| Elegir proyecto, repositorio y carpeta | «Más», «Cambiar configuración». Se abre sola si falta |
| Iniciar (ahora se inicia sola) o detener la vista previa, salida del servidor, crear página inicial, abrir en navegador | Iniciar y crear, en el centro cuando no hay página; lo demás, en «Más» |
| Pestañas del navegador (hasta cinco) | Igual, solo si hay más de una; «Nueva pestaña» en «Más» |
| Atrás, Adelante, Recargar, dirección, aviso de página de inicio | Una sola barra |
| Tamaño: móvil, tableta, escritorio, amplio | Igual |
| Anotar, elegir un elemento, Esc para salir | «Editar»: cambia texto y estilos en vivo y los guarda en el código; «Dejar anotado» conserva la anotación |
| Exportar captura, dibujar sobre captura, actualizar vista, cancelar | «Más»; Cancelar queda a la vista mientras carga |
| Explorador de archivos y elementos; Solo navegador | «Más»; arranca con el navegador solo |
| Estilos (dentro de «Editar»), Inspector («Detalles»), Capturas (antes y después), Historial (diferencias, revertir) | Panel de la derecha |
| Anotaciones: incluir, editar, eliminar, volver; enviar; ejecutar con Fiber; cancelar misión | Igual, en el panel |
| Inicio del navegador y direcciones recientes; protecciones, filtros, actividad por dominio | «Más» |
| Instrucciones si no se identifica el servidor; Abrir en Terminal | Igual, en el centro |

## Código (`Inspector.svelte`, `DiffTarea.svelte`, `EntregaPR.svelte`)

| Función actual | Destino |
|---|---|
| Archivos / Cambios, y recordar cuál | Igual |
| Árbol de carpetas; leer un archivo, una imagen o un binario; rutas protegidas | Igual |
| Propiedades: ruta, acceso, estado en Git, origen | La ruta arriba del contenido; a su derecha, el estado en Git o «Solo lectura» |
| Cambios de Git, cambios preparados, generados aparte | Igual, cuando no hay tarea |
| Cambios de la tarea: Esta fase, Desde la última aprobación, Todo | Igual |
| Archivos por carpeta, imágenes, generados, corridas repetidas, J/K y flechas | Igual |
| Comentar una línea, resolver, pasar comentarios al chat | Igual; el botón para pasarlos aparece cuando hay alguno |
| Abrir PR: elegir tarea, revisar el plan, confirmar, enlace | Igual |
| Actualizar, reintentar, sin carpeta, sin cambios | Igual; sin carpeta, ahora se elige ahí mismo |

## Qué se repite

| Pestañas | Qué repiten | Recomendación |
|---|---|---|
| Tablero y Fases | Las mismas fases: una por estado, la otra por orden. Tablero solo agrega tarjetas manuales, notas de los agentes y propuestas | Un botón «Por orden / Por estado» dentro de Fases, sin perder nada. Quedan cinco pestañas (**por aprobar**) |
| Portada y Fases | Portada lista las primeras seis fases | Portada dice cómo va y qué sigue; el plan completo queda solo en Fases (**por aprobar**) |
| Portada y la pantalla Fases general | El mismo foco del proyecto elegido | Se dejan las dos: la general compara proyectos. Portada agrega notas, evidencia y cierre |
| Código y el panel «Cambios» de una fase | El parche de los archivos | Se dejan los dos: el panel es un vistazo; en Código se comenta y se abre el PR |
