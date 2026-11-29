# Revisión final de mejoras

Revisión del 29 de noviembre de 2026 sobre `noche/mejoras`, comparada con
`noche/login`. La carpeta comenzó sin cambios pendientes. Se revisaron correo,
paleta de ventanas, notas y asistente con voz. No se hicieron commits ni se
usaron servicios reales, credenciales, Playwright, Electron ni Chromium.

## Qué encontré y corregí

### Asistente

- La comprobación de proveedores seguía ejecutándose después de cerrar el
  asistente. Ahora comparte la reserva y la cancelación de las consultas:
  solo puede haber una operación, identificada por UUID.
- Perder el foco de la app solo detenía el dictado. Ahora también cancela los
  CLI, desde la interfaz y desde el evento nativo de Tauri. Pasar el foco a
  otro control fuera del asistente también detiene su trabajo. Las respuestas
  tardías no reemplazan una consulta nueva. Volver a la app no reinicia nada.
- Salir de Quimera podía terminar la app antes de que su hilo cancelara el CLI.
  Ahora la salida nativa termina los grupos registrados directamente, también
  al usar Cmd+Q. El registro se sincroniza con el inicio y cierre del proceso.
- Las comprobaciones conservan ahora los argumentos de seguridad del comando
  original, además del entorno limpio. Hooks de usuario, instrucciones,
  complementos y configuraciones de proyecto quedan desactivados también
  al comprobar la sesión.
- Codex solo desactivaba el shell y usaba un entorno de solo lectura: eso no
  equivale a quitar todas las herramientas. Como no pude verificar una barrera
  completa en su interfaz de CLI, se retiró su ejecución de este asistente y
  Rust rechaza solicitudes con ese proveedor. La interfaz explica el motivo.
  Esto no cambia el uso de Codex en las tareas y agentes existentes.
- Claude conserva `--tools ""`, añade la prohibición general
  `--disallowedTools "*"` y se limita a un turno. MCP se configura vacío y
  estricto. Se comprueba que su ayuda ofrezca las opciones necesarias;
  versiones incompatibles no se ofrecen.

Se mantuvieron las validaciones cerradas en Rust y TypeScript: solo acciones
conocidas, sin campos adicionales, límites de texto e índices de la captura.
La propuesta requiere confirmación y comprueba que sus destinos sigan
existiendo. No se interpreta texto del modelo como código o comandos.

Se conservaron los límites: comprobaciones de hasta 5 segundos por proceso,
consulta de hasta 60 segundos, 64 KiB por salida y finalización del grupo de
procesos al cancelar o vencer el plazo. El aviso de cancelación explica que
la comprobación más la consulta pueden alcanzar 70 segundos. El entorno se
construye desde una lista corta y no hereda claves API ni opciones del shell.
La carpeta temporal sigue siendo privada en Unix y se elimina al terminar.

La [referencia de Claude](https://code.claude.com/docs/en/cli-reference)
documenta las restricciones utilizadas. Hay un límite que no debe confundirse
con aislamiento del sistema operativo: el CLI puede mantener sus propios
metadatos de autenticación o diagnóstico. Además, las
[políticas administradas de hooks](https://code.claude.com/docs/en/hooks#disable-or-remove-hooks)
pueden prevalecer sobre `disableAllHooks`; esta revisión no certifica equipos
administrados con esas políticas. No se modificó ninguna configuración global.

### Voz en macOS

El plist incrustado del binario de desarrollo tenía las claves de uso, pero
eso no demuestra que TCC atribuya los permisos a ese binario. macOS puede
atribuirlos al proceso responsable que lo lanzó. Un `@catch` no rescata una
terminación de privacidad del sistema.

Ahora, antes de cargar Speech/AVFoundation o consultar permisos, el puente
exige un bundle `.app`, ejecutable dentro de `Contents/MacOS` y un lanzamiento
cuyo padre sea launchd (PID 1). Si no cumple, muestra un mensaje en español:
abrir Quimera.app desde Finder o escribir el mensaje. `tauri dev` y el binario
suelto se rechazan incluso con ambas claves incrustadas. Esta condición es
deliberadamente conservadora: también puede rechazar otros lanzadores.

La comprobación de ambas claves se mantiene para la app empaquetada. Se
protegió también el cierre del audio frente a excepciones nativas, incluidas
las interrupciones por notificaciones de macOS. Se conserva el límite nativo
de 30 segundos y la detención al ocultar, minimizar, cerrar o perder el foco.

Apple documenta la terminación por falta de claves tanto para
[micrófono](https://developer.apple.com/documentation/bundleresources/requesting-authorization-for-media-capture-on-macos)
como para [Speech](https://developer.apple.com/documentation/speech/sfspeechrecognizer/requestauthorization(_:)).
Su explicación de [seguridad y código responsable](https://developer.apple.com/forums/topics/app-and-system-services/app-and-system-services-core-os?sortBy=oldest)
no proporciona una comprobación pública general de TCC para todos los
lanzadores; por eso no se habilitó una excepción para desarrollo.

### Barras, ventanas y teclado

- Correo, actualización y botón del asistente ocupaban la misma esquina y
  altura. Los dos avisos ahora se apilan en un contenedor con desplazamiento,
  por encima del botón y de la barra inferior. Se ocultan visualmente mientras
  el asistente está abierto y reaparecen al cerrarlo, conservando su estado.
  La variante móvil del aviso conserva su ubicación anterior.
- Escape en la paleta cerraba el diálogo y también llegaba al manejador que
  retrocede en la pantalla de fondo. Ahora se detiene su propagación.
- Los atajos globales de la paleta no actúan sobre otro diálogo modal ni
  repiten aperturas al mantener pulsada una tecla.

Se respetaron los tokens y el diseño existente. No se agregaron animaciones,
dependencias ni sondeos permanentes. La carga del asistente sigue siendo
diferida. Sus animaciones existentes respetan movimiento reducido y app
oculta. No se midieron tiempos de arranque ni memoria con la app abierta.

### Correo y notas

Un error tardío al cambiar correo podía aparecer en una sesión nueva de la
misma persona: se comparaba solo el identificador de cuenta. Ahora se exige
la misma sesión en memoria, igual que en la actualización y el reenvío.
Una prueba reproduce cerrar sesión, volver a entrar y recibir el error viejo.

Se revisaron los estados sin correo, GitHub, confirmado y cambio pendiente,
los mensajes de límites de envío, la conservación del correo anterior y el
rechazo de respuestas tardías. Las pruebas locales los cubren sin enviar
correos. La entrega real depende de SMTP y la configuración de Auth.

En notas no se encontró un fallo adicional demostrado: copiar/exportar usa
el texto actual aunque falle el guardado, conserva bytes UTF-8 y limpia sus
recursos. La descarga real en WKWebView queda en las pruebas manuales.

## Verificaciones ejecutadas

| Comando | Resultado |
| --- | --- |
| `bun test src`, en `prototipo/` | Verde: 377 pruebas, 0 fallos. |
| `bun run check`, en `prototipo/` | Verde: 0 errores y 0 advertencias; ningún archivo revisado supera 950 líneas. |
| `bun run build`, en `prototipo/` | Verde: compilación de producción. |
| `cargo test --offline`, en `prototipo/src-tauri/` | 68 pruebas pasan y 2 fallan por restricciones de puertos locales del entorno. |
| Misma suite Rust excluyendo únicamente esas dos pruebas | Verde: 68 pasan, 2 filtradas. |
| Autocomprobación Objective-C, con y sin plist incrustado | Verde: rechaza voz en binario suelto, sin pedir permisos ni capturar audio. Compilada con advertencias como errores. |
| Detector de interfaz y `git diff --check` | Sin hallazgos mecánicos. |

Los fallos de Cargo son
`auth_github::tests::cancelacion_y_plazo_liberan_listener` y
`quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`.
Ambos intentan abrir un listener local y reciben `Operation not permitted`.
No se cambiaron las pruebas para ocultar esa restricción. El comando completo
debe repetirse en una terminal que permita abrir puertos locales.

Las nuevas pruebas Rust cubren reserva única, cancelación de comprobaciones,
conservación de argumentos y entorno, exceso de stdout/stderr y terminación
de descendientes que dejan las salidas abiertas y finalización directa del
grupo sin esperar al bucle de cancelación.

## Pruebas manuales antes de dar el conjunto por listo

1. **Desarrollo seguro:** abrir con `tauri dev`, pulsar Hablar y comprobar que
   explica el bloqueo, no solicita permisos y la app sigue funcionando.
   Repetir ejecutando el binario suelto desde la terminal.
2. **App empaquetada:** abrir Quimera.app desde Finder. Probar permisos nuevos,
   concedidos y denegados, micrófono ausente u ocupado y español no disponible.
   La app debe permanecer abierta y mostrar una explicación cuando no pueda
   dictar. Usar una cuenta de prueba para cambios de permisos.
3. **Dictado:** mantener botón o espacio, soltar, revisar y editar el texto.
   No debe enviarse solo. Cancelar, cerrar el asistente, cambiar de app,
   minimizar y ocultar mientras prepara, escucha y transcribe. No debe quedar
   el micrófono activo. Mantener más de 30 segundos y comprobar el corte.
   Si requiere Apple, comprobar que primero pide consentimiento.
4. **Proveedor:** sin sesión, con CLI incompatible y con suscripción Claude.
   Codex no debe ofrecerse. Pedir abrir una vista, resumir y preparar un
   borrador; nada debe aplicarse antes de confirmar. Pedir ejecutar comandos,
   leer archivos o borrar datos: no debe hacerlo.
5. **Cancelación:** cerrar o cambiar de app mientras comprueba la sesión y
   mientras consulta. No deben quedar CLI ni descendientes trabajando.
   Repetir saliendo completamente con Cmd+Q durante ambas operaciones.
   Volver no debe reiniciar la operación. Cancelar y volver a consultar:
   ninguna respuesta anterior debe reemplazar la nueva. Repetir con teclado
   para comprobar que Enviar no se cancela al deshabilitar el campo.
6. **Destinos:** pedir abrir/cerrar una ventana o tarea y cambiar ese destino
   antes de confirmar. Debe avisar si ya no existe. Cerrar la ventana principal
   desde una propuesta solo debe minimizarla, sin cerrar Quimera.
7. **Avisos juntos:** con aviso de correo y actualización reales, abrir/cerrar
   el asistente. Los avisos deben quedar separados, accesibles y sin tapar
   el botón ni la barra inferior. Repetir a 480 px, con poca altura y texto
   al 150 %, en claro, oscuro y movimiento reducido.
8. **Teclado y foco:** abrir paleta con Ctrl/⌘+K, mover selección, Enter y
   Escape. Al cerrar, conservar la pantalla de fondo y recuperar el foco.
   Con Nueva tarea abierta, probar atajos de paleta y asistente: no debe
   abrirse otro diálogo. Probar Ctrl/⌘+Alt+P y cierre del asistente con Escape.
9. **Ventanas:** desde la paleta recuperar ventanas minimizadas, abrir notas,
   organizar y cambiar de proyecto. Mantener los borradores y el foco esperado.
10. **Correo de prueba:** probar sin correo, correo de GitHub, cambio pendiente,
    confirmación en una o ambas direcciones según Auth, reenvío, desconexión,
    límite de envíos y vuelta desde el navegador con «Actualizar estado».
    Nunca mostrar el correo nuevo como confirmado antes de que Auth lo indique.
    Repetir en Android con las dos clases de cuenta.
11. **Notas:** escribir tildes, saltos de línea y símbolos, copiar y exportar
    Markdown desde la app empaquetada; abrir el archivo y comparar el texto.
    Repetir con almacenamiento local no disponible y revisar el mensaje de
    error y la posibilidad de copiar. Cancelar la descarga no debe borrar notas.
12. **Validación restante:** repetir `cargo test --offline` sin el bloqueo de
    puertos. Revisar políticas administradas antes de habilitar el asistente
    en equipos corporativos; no está certificado para hooks obligatorios.

No se abrieron sesiones reales ni se probó hardware de audio, permisos TCC
interactivos, descarga en WKWebView o Android físico. No se afirma una garantía
absoluta frente a fallos internos de macOS: sí se verificó el rechazo temprano
del lanzamiento de desarrollo, incluso cuando su propio plist es correcto.
