# Ventanas: mosaico automático y apertura directa

Cambios limitados a `prototipo/src` y este informe. No se tocaron Rust,
`modulos/tablero`, `Logo.svelte`, recursos gráficos, dependencias ni servicios.
Se mantienen las firmas de `abrirTrabajo` y `abrirTareaTablero`.

## Comportamiento

- Trabajo y paneles comparten el mismo mosaico. Abrir, cerrar, minimizar o
  restaurar recalcula todas las ventanas disponibles y quita la maximización
  de las visibles. Enfocar una ventana que ya estaba visible conserva el
  acomodo manual. «Organizar ventanas» vuelve a repartirlas.
- Una ocupa toda el área; dos quedan lado a lado; tres forman dos filas y la
  tercera ocupa toda la fila inferior; cuatro forman una rejilla. Para cinco
  o más se añaden filas con el mismo criterio. Solo quedan las separaciones
  de 12 px del diseño existente, sin celdas vacías.
- Si no caben celdas de 320 × 240 px, solo se muestra la enfocada. Las demás
  siguen accesibles desde la barra. Se conserva también el modo compacto
  existente para pantallas de hasta 720 px.
- Cada arranque comienza en mosaico: no se aplican las posiciones manuales
  antiguas. Se conservan destinos, pestañas, ventanas vacías y minimizadas
  mediante la persistencia existente. Los paneles mantienen su ciclo de
  sesión anterior; no se agregó persistencia nueva para ellos.
- «Nueva ventana» permanece fuera del tramo desplazable de ventanas de la
  barra superior. Abre una navegación vacía con la lista existente de tareas.
  Elegir una tarea la abre en esa ventana; elegir una ya abierta enfoca la
  otra sin sustituir el contenido de la vacía.
- Al alcanzar cuatro ventanas de trabajo, incluida la principal, el botón
  muestra «Máximo 4», expone `aria-disabled` y al pulsarlo explica que hay que
  cerrar una. Las ventanas minimizadas también cuentan para ese límite.
- Atajo nuevo: **⌘⌥N / Ctrl+Alt+N**, anunciado en el tooltip y en la paleta.
  Se revisaron los manejadores existentes: ⌘N sigue creando tareas y ⌘⇧N
  sigue abriendo notas. Se usa `code: KeyN` para reconocer la tecla física
  también cuando Opción modifica el carácter producido en macOS.
- Se conservan el menú contextual y ⌘/Ctrl+clic del árbol. Su botón de abrir
  en otra ventana tiene ahora fondo, borde y un objetivo de 32 px, siempre
  visible. La lista reutilizada solo responde al teclado cuando su contexto
  está enfocado y visible.

## Decisiones de coste y movimiento

El reacomodo es inmediato: no se anima ancho/alto ni se añaden mediciones,
temporizadores o dependencias. Se mantienen las animaciones existentes y sus
comprobaciones de movimiento reducido. La ventana que se minimiza conserva
su geometría y permanece sobre el mosaico durante el vuelo, incluyendo su
cristal; el redimensionado manual sigue usando el contorno existente.

No se agregaron cargas iniciales de módulos: la ventana vacía reutiliza
`Lista.svelte`, que ya se carga bajo demanda. No se midieron arranque, RAM,
CPU ni fluidez nativa; no se afirma una mejora cuantificada de rendimiento.

## Verificación

Desde `prototipo/`:

- `bun test src`: **328 aprobadas, 0 fallos**. Casos de 1–6 ventanas en áreas
  anchas, angostas, bajas y sin medir; límites, ausencia de solapes, expansión
  de la última fila y umbral exacto del tamaño mínimo. Apertura vacía,
  selección local, tarea ya abierta, máximo, persistencia/restauración de
  vacías y eventos de reorganización tanto de trabajo como de paneles.
- `bun run check`: **0 errores y 0 advertencias**; ningún archivo supera
  950 líneas.
- `bun run build`: **correcto**, con entradas de escritorio y móvil.
- `git diff --check`: correcto. Detector mecánico de interfaz sin hallazgos;
  no sustituye una comprobación visual.

## Pendiente de verificación visual

No se abrió la app nativa ni se ejecutaron Playwright, Node, Chromium,
Electron, servicios reales o pruebas Rust. Queda por verificar en la app:
distribuciones con tareas y paneles reales, apertura desde paleta y atajo del
sistema, foco con teclado, texto al 150 %, temas claro/oscuro, arrastres,
contorno de tamaño, vuelo con cristal y cambios rápidos de minimizar/restaurar
con movimiento normal y reducido. Tampoco se probó en teléfono.

La decisión ante la falta de revisión humana fue conservar los espacios y
materiales existentes, mostrar una sola ventana cuando no cabe el mosaico y
priorizar un reacomodo inmediato sobre una animación de tamaños.
