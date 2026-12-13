---
name: feedback-motor-movimiento
description: toda animación de Quimera usa su motor de movimiento propio (src/lib/ui/movimiento, catálogo en docs/catalogo-movimiento.md); los briefs deben exigirlo
metadata:
  type: feedback
---
Jared (2026-12-10), al pedir una barra de progreso animada: «recuerda el motor de animaciones propio».
**Why:** Quimera tiene un motor propio (`src/lib/ui/movimiento/`, reexportado por `src/lib/ui/animar.ts`) con tokens (`pulso`, `control`, `panel`, `momento`, `salida`, `confirmar`), acciones como `progreso`, `contar`, `flip`, `relleno`, y respeta el movimiento reducido. Las animaciones sueltas con `@keyframes` rompen la coherencia y pueden causar fallos de pintado en la Mac Intel.
**How to apply:** todo brief de UI con movimiento manda a leer `docs/catalogo-movimiento.md` y a usar el motor; lo que falte se agrega dentro del motor con su prueba y su fila en el catálogo. Ver [[integrado-subido-2026-12-10]].
