# Esferas de puntos (puntos.ts)

Geometría y movimiento portados del componente `thinking-orbs` de Yogesh (`@yogesharc/thinking-orbs`, https://github.com/yogesharc/thinking-orbs), licencia MIT en `puntos.LICENSE`.

Cambios del port: sin React ni `requestAnimationFrame` propio (el tiempo lo lleva el motor `src/lib/ui/movimiento/` mediante `lienzoVisible` en `Orbe.svelte`), dibujo en canvas en lugar de SVG, y solo la representación de círculos sobre esfera (sin `shape` ni `render` personalizados). Reemplaza al motor anterior `thinking-orbs` 0.3.2 (Jakub Antalik).
