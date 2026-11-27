# Pulido del Tablero de fases

Solo se modificaron `prototipo/src/lib/modulos/tablero/**` y este informe.
No se tocó `lib/shell/**`, Rust ni los contratos del motor.

## Cambios

- Proyecto una sola vez por grupo, con número total de tareas y fases verificadas/total.
  Grupos plegables con preferencia validada en `localStorage`; si falla el guardado,
  se informa y el cambio dura la sesión. Plegar desmonta las filas.
- Títulos abreviados con el helper existente, máximo dos líneas, texto original
  en el tooltip nativo y en el nombre accesible. Avance por tarea con fracción
  y barra nativa fina; solo las fases `verificada` suman avance.
- Cada fase muestra su criterio real en dos líneas y estado con icono y texto,
  además del color. Columnas de ancho controlado y celdas de altura uniforme.
- Resumen de tareas pulsable (Todas, Te necesitan, En curso, Verificadas,
  Fallidas), combinado con búsqueda por proyecto o título completo, sin distinguir
  mayúsculas o tildes. Contadores calculados después de buscar, antes de filtrar.
- Atención primero dentro de cada proyecto y proyectos con atención primero;
  los empates conservan su orden. El orden real de fases no se modifica.
  Proyectos realmente sin tareas al final, en una sola línea desplazable.
- Botón visible por tarea y ⌘/Ctrl + clic en título o fase llaman a `abrirTrabajo`
  ya exportado. Se respetan su límite de ventanas y recuperación de tareas abiertas.
  El clic normal conserva la navegación a Fases y el foco de fase existente.
- Consulta de contenedor propia: hasta 44 rem pasa a lista apilada con número
  de fase visible y sin huecos de columnas ausentes. No depende del viewport.
  Se conservan tabla semántica, etiquetas, foco visible y controles táctiles.
- Colores mediante tokens actuales; iconos, tipografía y superficies existentes.
  Referencia de dirección: [Deska](https://deska.dev/), sin copiar recursos.

## Decisiones nocturnas y coste

Los contadores indican tareas, no fases. Una tarea puede pertenecer a varios
filtros si sus fases tienen distintos estados. «Verificadas» exige un plan no
vacío con todas sus fases verificadas; las descartadas no suman avance.
«Fallidas» exige al menos una fase fallida. «Te necesitan» incluye espera o
bloqueo del objetivo, fases esperando aprobación, bloqueadas, parciales y fases
pendientes de revisión manual sin intentos. Se incluye parcial por requerir revisión.
El encabezado del grupo conserva los totales completos aunque se filtren sus filas.

Se mantiene la carga diferida y el estado compartido ya cargado. Sin sondeos,
servicios, temporizadores, dependencias ni copias de historiales. Se eliminó la
matriz de referencias rellenada con nulos: ahora cada fila conserva directamente
el arreglo original de fases. Búsqueda y filtros reutilizan esas referencias.
No se agregaron animaciones ni efectos gráficos costosos.

## Verificación

- `bun test src`: 328 pruebas aprobadas. Cobertura del modelo: orden estable,
  agrupación, referencias compartidas, filtros combinados, búsqueda, contadores,
  avance, planes vacíos, estados reales y revisión manual.
- `bun run check`: cero errores y cero advertencias; ningún archivo supera 950 líneas.
- `bun run build`: producción compilada. El tablero permanece en un bloque
  diferido (aproximadamente 10,9 kB de JS y 6,1 kB de CSS, antes de gzip;
  aproximadamente 4,2 y 1,6 kB comprimidos).
- `git diff --check`: sin errores de espacios. Detector estático de diseño sin hallazgos.

No se ejecutaron Node, Playwright, Electron, Chromium, instalaciones, migraciones,
servicios reales ni operaciones de escritura de Git. Rust no se modificó.

## Pendiente de verificación visual

No se abrió una sesión gráfica de Tauri o Android. Falta validar con datos reales
los temas, contraste efectivo y paletas accesibles, texto al 150 %, lectura de la
lista con lector de pantalla, tacto, tooltip, persistencia tras reabrir, ⌘ + clic,
límite de ventanas y foco al navegar a una fase. Tampoco se midieron arranque,
memoria o fluidez en hardware ni se comparó el tamaño total con una compilación
base equivalente. El código mantiene el bloque diferido y reduce referencias
auxiliares, pero los checks estáticos no prueban ausencia de regresiones de rendimiento.
