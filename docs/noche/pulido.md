# Pulido de Quimera · 29 de noviembre de 2026

## Interpretación y cambios

La carpeta estaba limpia al comenzar. Se continuó sobre la implementación
existente, respetando APARIENCIA-DESKA, ESCRITORIO-QUIMERA y ACCESIBILIDAD.
Se consultó [deska.dev](https://deska.dev/) como dirección de escritorio y
paneles; no se incorporaron código, textos ni recursos de esa página.
No se cambió la paleta ni los tokens de `prototipo/src/app.css`.

- **Solo texto:** retirada completa de la voz del asistente: botón, consentimiento,
  dictado, listeners de grabación, estado de escucha del panda, módulo y comando
  Rust, puente Objective-C, compilación de voz, claves de micrófono/Speech del
  Info.plist y pruebas exclusivas de voz. Se conservan texto, validación de acciones,
  cancelación al cerrar/perder foco/ocultar y el atajo Ctrl/⌘ + Alt + P.
  Se registró la decisión en [asistente.md](asistente.md). Interpreté «del
  asistente» como ese módulo: no retiré el dictado independiente de FDE,
  instrucciones de trabajo ni los flujos móviles de reportes.
- **Esquinas de uso de IA:** el botón `.isla` ya tenía radio de cápsula; su padre
  `.uso-ia` pintaba `var(--riel)` en un rectángulo sin radio. Ese fondo adicional
  explicaba las esquinas de la captura. Se quitó ese fondo, se redondeó el
  contenedor y el botón recorta sus hijos y pinta dentro del borde. No se añadieron
  máscaras, capas aceleradas ni blur. Los tooltips y el diálogo siguen fuera del
  recorte. Revisadas por código las píldoras compartidas, barras de cuota y
  actualización, riel, barra superior/inferior y cristal de ventanas: ya tienen
  radio propio o heredado; las barras de progreso recortan sus rellenos.
  El árbol ahora hereda el radio de su padre y deja el blur a la capa decorativa
  existente, evitando desenfoque anidado. La barra inferior declara también la
  propiedad prefijada de WebKit, como las otras barras.
- **Dos lupas:** eran navegador y «Buscar o ejecutar». Se conservaron ambos
  accesos porque hacen cosas distintas; el navegador lleva globo y la paleta,
  lupa. Se retiró el acceso duplicado del pie del árbol: permanece en la barra
  superior y en su atajo. Ctrl/⌘ + K, búsqueda web desde la paleta y los demás atajos siguen en
  sus manejadores existentes.
- **Globo del navegador:** icono Globe de la dependencia Lucide ya instalada,
  en acceso superior, pestaña, catálogo compartido de paneles (cabeceras,
  lanzador, barra inferior y ventanas de la paleta), comandos y resultados web,
  inicio de Internet e inicio y sitios recientes del navegador de proyecto.
  Atrás, adelante, recarga, protecciones y envío de búsqueda mantienen sus
  iconos de acción.
- **Ajustes:** acceso con engranaje, nombre unificado y estado actual accesible.
  Cinco grupos plegables con iconos: Cuenta y correo, Tu espacio, Agentes
  y ejecución, Avisos y permisos, Consumo de IA. Usan `details/summary` nativos:
  teclado y plegado sin biblioteca ni estado adicional. Se conservan montados
  los formularios al plegar, para no perder valores ni repetir sus consultas.
  Se mantienen cuentas de los tres proveedores, correo, fondo, accesibilidad,
  concurrencia, notificaciones, permiso de llavero y consumo.
- **Proyectos y tareas:** cabecera con identidad y cantidad real, filtros Todas/En curso/Te necesitan con conteos
  reales y limpieza del filtro cuando no hay resultados. Proyecto seleccionado,
  tareas en curso y pendientes de la persona se distinguen con texto y tokens
  existentes. Plegado con `aria-expanded` y `aria-controls`; selección con
  `aria-current`, foco visible y objetivos táctiles de 44 px con puntero grueso.
  Crear tareas queda en el botón + de cada proyecto; se retiró la segunda fila
  que hacía lo mismo. Se conservan abrir, fijar, menús contextuales y sus atajos,
  apertura en
  otra ventana, Ctrl/⌘ + clic y salto a la siguiente tarea que necesita atención.
  El agrupado usa un Map por proyecto en lugar de recorrer todas las tareas
  desde cada fila. Las pruebas cubren filtros de estado, conteos
  globales, proyectos vacíos y orden. La búsqueda por nombres permanece en
  Buscar o ejecutar; no se duplica en el árbol.

## Verificación

Comandos ejecutados con `rtk`, sin instalaciones ni descargas:

| Comprobación | Resultado |
| --- | --- |
| `bun test src` en prototipo | 373 pasan, 0 fallan |
| `bun run check` en prototipo | 0 errores, 0 avisos; máximo 941 líneas, límite 950 |
| `bun run build` en prototipo | Pasa; entradas de escritorio y móvil generadas |
| `cargo test --offline` en src-tauri | Compila; 67 pasan y 2 fallan por permisos del entorno |
| Detector mecánico de diseño | Sin hallazgos en los componentes revisados |
| `git diff --check` | Sin errores de whitespace |

Rust no está en verde: `auth_github::tests::cancelacion_y_plazo_liberan_listener`
y `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla` fallan
al abrir listeners locales con `PermissionDenied / Operation not permitted`.
No se modificaron, omitieron ni relajaron esas pruebas; requieren un entorno
que permita esos listeners. No se accedió a servicios GitHub reales.

## Tamaño del frontend

Se compiló también `HEAD` en una carpeta temporal dentro de esta carpeta de
trabajo, usando un enlace a las dependencias ya instaladas, sin cambiar ramas
ni descargar paquetes. Se eliminó esa copia al finalizar.

| Suma de todos los JS y CSS de dist | Base | Pulido |
| --- | ---: | ---: |
| Bytes sin comprimir | 1.298.242 | 1.298.185 |
| Bytes con gzip por archivo, mtime=0 | 413.341 | 413.171 |

El total se mantiene ligeramente por debajo de la base; no es una mejora
significativa de tamaño. Se eliminaron estilos y accesos duplicados y se
compartió el marcado de los cinco grupos de Ajustes. El chunk principal sí
incorpora el filtrado de estados y la nueva jerarquía; esta comparación del
paquete completo no demuestra igualdad del coste de arranque ni de memoria.

## Límites y dudas para revisión diurna

La captura suministrada y el código son la evidencia para las esquinas.
Se intentó obtener una superficie nativa para ver el resultado, pero el servicio
de uso de computadora respondió `Sky Computer Use service startup request failed`
y `The browser access host is unavailable`. No se pudo ver la app modificada en
WKWebView ni verificar visualmente temas, anchos, texto ampliado, tooltips,
foco, VoiceOver o interacción táctil. No declaro confirmada por pantalla la
corrección del compositor de WebKit. El recorte exterior evita usar `overflow`
sobre las barras, que cortaría menús y sombras.

No se ejecutaron Node, Playwright, Electron ni Chromium. No se añadieron
paquetes, fuentes, imágenes, sondeos, procesos ni servicios al arranque.
La retirada de voz elimina código y compilación nativa; el asistente y Ajustes
conservan sus importaciones bajo demanda. No se midieron arranque, memoria,
fluidez ni tamaño del binario nativo; falta validación con instrumentos y
compilaciones reales de Android, Windows y Linux. No se tocaron servicios,
credenciales, llaveros, migraciones ni ramas y no se hicieron commits.

No se añadió búsqueda a Ajustes: cinco grupos plegables bastan para sus
opciones actuales. No se guardan los nuevos filtros ni el plegado entre
sesiones. La paleta de colores queda pendiente de decisión de la persona.
