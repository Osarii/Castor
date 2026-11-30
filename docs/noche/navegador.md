# Navegador de Internet — 29 de noviembre de 2026

## Causa comprobada en código

El recorrido era `NavegadorInternet.svelte` → `DynamicPreview.svelte` →
`internet_browser` → `ManagedBrowser::launch(..., true)` →
`navegador/design-mode/src/browser.rs`. No era una vista web ni el motor propio
de `browser-core`: era Chromium sin ventana, manejado por CDP, mostrado como
un PNG escalado. Cada interacción recorría una cola de comandos y terminaba en
otra captura. La navegación esperaba `readyState=complete` hasta 10 segundos.
Además, `capture()` ocultaba todos los `input`, `textarea` y `contenteditable`:
la persona no podía ver los controles ni la escritura. Había eventos de clic y
teclado, pero eran emulados, limitados y dependientes de esa cadena de capturas;
no era simplemente una capa CSS interceptando clics.

## Cambio

- Internet utiliza vistas hijas nativas de Tauri, privadas y creadas únicamente
  al abrir la primera dirección. WKWebView en macOS; WebView2 del sistema en
  Windows. Sin nuevas dependencias, instalaciones ni ejecutables Chromium.
- Entrada, selección, composición, rueda y scroll quedan a cargo del motor
  nativo. Atrás, adelante, recarga, cambio/cierre y duplicación de pestaña siguen
  disponibles. Los enlaces a otra ventana navegan en la pestaña actual.
- Interfaz, servicio y geometría están separados en `lib/modulos/internet/`;
  se conserva el registro del panel y la paleta mediante tokens existentes.
- La vista sigue el tamaño del panel; se oculta si está inactivo, minimizado,
  cubierto por menús/diálogos o moviéndose. No hay capturas ni sondeo de píxeles.
  La única consulta periódica obtiene direcciones y respeta el campo editado.
- Capabilities limitadas a `main`, rechazo global de comandos desde las vistas
  remotas, navegación HTTP/HTTPS validada, protocolo de recursos bloqueado,
  permisos nativos denegados y descargas bloqueadas. Sin acceso de páginas a
  comandos de archivos, secretos o agentes.
- Ajuste compartido indispensable: el comando de Diseño recibe `Webview` y el
  asistente consulta `Window`; Tauri deja de aceptar `WebviewWindow` cuando hay
  vistas hijas. No cambia el navegador de proyectos.

## Protecciones y límites explícitos

No se conserva la máscara que ocultaba todos los campos en las capturas:
ahora se ven y funcionan como en un navegador. Internet no genera capturas ni
las guarda. El perfil nativo es privado; no se reutilizan cookies de Quimera.
Las páginas no leen archivos arbitrarios. El selector web de archivos sí puede
compartir archivos elegidos explícitamente por la persona; no hay API Tauri
para bloquear ese selector en este cambio. Cámara y micrófono se deniegan.

Las vistas nativas no participan del z-index HTML. Se oculta la página completa
al pasar el navegador a segundo plano, durante gestos/animaciones y ante menús
o diálogos; no queda una página visible parcialmente detrás de otras ventanas.
Las pestañas usan la dirección como título. La barra no informa el progreso
real de carga. El aislamiento y la interacción requieren prueba real en la app,
no quedan demostrados por pruebas unitarias ni por la compilación.

No se midieron arranque, RAM ni tamaño del binario: el recorrido elimina el
lanzamiento de Chromium y las capturas/serialización; no agrega precarga de
vistas al arranque. Límite de 12 pestañas para acotar recursos.

## Comprobaciones automáticas

- `bun test src`: 451 pasan, 0 fallan.
- `bun run check`: 0 errores, 0 advertencias; ningún archivo supera 950 líneas.
- `bun run build`: correcto.
- `cargo test --offline` en `prototipo/src-tauri`: compila; 72 pasan y 2 fallan
  al intentar escuchar en puertos locales con `Operation not permitted`:
  `auth_github::tests::cancelacion_y_plazo_liberan_listener` y
  `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`.
  Son restricciones del sandbox; no se omitieron ni alteraron esas pruebas.
  Las nuevas pruebas de política y capabilities pasan dentro de esa ejecución.
- Se actualizó el contrato de los fixtures existentes de Internet. No se ejecutó
  Playwright, Node ni Chromium. No se instalaron paquetes ni se descargó nada.

## Qué probar a mano en macOS 14 Intel con tauri dev

1. Abrir Navegador sin buscar: no debe lanzar un navegador externo. Buscar una
   consulta y abrir una página HTTP/HTTPS: el contenido debe aparecer de forma
   progresiva, sin esperar una captura final. Comparar con Safari; revisar CPU,
   memoria y fluidez, tanto antes de abrir el panel como durante navegación.
2. Clic en enlaces y formularios; escribir acentos, componer texto, pegar,
   seleccionar, usar Tab/Mayús+Tab, Enter y borrar. Rueda, trackpad, scroll
   horizontal y campos de contraseña deben comportarse como en una web normal.
3. Seguir varios enlaces, atrás/adelante y recargar conservando el historial.
   Duplicar, cambiar y cerrar pestañas, incluida la última. Un enlace
   `target=_blank` debe navegar en la misma pestaña.
4. Mover/redimensionar/maximizar/restaurar el panel y cambiar el tamaño de la
   app. Minimizar/restaurar tanto el panel como la ventana macOS. Abrir otra
   ventana interna, paleta, menú y diálogo: la página nunca debe taparlos ni
   capturar clics sobre ellos; debe reaparecer al activar el navegador.
5. Pasar de la página a la barra con ratón/teclado, editar sin enviar y esperar
   varios segundos: la consulta de URL no debe pisar el texto. Probar focos y
   Retina/monitor externo, y cerrar/reabrir rápidamente el panel.
6. Usar una página controlada para intentar `invoke` de comandos de app,
   plugins, secretos y archivos, también desde un iframe y navegando al devUrl:
   todos deben rechazarse. Intentar `file:`, `javascript:`, `data:`, `tauri:` y
   hosts internos, directamente y mediante redirección. Deben bloquearse.
   La página no debe leer archivos del disco ni recursos empaquetados.
7. Solicitar cámara/micrófono: debe denegarse sin conceder permisos. Probar
   descargas (bloqueadas), ventanas emergentes (sin ventana independiente),
   cookies privadas y ausencia de acceso a la sesión de Quimera.
8. Con Internet abierto, abrir Diseño de un proyecto y comprobar sus comandos,
   luego el asistente: la adaptación de tipos no debe interrumpirlos. Repetir
   interacción, capas, permisos y aislamiento en Windows antes de distribuir.

No se inició la app completa ni se contactaron servicios reales para validar
el recorrido gráfico. Pendientes: esta prueba manual, medidas en Intel y
prueba en Windows. No hay commits ni cambios de rama.

## Integración con noche/terminal

Se resolvió el conflicto de `src-tauri/src/lib.rs` conservando el rechazo de
comandos desde vistas distintas de `main` y todos los comandos de Terminal,
Inspector, Skills y el resto de ambas ramas. Se mantienen el estado de las
terminales y su cierre, la cancelación del asistente y la limpieza de Diseño e
Internet. Una comprobación con Bun contrastó los módulos y comandos contra
las dos versiones del índice: no falta ninguno y no quedan marcadores.

Verificación de la integración:

- `bun test src`: 516 pasan, 0 fallan.
- `bun run check`: 0 errores y 0 advertencias; límite de líneas correcto.
- `bun run build`: correcto.
- `cargo test --offline` en `src-tauri`: compila; 88 pasan y las mismas dos
  pruebas de puertos locales indicadas arriba fallan con `Operation not
  permitted`. No se omitieron ni modificaron pruebas para ocultarlo.
- `git diff --check`: correcto. No se ejecutó `git add`, commit ni otra
  operación que cambie el índice; por eso Git mantiene `lib.rs` como `UU`
  hasta que el script registre la resolución.

Decisión: conservar el aislamiento de la vista nativa también para los nuevos
comandos de Terminal e Inspector. No se agregaron dependencias ni trabajo al
arranque. Siguen pendientes las pruebas gráficas reales y las mediciones de
memoria, arranque y fluidez; la compilación no demuestra esos comportamientos.
