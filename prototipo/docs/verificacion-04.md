# Verificación 04 de Quimera Escritorio

La prueba usó el puente de UI de Tauri en macOS, con el servidor de desarrollo en `127.0.0.1:5284` y datos en `/Users/osariii/Documents/Quimera_noche/datos-tester`. Se inició sesión con GitHub y se importó `mycar` a una copia dentro de ese directorio. El informe leyó el commit `69f3d01d0d31`. Se aceptaron dos propuestas. Hubo dos operaciones reales de agentes, una lectura de importación con Codex y un intento de la fase de interfaz. [Repositorio público de mycar](https://github.com/Dumani01/mycar)

El arranque previo al recorrido llegó a ejecutar el binario con el identificador habitual de Tauri y con `CASTOR_DATA_DIR` aislado. Se detuvo al detectar que algunos subsistemas resuelven datos por el identificador. La instancia usada para todas las interacciones del puente arrancó con el identificador temporal `cr.castor.fde.tester04`. No se inspeccionaron los datos de la instalación habitual para determinar el efecto del primer arranque.

## Hallazgos y correcciones

| Pantalla | Pasos | Esperado | Obtenido | Arreglo y verificación | Gravedad |
| --- | --- | --- | --- | --- | --- |
| Fases y Evidencia | Abrir el plan importado y continuar la fase de interfaz con la copia sin dependencias. | Avisar antes de correr, mostrar el comando y permitir continuar con la captura omitida. | La corrida anterior descrita en el encargo intentaba arrancar el script `dev` sin Vite. | Fases muestra `bun install --frozen-lockfile --ignore-scripts` y permite aprobarlo para las copias aisladas de ese commit. El motor omite la evidencia cuando faltan dependencias. En el puente apareció el aviso de «Antes» y la corrida alcanzó al supervisor. La aprobación por un clic sintético se rechazó. En la vista previa de Vite, el proceso solo puede escribir en sus cachés ignoradas y sin archivos versionados. | Alta |
| Fases | Abrir la fase manual recién importada y después consultar la fase de interfaz tras el intento. | Ver el motivo de la decisión o del fallo en la tarjeta. | La tarjeta inicial mostraba «Hay información adicional sobre esta fase». Después el supervisor falló por límite de uso de Claude y la tarjeta mostraba parte del JSON recortado. | La tarjeta usa el estado manual y el diagnóstico real. El motivo devuelto por el proveedor queda antes de los registros extensos. El puente mostró «El supervisor alcanzó el límite de uso del proveedor» al volver a la fase histórica. | Alta |
| Fases | Continuar en modo estricto y volver con Esc. | Revisar y confirmar en el contenido de la fase. | La confirmación estaba en un diálogo nativo, fuera del alcance del puente. | La confirmación vive junto a la fase. El puente comprobó que Esc devuelve a los controles y que «Confirmar inicio» autoriza el intento. La cancelación tiene su propia confirmación en el mismo lugar. | Media |
| Evidencia | Abrir Evidencia durante la corrida y volver al terminar. | Identificar el diagnóstico y cada registro recuperable. | Había varios «Ver detalle técnico». Aparecía un aviso de captura de Diseño además del aviso de la evidencia del motor, y la lectura temprana ofrecía reintentar la evidencia todavía sin guardar. | Se dejó un detalle para el diagnóstico y se nombraron los registros según su origen. El motor se encarga de la evidencia de fases planificadas. El panel muestra cuándo estará disponible el resultado. El puente confirmó un solo «Ver detalle técnico» para la fase probada. | Media |
| Portada e informe | Abrir Datos clave del análisis de `mycar`. | Mostrar el resultado de las pruebas automáticas y los comandos documentados con etiquetas distintas. | Se repetía «No se detectó un comando de pruebas» y «Limitacion» aparecía sin tilde. | Se muestra una vez el resultado de la comprobación automática, separado de los comandos que leyó el informe. El encabezado se corrige también en informes persistidos. | Baja |
| Portada → Fases | Seleccionar dos fases y pulsar «Aceptar fases seleccionadas». | Guardar el plan y abrir Fases en espera de aprobación. | El plan se guardaba y la navegación funcionaba, pero aparecía un error de despacho porque ninguna fase estaba autorizada. | La aceptación guarda y abre Fases. El despacho ocurre al aprobar una fase concreta. Se verificó el flujo con un plan real antes del cambio y se añadió una regresión para la llamada sobrante. | Media |
| Hoy y proyecto | Aceptar las fases, ir a Hoy y volver a la portada del proyecto. | Ver la tarea real en la cola y el conteo del proyecto. | Después del intento, Hoy decía que ninguna fase esperaba decisión y el proyecto mostraba cero tareas. | Se vinculan los análisis aceptados al ID del objetivo que crea Fiber, incluyendo importaciones anteriores sin chat. El puente mostró «Mejoras de mycar» en Hoy y «1 tarea» en la portada. | Alta |
| Barra de estado y Hoy | Comparar el indicador de Codex durante la lectura inicial con el contador de actividad. | Reflejar la lectura en curso. | La lista de fuentes y Agentes mostraban a Codex trabajando y la barra indicaba cero. También mostraba «1 llamadas registradas» al terminar. | El contador y el resumen usan las lecturas de importación y las corridas registradas. Se corrigió el singular en los recibos. Se probó la composición de actividad con datos de ambas fuentes. | Media |

## Recorrido por el puente

| Pantalla | Acción y dato observado |
| --- | --- |
| Inicio de sesión | Apertura OAuth en el navegador del sistema y entrada autorizada a la sesión aislada. |
| Hoy | Tres grupos reales y enlace de la tarea importada. Se volvió a abrir la fase desde Hoy. |
| Conversar | Historial local vacío, selector de agente y sugerencia de resumen que tomó el nombre del proyecto importado. El puente mostró el compositor. |
| Coordinar | Apareció `mycar` como proyecto seleccionable y abrió el formulario de pedido y seguimiento. |
| Todos los proyectos | Lista inicialmente vacía, hoja de importación, progreso de Git y aparición de `mycar` en la lista de fuentes. La apertura desde la lista funcionó. |
| Portada | Informe de lectura real con rutas, tecnologías, comandos y propuestas. Se abrió un contrato de fase, se seleccionaron dos y se guardó el plan. Se conservaron las advertencias de validación de las otras propuestas. |
| Chat | Abrió la pestaña del proyecto. El recorrido previo a la aceptación mostró el vacío de tareas correspondiente a ese momento. |
| Fases | Selección de fases, Consigna, aprobación en sitio, actividad de una corrida real y Evidencia. Se confirmó que la política del puente deniega la aprobación de una instalación. |
| Diseño | Abrió el árbol de archivos de `mycar`. El panel terminó en «Sin conectar», con la configuración y controles disponibles según el estado. La vista previa renderizada queda pendiente. |
| Código | Abrió el árbol real y al seleccionar `package.json` apareció su panel de propiedades y contenido. |
| Agentes | Se vieron el estado activo de Codex durante la importación y los perfiles locales disponibles. Se confirmó el destino de la barra de estado. |
| Capacidades | Se desplegó el grupo. Abrieron Skills con pestañas de catálogo y Automatizaciones con cero ejecuciones en estos datos. |
| Terminal | Abrió el selector y enumeró el directorio de `mycar`. La acción que inicia el shell exige un evento de usuario auténtico. |
| Navegador | «Ir» abrió una pestaña interna para la URL pública de `mycar`. El puente confirmó la pestaña, mientras que su alcance se limitó a la ventana principal. |
| Notas | Se creó una nota con el resultado real de la corrida, se escribió por el puente y se leyó al volver. |
| Conocimiento | Se desplegó el grupo y abrieron Memorias, Preguntas y Casos. Casos mostró el proyecto real y cero casos verificados. |
| Reuniones | Se desplegó el grupo y abrieron Transcripciones y Reportes. Ambos mostraron estados vacíos en los datos de prueba. |
| Ajustes | Abrió desde la barra lateral. Se observaron la sesión de GitHub y las opciones de la cuenta, sin cambiar el correo ni cerrar la sesión. |
| Paleta | Abrió desde la barra superior, filtró por `mycar`, incluyó el proyecto importado y cerró con Esc. |
| Barra de estado | El motor mostró su detalle y permitió cerrarlo. Abrieron los destinos de Agentes, verificaciones, Consumo y Cuotas. Se observaron recibos con y sin desglose de caché y la cuota real informada por Codex. |

## Lista de verificación de la skill

**NC** significa «no se pudo comprobar». Se revisaron por separado las pantallas y superficies con correcciones. Los puntos de un flujo ajeno a la superficie quedan en NC. «Sí» combina lo observado por el puente y, en las propiedades de código, lo comprobado en el componente.

| Punto | Portada e informe | Fases | Hoy | Barra de estado |
| --- | --- | --- | --- | --- |
| Sin saludo, lema, tarjetas flotantes ni «Ver todos» | Sí | Sí | Sí | Sí |
| Abre en el trabajo útil | Sí | Sí | Sí | Sí |
| Ubicación y selección en fuentes | Sí | Sí | Sí | NC |
| Una primaria visible con el token de acción | Sí | Sí | NC | NC |
| Propiedades del seleccionado en inspector | No | No | NC | NC |
| Divisores o superficies | Sí | No | Sí | Sí |
| Ajustes en ventana propia | No | No | No | No |
| Flecha en controles y mano en enlaces externos | Sí | Sí | Sí | Sí |
| Barras, títulos y botones sin selección | Sí | Sí | Sí | Sí |
| Mensajes, rutas, código y diagnósticos seleccionables | Sí | Sí | Sí | NC |
| Sin rebote de ventana ni zoom con teclado o pellizco | NC | NC | NC | NC |
| Barra de título arrastrable y semáforos libres | NC | NC | NC | NC |
| Menú contextual nativo útil | NC | NC | NC | NC |
| Acciones en menú nativo y aceleradores | NC | NC | NC | NC |
| Operación por teclado con todos los atajos | NC | NC | NC | NC |
| Foco visible solo con teclado | NC | NC | NC | NC |
| Selección y acentos atenuados sin foco | NC | NC | NC | NC |
| Tema y preferencias del sistema | NC | NC | NC | NC |
| Cambio de vista sin spinner ni recarga completa | Sí | Sí | Sí | No |
| Navegación de hasta 150 ms | NC | NC | NC | NC |
| Espera localizada | Sí | Sí | Sí | Sí |
| Decisión, ejecución y verificación distinguibles | Sí | Sí | Sí | Sí |
| Tres estados de agente con datos reales | NC | NC | NC | NC |
| Vista previa de lo que se aprueba | Sí | Sí | Sí | NC |
| Veredicto, evidencia y enlace al diff por criterio | NC | No | NC | NC |
| Diff sin ruido y notas de línea al agente | NC | NC | NC | NC |
| Hitos y traza completa bajo demanda | NC | Sí | NC | NC |
| Modelo, rama, contexto y bloqueo visibles juntos | No | No | No | No |
| Consumo con caché separada cuando hay dato | NC | Sí | Sí | Sí |
| Colores con tokens | Sí | Sí | Sí | Sí |
| Rojo reservado para acción, foco, selección o atención | Sí | Sí | Sí | Sí |
| Movimiento expresivo localizado | NC | NC | NC | NC |
| Texto y metadatos densos con cifras tabulares | Sí | Sí | Sí | Sí |
| Datos reales y vacíos explícitos | Sí | Sí | Sí | Sí |
| Todos los botones funcionales | NC | NC | NC | NC |
| Español neutro de Costa Rica | Sí | Sí | Sí | Sí |
| Roles accesibles y contraste | Sí | Sí | Sí | Sí |
| Límite de líneas y dependencias | Sí | Sí | Sí | Sí |

## Pendientes de verificación

- La fase de interfaz terminó en el supervisor por el límite de uso del proveedor. Quedaron pendientes una corrida verificada, la cancelación durante consumo activo y el veredicto con cambios reales.
- La instalación se verificó hasta la detección, la vista del comando, el rechazo desde el puente y la autorización ligada al commit en pruebas de Rust. Quedó pendiente ejecutar la instalación con aprobación humana y comprobar una captura renderizada.
- El puente genera eventos de WebView y no acciona los aceleradores del menú nativo. ⇧⌘N, ⌘K y ⌘, requieren una prueba con teclado real. También quedaron pendientes los gestos nativos, la ventana independiente de Ajustes, los 150 ms de navegación y la consola interna del WebView.
- Quedaron pendientes la entrada real de Terminal, el audio y el dictado, y operaciones de conectores fuera de la cuenta y copia autorizadas.

## Comprobaciones de código

- `cargo build --bin castor-mcp` pasó.
- `bun test src` pasó con 900 pruebas, incluido el inventario de movimiento.
- `bun run check` pasó con cero errores y cero avisos.
- `bun scripts/lineas.ts` pasó. El mayor archivo revisado tiene 939 líneas.
- `bun scripts/contraste.ts` pasó con 98 de 98 pares.
- `cargo check` en `src-tauri/` pasó con dos avisos previos a esta fase. Las regresiones de Rust cubren aprobación, omisión de captura, permisos de caché de Vite y diagnóstico del supervisor.
- Se apagaron Tauri y el servidor de desarrollo. Se comprobó que el puente dejó de responder, que el puerto de desarrollo quedó libre y que el motor del tester tenía cero fases en curso.
