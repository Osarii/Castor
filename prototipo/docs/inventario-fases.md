# Inventario de Fases antes del rediseño

Fuente: `src/lib/modulos/tablero/Tablero.svelte`, `ResumenTablero.svelte` y `tableroModelo.ts` en `08bd0744`. «Destino» es lo que muestra `propuesta-fases.html`.

| Función actual | Destino |
|---|---|
| Buscar por proyecto o título de tarea, sin importar tildes | Igual, arriba de la lista |
| Filtrar: Todas, Te necesitan, En curso, Verificadas, Fallidas, con cuenta de tareas | Igual; los filtros en cero no se muestran, salvo el elegido |
| Cuatro tarjetas con las mismas cuentas | Se quitan: repiten los filtros |
| Lo que te necesita va primero, entre proyectos y entre tareas | Igual |
| Plegar un proyecto y recordarlo (`quimera-tablero-plegados-v1`) | Despliega sus tareas en la lista; misma clave guardada |
| Aviso si no se pudo guardar el plegado | Igual |
| Abrir el proyecto | Botón «Abrir proyecto» |
| Abrir la tarea en sus fases | «Ver las fases» |
| Abrir una fase | Clic en la fase |
| Avance `n/total` y barra | Figura y cuenta en cada fila |
| Estado y criterio de cada fase | Título completo y estado; el criterio completo, en la ayuda |
| Tarea sin fases; proyectos sin tareas | Fila con «Sin fases todavía» |
| Todos los estados del motor, también descartada, parcial y bloqueada | Igual, con su nombre |
| Cargando, error con últimos datos, reintentar | Igual |
| Sin proyectos; sin resultados y limpiar filtros | Igual, con el estilo nuevo |
| Ver consumo, Actualizar, Crear proyecto | Igual, en la barra |
| Teclado: tabulador y flechas para desplazar | Flechas para recorrer la lista, tabulador al detalle |
| Lector de pantalla: tabla con encabezados, botones con estado y criterio | Lista y detalle con las mismas lecturas |

Aprobar o continuar **no existe hoy** en Fases. La propuesta lo agrega con `BotonAccionHoy`, solo cuando el motor lo permite.

## Agregado al construirla

- Un proyecto que pasa de un estado a otro lo hace con una animación. El detalle está en `catalogo-movimiento.md`.
- Doble clic en una fila abre el proyecto y el clic derecho muestra su menú.
- «Te necesitan» incluye también las fases fallidas y las auditorías incompletas. Una auditoría que el motor ya está repitiendo cuenta como «En curso», y una tarea en pausa o detenida ya no.
- El inspector arranca cerrado, como en Hoy, y comparte con Hoy la elección guardada.
- Ensayo visual: `tests/design/fases.html?estado=trabaja|alerta|reposo&tema=dark|light`, con `&varias=1` o `&vacio=1`. En la consola, `cambiar('trabaja' | 'alerta' | 'lista')` muestra la animación.
