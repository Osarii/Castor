Sí: implementa la tarea descrita en este encargo, completa.

# Encargo: tablero de las IAs por proyecto

Un tablero dentro de Quimera que muestra qué hacen los agentes, qué falta, qué está hecho y qué falla. **Se llena solo** con los datos del motor; los agentes no crean ni mueven tarjetas. Depende de la Fase 5 de `encargo-motor-ahorro-cuota.md` (`estado.md`).

## Dónde
Otra vista de la lista de tareas del proyecto (`src/lib/modulos/proyecto/TableroProyecto.svelte`): control «Lista / Tablero», con Lista por defecto y la elección recordada por proyecto. No es una sección nueva. No confundir con `src/lib/modulos/tablero` ni con `integraciones/trello`, que no se tocan. Quimera ya tuvo un kanban por proyecto: las tarjetas guardadas (`kanban` en `TableroProyecto.svelte`) se conservan sin pérdida; si su formato lo permite, muéstralas como tarjetas manuales.

## Columnas y origen de los datos
- **Por hacer:** fases y pasos pendientes del plan.
- **Haciendo:** fase en curso, con agente y paso actual (`AvanceFaseActiva`, `avance_fase.rs`).
- **En revisión:** la etapa de auditoría está activa.
- **Falla:** fallida, bloqueada, parcial o auditoría incompleta, con el motivo en simple (`motivoLegible`). También lo que espera una decisión de Jared, con su etiqueta.
- **Hecho:** solo fases que el motor marcó como verificadas.

Una tarjeta es una fase; sus pasos van dentro. Reutiliza `tableroModelo.ts`, `estadosFase`, `colorEstado` y los componentes actuales. La asignación de columna es una función pura con pruebas que cubre todos los valores de `EstadoTarea`.

## Notas de los agentes
Al abrir una tarjeta se ven las notas del relevo (`estado.md`): qué averiguó, qué decidió, qué no funcionó, qué falta. Son texto del agente: se muestran como texto plano escapado, con agente y hora, y nunca cambian el estado. Si el relevo trae problemas fuera de la tarea, aparecen como **propuestas** que Jared acepta (crea una tarjeta en Por hacer) o descarta. Agrega esa sección a `estado.md` dentro de su límite de tamaño.

## Lo que hace Jared
Crear tarjetas manuales, comentar, editar, ordenar Por hacer y borrar las suyas. Una tarjeta manual no lanza agentes sola; ofrece «Crear tarea», que abre el flujo existente con el texto. Arrastrar no cambia el estado de una fase del motor. Todo lo que se puede hacer arrastrando se puede hacer con teclado o menú.

## Reglas
- El tablero no se agrega a la consigna de ningún agente.
- Persistencia local con el mecanismo de datos que ya usa el proyecto; sin Supabase ni migraciones remotas.
- Sin sondeos nuevos: usa los eventos y estados que ya llegan a la interfaz.
- Svelte sin dependencias nuevas. Animaciones solo con `src/lib/ui/movimiento`. Sin bordes que brillan, sin glass; debe verse como app de escritorio.
- Textos en español simple, sin registros técnicos. Estados vacíos claros. Ancho estrecho: columnas con desplazamiento horizontal.

## Anti-regresión
La vista Lista queda idéntica y por defecto. Los conteos de bun, svelte-check, fiber-rs y src-tauri no bajan. Pruebas nuevas: columna por estado, notas escapadas, tarjetas antiguas conservadas, propuestas, orden manual y elección de vista.
