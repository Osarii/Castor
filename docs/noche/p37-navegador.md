# p37 — vistas nativas y latencia (30 de noviembre de 2026)

## Evidencia y alcance

Se revisaron todos los llamadores de `internet_browser`, el servicio, el panel,
la geometría y los eventos nativos de la ventana principal. No había cambios
locales al comenzar. No se inició la app ni se contactaron servicios reales.

Problemas encontrados en código:

- El desmontaje cerraba las pestañas, pero una recarga podía saltarse esa
  limpieza. No había barrido de vistas huérfanas al arrancar la interfaz.
- Las instancias tenían colas independientes: un `open` antiguo podía sustituir
  una instancia más nueva. La cola guardaba cada posición aunque ya fuera vieja.
- Un error de validación/tamaño podía retornar antes de ocultar la página.
  Una creación que fallaba al ocultarse tampoco cerraba su vista recién creada.
- El observador global medía ante cualquier cambio de clase, estilo o árbol,
  incluso cambios de otros paneles. Cualquier clic HTML ocultaba la página.
- El sondeo sustituía el estado Svelte aunque la respuesta no cambiara; enfocar,
  recargar e ir atrás/adelante también forzaban un layout redundante.

No había un bucle permanente de IPC por fotograma: ya existían un RAF agrupado,
ResizeObserver y deduplicación del rectángulo. El RAF se repite durante una
animación del panel. No se añadió ningún temporizador ni sondeo nuevo.

## Cambio

- Al arrancar/recargar la interfaz se barren las vistas `internet-`, incluidas
  las no registradas en la sesión. No se espera ese IPC para montar la app;
  la primera operación del navegador sí espera su resultado.
- Cada arranque tiene una generación y cada instancia un orden creciente.
  Los comandos de una generación anterior y las aperturas de instancias
  sustituidas se rechazan; un cierre antiguo no cierra la instancia nueva.
- La carga principal invalida inmediatamente la generación y limpia desde un
  trabajador. No se toma el mutex en el hilo UI que `add_child` puede necesitar.
  El cierre nativo también invalida y limpia; se conserva la limpieza al destruir.
- Cerrar descarta posiciones y operaciones pendientes. Una operación ya iniciada
  termina antes del cierre. La cola conserva como máximo un layout en curso y
  otro pendiente, con los datos más recientes.
- Los errores de operaciones de la sesión vigente ocultan todas sus pestañas.
  Si ocultar falla se intenta cerrar. Las vistas nuevas nacen fuera de pantalla,
  se ocultan y se cierran si falla esa ocultación. Las sesiones antiguas no
  ocultan la sesión que las reemplazó.
- Se comprueban paneles invisibles/inertes, documento oculto y disponibilidad
  nativa antes de mostrar. Hay respaldo nativo para tamaños cero/minimización.
  La visibilidad del documento oculta sin esperar RAF. Cambiar tamaño conserva
  `set_bounds`, pero evita repetir `show` y las consultas nativas de visibilidad
  cuando la pestaña ya está mostrada.
- Ocultar solicita salir de fullscreen estándar y de vídeo WebKit. Un listener
  en cada frame hace lo mismo al ocultarse, incluidos iframes de otro origen.
  No se deshabilita fullscreen ni se pausa audio por la fuerza.
- El observador descarta mutaciones ajenas al panel y a las superposiciones.
  Solo los controles de arrastre/tamaño inician el gesto de ocultación.
  Los snapshots idénticos no sustituyen el estado; foco/recarga/historial no
  fuerzan layout. Se conserva el sondeo de URL cada 1500 ms, solo en primer plano.

Se conserva el motor, la navegación, las pestañas, el historial, los permisos,
el registro del panel y el diseño. Sin dependencias ni cambios móviles: la app
Android tiene otra entrada y no importa `src/main.ts`. Las pestañas ocultas
conservan su sesión y la política de throttling predeterminada del motor;
no se introduce suspensión forzada que interrumpa multimedia.

## Verificación

- La prueba de ráfaga verifica que 100 posiciones seguidas de ocultación detrás
  de una navegación producen **un solo layout**, con `visible: false`.
- Pruebas adicionales: actualización durante IPC, cierre con trabajo pendiente,
  recuperación tras error, panel oculto/inert, documento oculto sin RAF,
  clic normal sin ocultación y mutaciones ajenas sin medición.
- Rust prueba geometría inválida, limpieza tardía frente a generación nueva y
  rechazo de aperturas antiguas. Estas pruebas no crean Webviews reales.
- `bun test src`: 536 pasan, ninguna falla.
- `bun run check`: 0 errores y 0 advertencias; límite de 950 líneas correcto.
- `cargo test --offline` en `prototipo/src-tauri`: 96 pasan; dos pruebas existentes
  fallan al abrir listeners locales con `Operation not permitted`:
  `auth_github::tests::cancelacion_y_plazo_liberan_listener` y
  `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`.
  No se cambiaron ni omitieron para ocultar el fallo.

## Pendientes y prueba real

No se midieron FPS, latencia física, CPU, RAM, arranque o tamaño del binario.
Tampoco se reprodujeron el rectángulo blanco ni la barra duplicada: las pruebas
no demuestran que el compositor nativo deje de producir esos artefactos.
No se cambiaron los desenfoques del escritorio sin evidencia de que fueran la
causa; hace falta contrastar su coste en el equipo afectado.

Con la app de escritorio y YouTube, repetir:

1. Reproducir vídeo, entrar/salir de fullscreen y cambiar inmediatamente a
   Ajustes. Minimizar/restaurar y cerrar/reabrir el panel y la ventana principal.
   No debe quedar ninguna superficie de la página fuera del panel visible.
2. Durante una carga lenta, duplicar/cambiar/cerrar pestañas, incluida la última,
   y cerrar/reabrir rápidamente el panel. Repetir con menús, árbol y diálogos.
3. Con vídeo abierto, cambiar un archivo Svelte para activar HMR; repetir con
   recarga completa de la interfaz. Las pestañas anteriores deben desaparecer;
   abrir otra página debe crear una sesión nueva. La recarga descarta el historial
   temporal del navegador, como corresponde a la recuperación de huérfanas.
4. Arrastrar/redimensionar/maximizar la app y el panel, también con monitor externo
   y distinta escala. Revisar que no quedan blanco ni copias de la barra inferior.
5. Comparar antes/después en el mismo equipo, URL, cantidad de pestañas y tamaño:
   tiempos de arranque/apertura/cambio de pestaña, CPU y memoria en reposo y
   reproducción, y perfil de frames durante 20 segundos de arrastre/resize.
   Usar el inspector WebKit de la interfaz y Monitor de Actividad/Instruments;
   no contabilizar tiempo de carga de red como latencia de la cola.

No se ejecutaron Node, Playwright ni navegadores externos, ni se instalaron
paquetes. No se hicieron operaciones Git de escritura ni cambios de rama.
