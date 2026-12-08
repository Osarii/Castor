# Verificación de escritorio · 01j

«Sí» se comprobó en el código o en pruebas. «No» identifica un criterio ausente o que la vista delega a otra superficie. «No se pudo comprobar» indica una comprobación pendiente en macOS. El sandbox devolvió `EPERM` al abrir el puerto local del puente de UI.

| Punto de la skill | Hoy | Lista de fuentes | Conversar / Coordinar |
| --- | --- | --- | --- |
| **Estructura** | | | |
| Sin portada, lema, tarjetas flotantes ni «Ver todos» | Sí | Sí | No, Coordinar conserva su introducción y sus tarjetas |
| Abre en trabajo útil | Sí, cola de decisiones, actividad y cierres | Sí, destinos, proyectos y agentes de interés operativo | Sí, historial y planificador |
| Ubicación y fila seleccionada claras | Sí, Hoy queda marcado en fuentes y las filas responden al foco | Sí, `aria-current` | Sí, título y selección en fuentes |
| Una primaria con `--boton-pri` | Sí cuando hay una decisión, «Revisar siguiente» | No, la lista navega | No, Coordinar conserva controles propios además de «Crear conversación» |
| Propiedades de la selección en el inspector | Sí, al abrir una fase y desplegar el inspector | Sí, al seleccionar un proyecto o un agente con inspector abierto | No, propuesta y plan se revisan en línea |
| Divisores de 1 px o cambios de superficie | Sí | Sí | No en las tarjetas de Coordinar |
| Ajustes en ventana propia con ⌘, | No, sigue integrado en el armazón | No, el pie abre Ajustes integrado | No, sigue integrado en el armazón |
| **Puntero y selección** | | | |
| Flecha en controles y mano solo en enlaces externos | Sí | Sí | Sí |
| Barras, títulos y botones sin selección de texto | Sí por CSS | Sí por CSS | Sí por CSS |
| Contenido útil seleccionable y copiable | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Sin rebote ni zoom de teclado o pellizco | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Arrastre de la barra y semáforos libres | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| **Teclado y sistema** | | | |
| Clic derecho abre un menú nativo útil | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Acciones de la pantalla en el menú nativo | Sí, Hoy y Revisar siguiente | Sí, destinos principales | Sí, ⌘2 y ⌘⇧2 |
| ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Foco visible con `:focus-visible` | Sí | Sí | Sí |
| Selección y acentos atenuados sin foco | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Tema, transparencia y movimiento según preferencias | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| **Velocidad percibida** | | | |
| Cambio de vista sin spinner global ni recarga | Sí | Sí | Sí |
| Navegación de 150 ms o menos | No se pudo comprobar. La entrada de filas dura hasta 145 ms por configuración | No se pudo comprobar. Entrada y salida de agente de 120 y 100 ms por configuración | No se pudo comprobar |
| Carga en su fila o panel | Sí | Sí | Sí |
| **Trabajo agéntico y auditoría** | | | |
| Decisión, ejecución y VERIFIED distinguibles | Sí, tres grupos | No, la lista indica decisiones y actividad; los cierres están en Hoy | No, muestra su propio flujo |
| Tres estados del agente con datos reales | No, Hoy resume actividad y atención | No, muestra dos por el encargo y remite reposo a Ajustes › Agentes | No, muestra disponibilidad |
| Alcance visible antes de aprobar | Sí, «Revisar» abre Fases | No, remite al área de trabajo | Sí, propuesta y plan en línea |
| Veredicto, criterios, evidencia y salto al diff | No, la fila abre Fases | No | No |
| Diff con ruido separado y notas por línea | No, corresponde a Cambios | No | No |
| Hitos resumidos con traza completa a un clic o atajo | Sí, la fila en marcha muestra el último hito y abre la fase | No | No |
| Modelo, rama o worktree, contexto y motivo de bloqueo | No, muestra modelo y rama disponibles y el motivo en decisiones; el contexto completo está en Fases | No, muestra estado y motivo disponible | No |
| Caché y gasto nuevo diferenciados al haber dato | Sí, consumo del día distingue entrada/salida y caché | No, corresponde a la barra de estado y Consumo | No |
| **Identidad** | | | |
| Colores con tokens | Sí | Sí | Sí en el encabezado revisado |
| Acento para selección, foco, acción o atención | Sí | Sí | Sí en el encabezado |
| Movimiento localizado y sin bloquear | No se pudo comprobar en el WebView | No se pudo comprobar en el WebView | No se pudo comprobar en el WebView |
| Interfaz de 13 px, metadatos de 11–12 px y cifras tabulares | Sí | Sí | Sí en el encabezado y el historial |
| **Proyecto** | | | |
| Datos reales y ausencias explícitas | Sí | Sí | Sí |
| Controles funcionales | Sí | Sí | Sí |
| Español neutro | Sí | Sí | Sí en el encabezado revisado |
| Roles accesibles y contraste | Sí por código y contraste de tokens | Sí por código y contraste de tokens; material compuesto pendiente | Sí en el encabezado por código y contraste de tokens |
| Hasta 950 líneas y sin dependencias nuevas | Sí | Sí | Sí |
