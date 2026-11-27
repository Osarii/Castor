# Quimera · sistema visual de operación

La interfaz es una mesa de revisión secuencial: proyectos y tareas a la izquierda, trabajo actual al centro y siguiente decisión claramente visible. Toda la composición explica el flujo proyecto → tarea → revisión → decisión.

## Marca y color

Usa logos reales `prototipo/src/lib/assets/logo-claro.png` y `logo-oscuro.png`. Paleta invariable: bosque `#0B3D2E`, hoja `#1E6B43`, lima `#7CB342`, crema `#F6F3E8`, salvia `#8FA89A`, ámbar `#B9791E`/`#E0AA5C`, azul `#4F7FA6`/`#86ADCF`. Los tokens CSS son semánticos y tienen variantes claras y oscuras. Fondo, superficie, texto, borde, acento, éxito, atención, información, error y foco mantienen contraste WCAG AA; estado nunca depende solo del color.

## Tipografía

Bricolage Grotesque en interfaz y encabezados: 12, 14, 16, 20, 28 y 36 px. JetBrains Mono solo para código, ramas y medidas, 12–13 px. Escala legible, con altura de línea 1.45 y pesos 400–700.

## Espacio y forma

Escala base 4 px: 4, 8, 12, 16, 24, 32, 40, 48. Paneles 10–14 px, controles 8 px, estados en píldora. Borde/superficie separa regiones; sombra sutil solo en capas superpuestas.

## Interacción y movimiento

Cada vista tiene una sola acción primaria; «Siguiente paso» explica el motivo y cualquier gasto de cuota. Tareas y fases presentan estado escrito. Escape regresa. Foco visible y nombres ARIA en controles. Cambios 150–220 ms; movimiento reducido elimina rotaciones y desplazamientos no esenciales.

## Composición

Navegación por proyectos y tareas; encabezado con búsqueda, avisos y tema; contenido en panel principal; pestañas por tarea; siguiente paso en franja horizontal. A 1100 px se compacta la navegación; a 720 px aparece menú móvil. Reuniones, Reportes y Biblioteca usan los mismos tokens y controles.

La ficha de decisiones y límites está en [docs/rediseno-visual.md](docs/rediseno-visual.md).
