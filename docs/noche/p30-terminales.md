# p30 · Una ventana por terminal

Cada terminal usa su propio panel flotante, cabecera y entrada en la barra
inferior. Reutiliza movimiento, tamaño, minimización, maximización, foco y cierre
del escritorio. Se eliminan las pestañas internas. La búsqueda de ventanas
también muestra el proveedor y perfil de cada sesión.

«Terminales» y «Añadir panel» abren una ventana nueva con selección compacta
de proyecto, proveedor y perfil local. Los accesos desde un proyecto o una
cuenta siguen abriendo directamente su sesión. El primer panel mantiene el ID
`terminal`; las ventanas adicionales reciben IDs independientes. No cambian
las claves de almacenamiento ni los formatos guardados.

La ruta queda en una línea truncable con su valor completo al apuntar. La ayuda
de CLI e inicio de sesión se despliega a petición. Se usan los tokens vigentes
para ambos temas. La barra muestra el estado real de apertura, ejecución,
finalización o error; minimizar añade su indicación sin ocultar ese estado.

## Decisiones sin consulta

- Las ventanas pendientes de iniciar también ocupan uno de los cuatro lugares,
  evitando crear paneles sin límite o reservar más PTY de las permitidas.
- Se ofrecen Codex y Claude con los perfiles existentes. Gravity conserva el
  rechazo nativo previo: no se agrega al selector una opción que no puede abrir.
- No se reinician sesiones al navegar o minimizar. Su componente permanece
  montado, con xterm y su historial; al cerrar se destruye solamente esa sesión.
- Se conserva el adaptador PTY existente, incluido su ResizeObserver y su
  pausa de sondeo al ocultarse. xterm se importa solo al iniciar la sesión,
  sin cargarlo para un formulario vacío. No hay nuevas dependencias ni cambios
  de Rust, cuentas, llaveros o servicios externos.

## Verificación y límites

- `bun test src`: 542 pruebas aprobadas, cero fallos. Incluyen IDs y límite,
  apertura y recuperación de ventanas, cierre aislado, conservación al navegar,
  y dos adaptadores PTY simultáneos con redimensionamiento y cierre separados.
- `bun run check`: cero errores y avisos; ningún archivo supera 950 líneas.
- `bun run build`: correcto; xterm permanece en el bloque diferido de sesión.
- Detector de interfaz: sin hallazgos en los componentes revisados.

Las pruebas PTY de esta entrega ejecutan el adaptador y el sondeador reales con
IPC y emulador gráfico sustituidos en pruebas; no prueban procesos nativos.
No se ejecutó Cargo porque no se tocó Rust. No se ejecutaron Node, Playwright,
Chromium ni Electron ni se instalaron dependencias.

Queda pendiente la inspección visual e interacción en Tauri/WebKit en ambos
temas, lectores de pantalla y hardware real. No se midieron arranque, memoria
ni fluidez. Android conserva su aplicación separada, sin terminal local.
