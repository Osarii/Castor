# Encargo 1: ventanas desde la paleta

Implementado el 29-11-2026 en `Paleta.svelte`, `paletaVentanas.ts` y
`paletaVentanas.test.ts`. No había cambios parciales en el árbol al comenzar.

- Grupo «Ventanas» con trabajos y paneles abiertos, incluidos minimizados;
  busca títulos locales de tarea/proyecto y nombres de aplicación sin distinguir
  acentos ni mayúsculas. Se mantienen los comandos y atajos existentes.
- Cada trabajo muestra su número de ventana y estado para distinguir títulos
  repetidos. Al faltar datos usa «Tarea sin cargar», «Proyecto sin cargar» o
  «Área de trabajo», sin presentar IDs como títulos reales.
- Seleccionar comprueba el ID contra el escritorio actual y llama a
  `mostrarVentana`: restaura/enfoca la instancia existente y lleva el foco a su
  cabecera. Si cerró entre búsqueda y selección, no crea un panel.
- Las filas se derivan solo con la paleta abierta. Sin índices, timers,
  normalización del historial completo, procesos, dependencias ni servicios
  nuevos. Se conservan estilos y tokens, montaje diferido y borradores del
  escritorio; no se cambia navegación ni se ejecutan agentes al recuperar.

Pruebas: `bun test src`: **354 pasan, 0 fallan**. Cinco pruebas nuevas cubren
visibles/minimizadas, títulos repetidos, acentos, datos vacíos/faltantes, retirada
de ventanas cerradas, selección obsoleta y recuperación usando `mostrarVentana`
real, sin aumentar ventanas ni sustituir la instancia o su destino/pestaña.
`bun run check`: **0 errores, 0 avisos**. Detector estático de diseño:
sin hallazgos. `git diff --check`: sin errores. Archivos modificados de código:
146, 42 y 88 líneas; límite global comprobado: 950 (máximo existente: 941).

Decisión: la numeración distingue las instancias en el orden actual del
escritorio; no se persisten identificadores de presentación nuevos. El guardado
de notas, asistente, cuenta/correo, Rust y archivos compartidos quedan intactos.
No se instalaron herramientas, ejecutaron pruebas de navegador ni contactaron
servicios reales. No corresponde ejecutar Cargo.

Pendiente de verificación manual en Tauri: flechas, Enter, Escape, retorno de
foco al cancelar y borradores conservados al restaurar ventanas. La prueba del
modelo confirma identidad y destino, pero no sustituye esa comprobación del
componente montado. No se midieron arranque, memoria, tamaño ni fluidez nativos;
la revisión de imports y ejecución no incorpora trabajo continuo nuevo.
