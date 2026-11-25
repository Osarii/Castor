# Informe A1 · botón de proyecto y paleta

Rama: `logica/ui-a1`  
Resultado: no se cambió código; la discrepancia apunta a una identificación equivocada del control.

## Hallazgo

El reporte indica que al pulsar en el árbol lateral «Castor: actividad en vivo, Paso 0.» se abre la paleta de comandos en vez del tablero. La cadena completa no aparece en `prototipo/src` ni en los documentos guía. En particular, «actividad en vivo» sí se usa para la vista de actividad de una corrida, y «Paso 0» aparece en documentación de una verificación real, pero no como etiqueta del botón de proyecto.

## Evidencia y ubicación

- [`prototipo/src/lib/shell/Arbol.svelte:32`](../prototipo/src/lib/shell/Arbol.svelte#L32): el botón `.nombre` muestra `{p.nombre}` y su `onclick` ejecuta `irProyecto(p.id)`. No tiene etiqueta accesible adicional que cambie su nombre; el nombre visible/accesible es el nombre del proyecto.
- [`prototipo/src/lib/estado/navegacion.svelte.ts:44`](../prototipo/src/lib/estado/navegacion.svelte.ts#L44): `irProyecto` establece el proyecto seleccionado y el tablero (`pestana: 'lienzo'` por defecto, `pantalla: 'lienzo'`).
- [`prototipo/src/lib/shell/Paleta.svelte:72`](../prototipo/src/lib/shell/Paleta.svelte#L72): la paleta se presenta como diálogo con `aria-label="Buscar o ejecutar"`; sus opciones de proyecto, en la línea 34, llaman también a `irProyecto(x.id)`.
- [`prototipo/src/lib/shell/Arbol.svelte:36`](../prototipo/src/lib/shell/Arbol.svelte#L36) y [`BarraTitulo.svelte:25`](../prototipo/src/lib/shell/BarraTitulo.svelte#L25): el control que abre la paleta está separado y se llama «Buscar o ejecutar».
- [`docs/tester-ui-casos.md`](tester-ui-casos.md): indica que el botón con el nombre del proyecto abre el proyecto y que el tablero es la vista sin tarea.
- [`docs/rediseno-ui.md`](rediseno-ui.md): define proyecto → pestañas de tarea y tablero refluido como vista de proyecto.

## Interpretaciones

1. **Error de producto:** el tester pulsó el botón de nombre del proyecto y se abrió la paleta. Si el reporte describe fielmente ese clic, existiría un fallo no reproducible desde el handler inspeccionado; haría falta una captura o una repetición que identifique el elemento accesible exacto.
2. **Control confundido:** «Castor: actividad en vivo, Paso 0.» corresponde a contenido/estado de actividad o a otro control, no al botón `.nombre` del proyecto. La paleta tiene otro nombre accesible y otro handler; también puede haberse abierto por el atajo ⌘K/⌘J o el botón «Buscar o ejecutar».

## Recomendación

No modificar código con la evidencia disponible. El comportamiento implementado coincide con ambos documentos guía y los nombres/handlers separan claramente el proyecto de la paleta. Repetir la prueba localizando `button` por el nombre visible del proyecto y registrar el `ui_snapshot` inmediatamente antes y después; si confirma que ese botón activa el diálogo «Buscar o ejecutar», entonces corregir el handler compartido y añadir una comprobación de navegación.
