# Verificación del escritorio · 01h

«Sí» indica una comprobación por código o pruebas. «No se pudo comprobar» indica que falta observar la app en macOS. El sandbox devolvió `EPERM` al abrir el puerto local del puente de UI. Se incluye el estado de las superficies existentes para documentar los criterios de la skill que quedan pendientes.

| Punto | Lista de fuentes | Conversar | Coordinar |
| --- | --- | --- | --- |
| **Estructura** | | | |
| Sin portada, lema, tarjetas flotantes ni «Ver todos» | Sí | Sí, abre el historial o el compositor | No, conserva la introducción y las tarjetas del planificador |
| Abre en trabajo útil | Sí | Sí, recupera el historial local | Sí, abre el planificador |
| Ubicación y fila seleccionada claras | Sí | Sí, fila, título y modo | Sí, fila, título y modo |
| Una acción primaria visible con `--boton-pri` | No, es una lista de destinos | Sí, Crear conversación | No, Crear conversación compite con la acción del plan |
| Propiedades de la selección en el inspector | Sí para proyectos y agentes con inspector abierto | No, las propuestas se revisan en línea | No, el plan y el seguimiento están en el área de trabajo |
| Divisores de 1 px o cambios de superficie | Sí | Sí | No, el planificador agrupa pasos en tarjetas |
| Ajustes en su propia ventana, accesible con ⌘, | No | No | No |
| **Puntero y selección** | | | |
| Flecha en fila o botón y mano en enlaces externos | Sí | Sí | Sí |
| Arrastrar barras, títulos y controles sin seleccionar texto | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Seleccionar y copiar contenido útil | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Sin rebote ni zoom en la ventana completa | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Barra superior arrastrable con semáforos libres | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| **Teclado y sistema** | | | |
| Menú contextual nativo | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Acciones de navegación registradas en el menú nativo | Sí | Sí, ⌘2 | Sí, ⌘⇧2 |
| Operación con ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Foco visible mediante `:focus-visible` | Sí | Sí | Sí |
| Selección y acentos atenuados sin foco | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Tema, transparencia y movimiento según preferencias del sistema | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| **Velocidad percibida** | | | |
| Cambio de vista sin spinner global ni recarga | Sí | Sí | Sí |
| Navegación en 150 ms o menos | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Carga localizada | Sí | Sí, historial y respuestas | Sí, panel y respuestas del planificador |
| **Trabajo agéntico y auditoría** | | | |
| Decisión, ejecución y VERIFIED visibles a primera vista | No, muestra pendientes en Hoy y actividad por proyecto | No | No |
| Tres estados con datos reales por agente | Sí, cuando el registro entrega el estado | No | No, muestra disponibilidad de agentes |
| Alcance visible antes de aprobar | No, la aprobación ocurre en la vista de trabajo | Sí, propuesta de acciones | Sí, plan editable |
| Veredicto con criterios, evidencia y acceso al diff | No | No | No |
| Diff separa ruido y permite notas por línea | No | No | No |
| Hitos con traza completa a un clic o atajo | No | No, muestra pasos de herramienta | No |
| Modelo, rama, contexto y motivo de bloqueo visibles | No, muestra estado y motivo del agente cuando existe | No, muestra la herramienta de IA | No, muestra repositorio, base Git y contexto del plan |
| Caché y gasto nuevo diferenciados | No | No | No |
| **Identidad** | | | |
| Colores con tokens | Sí | Sí | Sí |
| Acento para selección, foco, acción o atención | Sí | Sí | Sí |
| Movimiento expresivo en su lugar y sin bloquear | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Texto de interfaz 13 px, metadatos 11–12 px y cifras tabulares | Sí | Sí | Sí |
| **Proyecto** | | | |
| Datos reales y ausencias explícitas | Sí | Sí | Sí |
| Controles funcionales | Sí | Sí | Sí |
| Español neutro | Sí | Sí | Sí |
| Roles accesibles y contraste de tokens | Sí | Sí | Sí |
| Archivos de hasta 950 líneas y sin dependencias nuevas | Sí | Sí | Sí |
