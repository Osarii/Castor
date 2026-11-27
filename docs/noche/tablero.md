# Tablero de fases de todos los proyectos

Se recuperó el formato de tabla del antiguo bloque «Proyectos», sin restaurar
el Panel ni el lienzo. Solo se modificó código de `prototipo/src` y este informe.

- Acceso «Tablero» en Vistas, en la paleta y en el lanzador de paneles existente.
- Una agrupación por proyecto y una fila por tarea, con ambos nombres navegables.
  También aparecen proyectos sin tareas y tareas sin fases, con mensajes claros.
- Columnas ordinales hasta el plan más largo: cada fila conserva exactamente el
  orden de `objetivo.tareas`. Un guion indica una fase que no existe en ese plan.
  No se usan las cuatro etapas antiguas ni se infieren avances.
- Estados mediante `etiquetaEstadoTarea` y los mismos tokens de color de
  `FasesResumen`. El criterio aparece al pasar el puntero y en el nombre accesible
  del botón. Tabla semántica, foco visible, región desplazable con teclado y
  primera columna fija; tamaños adaptados a ventanas estrechas.
- Una celda abre Fases, restaura y enfoca la ventana que ya contiene esa tarea y
  despliega su fase en el panel existente. El foco se lleva a esa fase. Si la
  tarea aún no está abierta, se utiliza la ventana principal, sin crear ventanas
  adicionales ni superar su límite. El nombre del proyecto abre su tablero local.
- Se reutiliza `VentanaEscritorio`: minimizar, maximizar, restaurar, cerrar y
  guardar posición/tamaño con el comportamiento de los demás paneles. No se
  añadió persistencia independiente de ventanas ni de datos del motor.

## Coste y datos

El componente se importa al abrirlo. Minimizarlo desmonta la tabla y sus
derivaciones; restaurarlo la reconstruye desde el estado compartido (el
desplazamiento de la tabla no se conserva). No contiene sondeos, suscripciones
remotas, cargas de historial, temporizadores ni llamadas a servicios.
Consume `tareasVisibles()`, la lista existente de proyectos y las referencias a
las fases ya cargadas. El sondeo compartido de App sigue siendo el único que
actualiza la lista. No se copiaron historiales ni se añadieron dependencias.

Abrir el detalle de una fase conserva la lectura de evidencias que ya hacía
`FasesResumen`; el tablero no inicia agentes ni aprueba fases.

## Decisiones sin consulta nocturna

- «Fase 1», «Fase 2», etc. representan posiciones del plan de cada tarea,
  no fases equivalentes entre distintos proyectos. El criterio identifica el
  contenido real de cada celda.
- Se conserva el orden de proyectos de la app y el orden de tareas que devuelve
  `tareasVisibles()`. No se añadió una clasificación ni filtros nuevos.
- «Persistir como las demás» se interpreta como reutilizar el guardado de
  geometría existente. La apertura del panel y el estado maximizado tienen el
  mismo ciclo de vida que los otros paneles; no se introduce otro formato local.

## Verificación

- `bun test src`: 324 pruebas en verde, incluidas agrupación, varios planes,
  todos los estados del motor, planes vacíos, proyectos sin tareas, referencias
  compartidas, orden real y navegación entre ventanas sin duplicados.
- `bun run check`: sin errores ni advertencias; comprobación de tipos, accesibilidad estática y límite de
  950 líneas por archivo.
- `bun run build`: compilación de producción con el tablero en un bloque diferido
  (4,69 kB de JavaScript y 2,52 kB de CSS antes de gzip).
- `git diff --check`: sin errores de espacios.
- Detector estático de diseño: solo señaló la línea vertical preexistente de la
  cronología de `FasesResumen`; se conservó el diseño del compañero.
- Revisión independiente del código: detectó y se corrigió el cierre prematuro
  del panel al montar una tarea en ventana estrecha. La segunda revisión dio
  esa corrección por resuelta; no constituye una aprobación visual.

No se ejecutaron Node, Playwright, Chromium, Electron, instalaciones, migraciones,
servicios reales ni comandos de escritura de Git. Rust no se modificó.

## Pendiente de verificación visual

No se abrió una sesión gráfica de la app ni se usaron datos reales. Quedan por
comprobar visualmente los temas claro/oscuro, el contraste efectivo, texto al
150 %, lectores de pantalla, desplazamiento horizontal y columna fija con
muchas fases, foco tras cargar Fases, animaciones y geometría de ventanas en
Tauri y el comportamiento táctil en Android. La revisión de código y los checks
no sustituyen esas comprobaciones. Tampoco se midieron arranque, memoria o
fluidez en hardware real ni se comparó el tamaño total con una compilación base.
