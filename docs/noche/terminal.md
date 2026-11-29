# Terminales e inspector de código

Entrega del 29 de noviembre de 2026, en la carpeta de trabajo `terminal`.

## Implementado

- Panel «Terminales» en Añadir panel y «Abrir terminal» en el proyecto.
  Reutiliza las ventanas redimensionables del escritorio. Hasta cuatro PTY
  reales simultáneos, con pestañas; minimizar conserva la sesión y cerrar
  termina sus procesos. La carpeta se toma del proyecto al abrir y queda visible.
- Codex y Claude: «Abrir terminal» en todas sus tarjetas de cuenta.
  «Iniciar sesión» también abre la integrada y deja que la persona escriba
  el comando. Proveedor y nombre de cuenta aparecen en pestaña y cabecera,
  incluso mientras se abre. Sin proyecto activo se usa la carpeta de usuario,
  indicada en la propia sesión.
- Las rutas se resuelven con el mismo `AlmacenCuentas` de `cuentas_agente` y
  `cuentas_codex`, sin aceptar una carpeta de cuenta enviada por la interfaz.
  Se fija `CODEX_HOME` o `CLAUDE_CONFIG_DIR`; Claude predeterminado conserva
  el comportamiento del motor respecto al llavero. El CLI se resuelve con
  el resolvedor existente, se incorpora su directorio a PATH y se expone su
  ruta exacta en `QUIMERA_CLI` y en pantalla. Si falta, se informa el error.
- Gravity: cada tarjeta indica que no garantiza separar cuentas. No ofrece
  una terminal que aparente ese aislamiento; conserva su inicio de sesión
  anterior en la Terminal del sistema, restringido al clic de la persona.
  Claude muestra en cada tarjeta su limitación respecto a Keychain.
- Inspector en «Código», accesible tanto desde el proyecto como desde una
  tarea. Árbol por carpetas, lectura de contenido, cambios respecto a HEAD y
  opción para revisar la versión preparada en el índice. No escribe archivos
  ni modifica el índice. Un repositorio sin HEAD permite revisar archivos nuevos.
- Se reutilizan **`fiber_rs::vista_cambios::diff_lineas` y `DiffPrompt.svelte`**,
  incluidos los modos unificado/dividido y su límite inicial de 120 filas.
  No se creó otro visor ni un editor.

## Entrada humana y datos

Las aperturas desde proyecto/cuenta y la creación de sesiones exigen eventos
`isTrusted`. La escritura de xterm solo se acepta durante un evento real de
teclado, pegado o entrada. No se reenvían al PTY las respuestas automáticas de
xterm provocadas por su salida. No hay comando inicial, ejecución de textos
del proyecto, puente desde el chat ni herramientas de terminal para modelos.
La lista cerrada de acciones del asistente continúa excluyendo terminales;
las pruebas comprueban esa exclusión y el rechazo de aperturas sintéticas.
Esto protege los flujos de la app y su puente DOM; no pretende aislar el
proceso de la app frente a código nativo comprometido o automatización del SO.

El entorno se reconstruye con una lista positiva de variables básicas del
sistema. Se descartan claves de API, variables de otras cuentas, configuración
del motor, agentes SSH y variables de inicialización/inyección del shell.
Solo se añade la variable de la cuenta seleccionada. Se abre `sh -i` o
`cmd.exe /D`, sin cargar comandos de inicio desde el proyecto. `HISTFILE`
apunta al dispositivo nulo. Quimera no registra ni persiste la salida; los
programas que la persona ejecute conservan sus propias funciones de escritura.

En macOS se terminan descendientes y procesos de la sesión ligados al PTY
mediante libproc; cubre trabajos en otro grupo y trabajos cuyo shell terminó.
En otros Unix se consulta el árbol/sesión y en Windows se usa `taskkill /T /F`.
También se limpian las sesiones al destruir la ventana principal o salir.

## Límites y rendimiento

- xterm y su CSS se cargan mediante importación diferida del panel. El inspector
  y el árbol también son diferidos. Sin abrirlos no hay PTY, lector, consultas
  Git, sondeo ni observadores propios de estas funciones. Solo queda el registro
  de navegación y el estado nativo vacío.
- Por PTY: búfer Rust de 64 KiB, lector de 8 KiB, lotes de hasta 32 KiB y
  contrapresión. xterm conserva 500 líneas; dimensiones entre 2–400 columnas y
  1–120 filas. Entrada máxima: 8 KiB por evento. Lecturas secuenciales después
  de pintar cada lote, cada 60 ms visible y 250 ms oculta.
- Se usan los tokens existentes de Grafito y rojo, la escala de texto y los
  controles del escritorio; no se añaden fuentes, animaciones o dependencias.
- El bloque diferido de terminal mide aproximadamente 339 kB (86 kB gzip),
  incluido xterm; el inspector, 7 kB (3 kB gzip), más el visor compartido.
  No se afirma que el paquete total tenga el mismo tamaño: la función incorpora
  esos recursos autorizados. No se midieron arranque, memoria o fluidez en hardware.
- Inspector: hasta 300 entradas por carpeta, 16 niveles de expansión, archivos
  regulares UTF-8 de hasta 256 KiB y comparaciones de hasta 1200 líneas por lado.
  Ese último límite acota la matriz LCS del comparador existente antes de reservarla.
  Se consulta el tamaño de los objetos Git antes de leerlos. No hay vigilancia
  del disco ni refresco periódico: «Actualizar» vuelve a leer bajo demanda.

## Rutas y secretos

El backend exige rutas relativas, rechaza `..` y rutas absolutas, valida el
destino físico y bloquea todos los enlaces simbólicos, incluso interiores.
En macOS/Linux la lectura atraviesa directorios mediante `openat` con
`O_NOFOLLOW`; el árbol enumera el directorio abierto, evitando una sustitución
concurrente por un enlace. No abre dispositivos ni tuberías como contenido.
Git solo lee objetos del repositorio; el contenido actual se lee por el mismo
método protegido, sin pedir a Git que siga rutas del árbol de trabajo.
Se rechaza utilizar incidentalmente el repositorio de una carpeta padre.

Se muestran avisos en lugar del contenido de `.env*`, carpetas de credenciales,
llaves, archivos de autenticación y otros nombres conocidos. También se
bloquean marcadores de llave privada y de tokens de renovación en texto o Git.
La lista no puede identificar secretos arbitrarios guardados bajo nombres
desconocidos. No existe una opción para revelar archivos bloqueados.

## Verificación

Desde `prototipo/`:

- `bun test src`: **452 pruebas, 0 fallos**.
- `bun run check`: **0 errores, 0 avisos**; máximo existente: 941 líneas.
- `bun run build`: **correcto**, con terminal e inspector en bloques separados.
- `git diff --check`: correcto.
- `cargo clippy --offline --all-targets --no-deps`: sin errores; quedan avisos
  anteriores en módulos del motor y de la app.

Desde `prototipo/src-tauri/`, `cargo test --offline`: **79 pasan y 2 fallan**.
Ambos fallos son pruebas existentes que intentan abrir listeners locales y
reciben `Operation not permitted` del entorno restringido:

- `auth_github::tests::cancelacion_y_plazo_liberan_listener`.
- `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`.

Al excluir únicamente esas dos pruebas restringidas, la ejecución final de
`cargo test --offline --lib -- --skip auth_github::tests::cancelacion_y_plazo_liberan_listener --skip quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`
termina con **79 aprobadas, 0 fallos y 2 filtradas**. No se cambiaron ni se
ocultaron los fallos de la ejecución completa.

Las pruebas nuevas verifican límites de rutas, enlaces y padres de archivos
borrados, lectura segura del árbol, secretos, binarios, tamaño, repositorio
padre, proyectos sin HEAD, límite LCS, entorno por cuenta, entrada y cambio
de tamaño de un PTY real, contrapresión y cierre de hijos y trabajos huérfanos.
Usan carpetas temporales, shells y procesos locales, sin proveedores reales,
credenciales ni servicios. No se alteró la rama ni se hicieron commits.

## Pendientes y decisiones

- Falta revisar visualmente WebKit/Tauri, teclado con IME, lectores de pantalla
  y CLIs interactivos reales. Al bloquear respuestas automáticas del emulador,
  algunos programas podrían requerir sus alternativas de compatibilidad.
- No se ejecutaron Playwright, Chromium, Electron ni Node, ni se descargó nada.
- Windows y Linux no se probaron en equipos reales. En Windows la validación
  de rutas es canónica; queda por comprobar y reforzar frente a sustituciones
  concurrentes de directorios/reparse points. Android conserva su app separada:
  no incorpora un shell local ni estas herramientas del escritorio.
- Un programa que abandone deliberadamente su sesión y quede adoptado fuera
  del árbol antes del cierre requiere contención adicional del sistema para
  garantizar su terminación. Las pruebas cubren los hijos y trabajos ligados
  al PTY, incluyendo un shell terminado, sin afirmar esa garantía para daemons.
- No se modificaron cuentas ni llaveros reales. Queda por verificar el acceso
  real a cada CLI por cuenta; las limitaciones de Claude y Gravity se muestran
  sin afirmar un aislamiento que el proveedor no garantiza.
