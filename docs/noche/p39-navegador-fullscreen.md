# p39 — pantalla completa de vídeo (30 de noviembre de 2026)

## Investigación y decisión

Sin cambios locales al empezar. Se revisaron `internet_browser`, sus llamadores,
la cola de IPC, la deduplicación de geometría, la política de creación y los
eventos de carga/cierre/minimización de `lib.rs`, además de p37 y la arquitectura.
Se inspeccionó el código instalado de Tauri 2.12.6 y Wry 0.57.2, sin descargar nada.

Wry habilita fullscreen de elementos en WKPreferences. En macOS WebKit puede
trasladar la vista a otra ventana durante esa transición. Nuestro `layout`
continuaba haciendo `set_bounds` y `hide`; `hide` solicitaba salir del vídeo y
llamaba inmediatamente a `tab.hide()`, sin esperar la devolución de la webview.
La visibilidad del documento también solicitaba salir. Son operaciones que
pueden competir con el motor. Esto identifica una carrera en código, aunque
no se reprodujo el bloqueo en una app real durante esta tarea.

Además, `Session.shown` y la clave `ultima` del componente recuerdan el estado
anterior. Si la geometría no cambia, no hay necesariamente otro layout tras la
devolución de WebKit. El foco no invalida la generación: esta cambia al recargar
la interfaz principal, resetear o cerrar. La generación protege contra comandos
viejos, pero no indica que haya terminado una transición de fullscreen.

La API instalada de Tauri no expone las cuatro fases de fullscreen de WKWebView.
Usar solo eventos DOM de entrada/salida no permite suspender con certeza antes
del traslado y esperar la devolución nativa. Se eligió la alternativa autorizada:
**fullscreen dentro del panel en macOS**, sin observadores Objective-C ni nuevas
dependencias. No se implementó una suspensión nativa incompleta.

## Cambio y alcance

`internet_policy.rs` inyecta `internet_fullscreen.js` al inicio de cada documento
y frame, exclusivamente en las vistas de Internet de macOS. Intercepta las APIs
estándar y las variantes WebKit, incluidas las de vídeo, antes del código de la
página. Amplía el elemento al viewport de su frame mediante CSS, conserva sus
nodos y restaura los estilos al salir. Publica los elementos/estados y eventos
de fullscreen para que el reproductor pueda alternar su botón. Esc, ocultación
del documento y la salida existente de `hide` abandonan ese modo.

Se oculta el botón fullscreen de los controles nativos de vídeo, que puede
omitir los métodos JavaScript; el control propio de YouTube se conserva.
Limitación deliberada: en páginas con controles exclusivamente nativos ese
botón no estará disponible. En iframes, la ampliación ocupa el frame, y no se
simula la pseudoclase CSS `:fullscreen`. No es una implementación general de
toda la especificación Fullscreen ni impide que una página hostil altere sus APIs.

La vista permanece en su panel durante el flujo interceptado, así que posición,
ocultación, cierre y rechazo de generaciones viejas siguen el camino existente.
No se necesitan un layout de recuperación ni mensajes de fullscreen desde
páginas remotas. No cambian permisos, comandos, colas, registro de módulos,
apariencia, Android ni otras plataformas. No hay sondeos, RAF o dependencias
nuevas; el trabajo de estilos ocurre solo al entrar/salir y recorre los ancestros
del reproductor. No se midió el coste en el hardware afectado.

## Comprobación manual pendiente

Con la app macOS y YouTube:

1. Reproducir un vídeo y alternar diez veces con el botón, la tecla F y Esc.
   Debe llenar solo el área de página del panel, mantener audio/reproducción y
   recuperar el diseño y controles al salir. No debe abrir otro Space/ventana.
2. Mientras está ampliado, cambiar a Ajustes, minimizar/restaurar y cerrar/reabrir
   el panel. La superficie debe ocultarse con su panel y no reaparecer encima de
   otra pantalla. Cambiar/cerrar/duplicar pestañas y comprobar que no queda vídeo
   de la pestaña anterior.
3. Arrastrar, redimensionar y maximizar el panel y la ventana principal. Repetir
   en otro monitor/escala. El vídeo debe seguir exactamente el área de página.
4. Recargar la interfaz durante el modo ampliado y abrir una sesión nueva.
   Ninguna vista anterior debe sobrevivir ni reaparecer. Repetir con carga lenta.
5. Probar vídeo embebido en un iframe y el menú contextual multimedia de WebKit.
   Comprobar específicamente que ninguna ruta de los controles del motor abra
   una superficie nativa externa; esa integración no la cubren las pruebas de JS.
6. Comparar arranque, memoria y fluidez con p37 en el mismo equipo y vídeo.

Las pruebas automáticas ejecutan el script real con objetos DOM mínimos bajo
Bun: estilos/eventos, nodos sin reparentar, aliases WebKit, entradas repetidas,
cambio de reproductor, Esc, ocultación, elemento desconectado y documentos
independientes. No prueban el compositor ni el comportamiento real de YouTube.

## Resultados

- `bun test src`: 549 pasan, ninguna falla.
- `bun run check`: 0 errores y 0 advertencias; límite de 950 líneas correcto.
- `cargo test --offline` en `prototipo/src-tauri`: 100 pasan, dos fallan con
  `Operation not permitted` al abrir listeners locales, igual que en p37:
  `auth_github::tests::cancelacion_y_plazo_liberan_listener` y
  `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`.
  No se omitieron ni modificaron esas pruebas.
- `git diff --check`: sin errores.

No se ejecutaron Node, Playwright ni la app real. No se instalaron paquetes ni
se contactaron servicios reales. Sin operaciones Git de escritura.
