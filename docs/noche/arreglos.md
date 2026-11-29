# Fallos de uso: chat, sesiones y escritorio

29 de noviembre de 2026. Revisión posterior a `principal.md`, sobre las capturas
bug-19 a bug-23. El árbol de trabajo estaba limpio al empezar.

## Qué seguía fallando y qué cambió

1. **Chat bloqueado: causa reproducida.** `VistaChat` enlazaba
   `chats.borradores[clave]`, todavía `undefined` al abrir una tarea por primera
   vez, con `CompositorChat`, que declara `$bindable('')`. Svelte lanza
   `props_invalid_value` al montar ese hijo. El `catch` del bloque `await`
   captura el rechazo de la importación, no ese fallo de montaje, y puede quedar
   visible «Abriendo chat…». `asegurarBorrador` inicializa la cadena antes del
   enlace, conserva lo escrito y separa tareas y proyectos. La carga diferida
   continúa: `ChatTarea` conserva una promesa por montaje, limita su espera a
   15 segundos, muestra la causa y ofrece **Reintentar**. Un `svelte:boundary`
   captura también errores de montaje y efectos. No se inicia ningún agente al
   reintentar. La prueba ejecuta el contrato real `prop` de Svelte: reproduce el
   error con `undefined` y comprueba que desaparece con la inicialización;
   también cubre rechazo, resolución y espera agotada. La compilación comprueba
   la frontera y las dos vías de recuperación. No es una prueba de DOM nativo.
2. **Sesiones: dos causas distintas.** La tarjeta interpretaba todo
   `sesion_iniciada: false` como una ausencia confirmada de sesión, incluso
   cuando el servicio devolvía «No se pudo comprobar». Ahora el backend incluye
   `estado_sesion` y la vista distingue sesión activa, ausente, CLI no instalado
   y **No se puede comprobar**. Se conserva el booleano para los consumidores
   existentes. En Claude, la comprobación forzaba `CLAUDE_CONFIG_DIR` para la
   cuenta predeterminada; el motor y la terminal integrada ya evitaban hacerlo
   porque cambia la entrada del llavero que busca el CLI. La comprobación y el
   comando de acceso siguen ahora esa misma regla; las otras cuentas conservan
   su directorio propio. Las pruebas revisan ambos entornos y la construcción
   del comando, sin abrir una sesión ni consultar llaveros.

   Se revisaron `env_clear`, la conservación de HOME/USERPROFILE y variables de
   sistema, el resolutor de rutas habitual y las categorías de salida. El CLI
   instalado es **Claude Code 2.1.312**; `claude auth status --help` confirma
   `--json` y el código interpreta `loggedIn`, sin devolver datos personales.
   `agy --help` no ofrece un comando de autenticación: no se intenta una
   interacción para averiguarla. Gravity muestra «No se puede comprobar» y
   una explicación breve. Se elimina la comprobación de carpetas anidadas
   `.gemini/.gemini`, que no confirmaba ninguna sesión. Las limitaciones se
   explican una sola vez, sin el párrafo sobre HOME, APPDATA y llaveros.
3. **Dock:** `principal.md` ya había eliminado el segundo «+», rotulado las
   herramientas y separado sus iconos. Se conserva ese trabajo. Faltaban nombres
   visibles para los dos controles finales: ahora dicen **Organizar** y
   **Escritorio**, con mosaico y monitor respectivamente. No pierden sus acciones.
4. **Proyectos:** seguían el botón de la cabecera y el del riel. Se conserva el
   acceso rotulado del riel, también en pantalla angosta, y se traslada allí
   `data-proyectos` para conservar el retorno del foco al cerrar o pulsar Escape.
   Se retira también «Ver proyecto» dentro del chat de tarea: la miga de la
   cabecera ya permite regresar al mismo proyecto. Las acciones contextuales del
   escritorio vacío permanecen disponibles.
5. **Actividad:** seguía roja. La píldora, el icono giratorio, la cabecera de
   ventana, el contador y la columna de tareas usan los tokens verdes
   `--ok`/`--okf`; se conserva el icono y el texto. Error mantiene `--rojo`.
   Se respetan los temas, la paleta accesible y el movimiento reducido.
6. **Uso de IA:** `principal.md` ya separaba las filas de atención para evitar
   el solapamiento, pero todavía desplegaba todos los porcentajes en el dock.
   Ahora hay un solo botón **Uso de IA**, sin porcentajes exteriores. Su detalle
   conserva Codex, Claude y ambos grupos de Antigravity, uso de cuota y reinicio;
   los datos ausentes se identifican como tales. Conserva Actualizar, añade
   Cerrar y reutiliza el control de foco y teclado existente. Las consultas se
   realizan al abrir, con reutilización durante cinco minutos, o al actualizar.
   Se eliminan el temporizador inicial, el intervalo y el listener de visibilidad.

## Alcance y coste

Se tocaron los componentes de proyecto/chat, el estado compartido de borradores,
las cuentas de Ajustes y su servicio Tauri, las barras del escritorio y los estilos
compartidos de estado. Se añadieron pruebas de regresión; no hay cambios en
Fiber, contratos persistidos, fixtures de producción, configuración móvil ni
servicios remotos. El campo de sesión nuevo es aditivo y opcional en TypeScript
para admitir respuestas anteriores. No se borran borradores ni sesiones.

Sin dependencias, recursos, fuentes, blur o animaciones nuevos. El chat sigue
fuera de la carga inicial y el uso de IA deja de consultar en segundo plano.
Se compararon compilaciones de producción con las fuentes de HEAD mediante un
plugin temporal de lectura, sin cambiar de rama ni modificar el índice:

| Recursos compilados | Anterior (bytes) | Actual (bytes) |
| --- | ---: | ---: |
| JS + CSS completos, sin comprimir | 1 697 812 | 1 695 689 |
| Suma gzip por archivo de JS + CSS | 524 253 | 524 228 |
| JS inicial declarado en `index.html`, sin comprimir | 301 257 | 299 640 |
| Ese JS inicial, gzip por archivo | 101 060 | 100 527 |

La entrada mide los scripts y enlaces de precarga del HTML, no toda la carga
transitiva. El tamaño del frontend no equivale a una medición del binario
instalado, arranque, memoria o fluidez. No se afirman mejoras medidas en hardware.

Se conserva Grafito y rojo y el escritorio del compañero. Se consultó la
[referencia pública de Deska](https://deska.dev/) como dirección; no se copiaron
código, textos, logos ni recursos.

## Verificación

Desde `prototipo/`:

- `bun test src`: **469 correctas, 0 fallos**, en 89 archivos.
- `bun run check`: **0 errores y 0 avisos**; máximo 941 líneas, límite 950.
- `bun run build`: **correcto**.
- `bun scripts/contraste.ts`: **94 pares correctos, 0 fallos**.
- Detector mecánico de interfaz en los componentes modificados: sin hallazgos.
- `git diff --check`: correcto.

Desde `prototipo/src-tauri/`:

- `cargo test --offline`: **80 correctas y 2 fallos del entorno** al ejecutar
  `TcpListener::bind` con `PermissionDenied: Operation not permitted`:
  `auth_github::tests::cancelacion_y_plazo_liberan_listener` y
  `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`.
- `cargo test --offline cuentas_codex::tests`: **5 correctas**, ninguna falla.
- Suite con `--skip` para esas dos pruebas de puertos: **80 correctas**, 2
  filtradas. No se modificó ni desactivó ninguna prueba en el código.

## Pendientes y límites

- Falta verificar la app renderizada en WebKit/Tauri, temas al 150 %, lector de
  pantalla y Android real. Computer Use devolvió inventarios vacíos:
  «Sky Computer Use service startup request failed» y «browser access host is
  unavailable». No se afirma una comprobación visual nueva.
- No se confirmó la sesión real de Claude: para respetar la prohibición de leer
  credenciales o llaveros solo se ejecutaron versión y ayuda. La corrección de su
  entorno se apoya en el comportamiento ya documentado y probado por el motor;
  requiere validación posterior por la persona en su app.
- Gravity sigue sin poder confirmar la autenticación ni garantizar separación
  de sesiones entre cuentas. Se informa esa limitación sin afirmar que falte
  iniciar sesión. No se amplió su integración ni se consultó un modelo.
- Las dos pruebas Rust de puertos deben repetirse fuera del sandbox. No se
  alteraron los permisos del entorno para hacerlas pasar.
- No se ejecutaron Node, Playwright, Electron, Chromium, instalaciones,
  migraciones, agentes, servicios remotos ni operaciones Git de escritura.
  `CARGO_TARGET_DIR` se mantuvo intacto. No se cambiaron credenciales ni
  preferencias de aislamiento o acceso al llavero.
