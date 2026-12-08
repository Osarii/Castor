# Verificación del escritorio · 01g

Ajustes usa una lista vertical de categorías dentro de la ventana principal. Así quedan visibles los siete rótulos con la lista de fuentes abierta. Cuotas y Cupos y modelos comparten una categoría con un control segmentado. Consumo tiene el proveedor a la izquierda y su detalle a la derecha. El historial principal incluye las categorías y se puede recorrer hacia atrás con ⌘[ o Esc. El clic derecho del engrane ofrece Ajustes, Cuentas de IA, Consumo, Cuotas y Teléfono.

La configuración de Tauri conserva el estado de la ventana principal. El panel rápido de la barra de menú es la única superficie flotante de Quimera. Las capacidades de escritorio declaran la ventana principal y el panel rápido, sin capacidades de Ajustes ni de ventanas auxiliares.

La barra omite porcentajes inválidos y ventanas de cuota cuyo reinicio ya pasó. El segmento muestra el proveedor, el porcentaje restante y el reinicio. La indicación al pasar el puntero identifica la cuenta y la ventana de cuota. Cuotas muestra el desglose de todas las cuentas. En anchos reducidos desaparecen primero las verificaciones, luego el consumo y luego los agentes. Hoy muestra los grupos vacíos en la línea de su título y usa la cuota más baja en el resumen superior. El inspector conserva el detalle de cuotas por cuenta.

## Lista de la skill

«Sí» indica que se comprobó en el código o con las pruebas. «No se pudo comprobar» indica que hace falta el WebView de macOS. La ubicación de Ajustes se evalúa con la decisión del encargo.

| Punto | Ajustes | Consumo | Barra de estado | Hoy |
| --- | --- | --- | --- | --- |
| **Estructura** | | | | |
| Sin portada, lema, tarjetas flotantes ni «Ver todos» | Sí | Sí | Sí | Sí |
| Abre en trabajo útil | Sí | Sí | Sí | Sí |
| Ubicación y selección identificables | Sí, categoría y título | Sí, proveedor y título | Sí, título de cada destino | Sí, fuente Hoy y destino de la fila |
| Una acción principal visible | No, Cuentas agrupa acciones de sesión | Sí, Actualizar | No, son accesos de estado | Sí, Revisar siguiente o Crear proyecto |
| Propiedades de selección en inspector | Sí en Agentes | Sí, detalle lateral del proveedor | No, enlaza al detalle | Sí, inspector de resumen o de la fase al abrir la fila |
| Divisores o cambios de superficie | Sí | Sí | Sí | Sí |
| Ajustes dentro de la ventana, accesible desde el engrane y ⌘, | Sí | Sí | Sí | Sí |
| **Puntero y selección** | | | | |
| Flecha en controles y mano en enlaces externos | Sí | Sí | Sí | Sí |
| Arrastre en controles, títulos y barras sin seleccionar texto | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| El contenido técnico se puede seleccionar y copiar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Sin rebote ni zoom de ventana | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Arrastre de la barra superior con semáforos libres | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| **Teclado y sistema** | | | | |
| Menú contextual nativo útil | No se pudo comprobar, implementado en el engrane | No se pudo comprobar, implementado en proveedores | No se pudo comprobar, implementado en Agentes, Consumo y Cuotas | No se pudo comprobar, implementado en filas |
| Acciones registradas en menú nativo | Sí, Ajustes, Cuentas, Cuotas y Teléfono | Sí, Consumo | Sí, destinos de los segmentos | Sí, Hoy y siguiente decisión |
| ↑/↓, ↩, Esc, ⌘K, ⌘F y ⌘, | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Foco visible con teclado | Sí | Sí | Sí | Sí |
| Selección y acentos atenuados sin foco | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Tema, transparencia y movimiento reducido según sistema | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| **Velocidad percibida** | | | | |
| Cambio sin spinner global ni recarga | Sí | Sí | Sí | Sí |
| Navegación en 150 ms o menos | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Carga localizada sin bloquear | Sí, categoría | Sí, lectura | Sí, estado por segmento | Sí, cola y bitácora |
| **Trabajo agéntico y auditoría** | | | | |
| Decisión, ejecución y VERIFIED visibles | No | No | No, ejecución y verificaciones tienen contador | Sí, tres grupos |
| Estados reales por agente | Sí, categoría Agentes | No | No, muestra el conteo de actividad | Sí, en el resumen o inspector |
| Alcance visible antes de aprobar | No | No | No | No, la confirmación directa muestra el título y el posible uso de cuota |
| Veredicto, criterios, evidencia y enlace al diff | No | No | No | No, la fila lleva a la fase |
| Diff separa ruido y permite notas de línea | No | No | No | No |
| Hitos y traza completa bajo demanda | No | No | No | No, la cola muestra el último hito y enlaza a la fase |
| Modelo, rama, contexto y motivo de bloqueo visibles | No | No | No | No, muestra modelo y motivo cuando están disponibles |
| Distinción de caché y gasto nuevo | No | Sí, desglose de tokens | Sí, en texto de consumo cuando hay datos | Sí, en resumen de consumo |
| **Identidad** | | | | |
| Colores con tokens | Sí | Sí | Sí | Sí |
| Acento para selección, foco, acción o atención | Sí | Sí | Sí | Sí |
| Movimiento expresivo localizado y sin bloquear | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar | No se pudo comprobar |
| Texto y metadatos con escala de escritorio y cifras tabulares | Sí | Sí | Sí | Sí |
| **Proyecto** | | | | |
| Datos reales y ausencias explícitas | Sí | Sí | Sí | Sí |
| Controles con acción | Sí | Sí | Sí | Sí |
| Español neutro | Sí | Sí | Sí | Sí |
| Roles y contraste de los tokens | Sí | Sí | Sí | Sí |
| Hasta 950 líneas y sin dependencias nuevas | Sí | Sí | Sí | Sí |

El entorno devolvió `EPERM` al abrir un puerto de loopback, necesario para el puente de UI. Quedan pendientes la inspección nativa, los gestos, los menús, el foco y la medición de los cambios de vista. La duración configurada para la transición común es de 128 ms.

Los límites de error muestran el detalle técnico y permiten reintentar dentro de la vista o pestaña. Las importaciones de las secciones tienen un plazo de ocho segundos. Si un esqueleto bajo un límite de error permanece visible ocho segundos, lo reemplaza un aviso local. Una respuesta tardía puede completar la carga y retirar el aviso. Al salir, se cancela el plazo del esqueleto.

La prueba de humo estática compila para cliente las vistas de ambos registros y sigue las importaciones directas a componentes Svelte locales. Busca referencias anticipadas a `$state` y `$state.raw` en la inicialización, incluidos callbacks pasados a funciones durante el montaje. Cubre el patrón de Conversar y las lecturas en `$effect.pre`. No hay un DOM de prueba instalado para ejecutar el montaje. Una prueba aparte verifica el vencimiento y la cancelación del plazo del esqueleto.

## Resultados

- `bun test src` pasó las 856 pruebas, incluido el inventario de movimiento.
- `bun run check` terminó con 0 errores y 0 avisos.
- `bun scripts/lineas.ts` comprobó 1101 archivos. El más largo tiene 939 líneas.
- `bun scripts/contraste.ts` comprobó 98 pares sin fallos.
- `bun run build` generó la aplicación. Vite avisó que `NuevaTarea.svelte` ya tiene importaciones estáticas y dinámicas.
- `cargo check --locked` de `src-tauri` terminó sin errores. Informó dos avisos preexistentes en `fiber-rs/src/api.rs` y `src-tauri/src/objetivos/despacho.rs`.
