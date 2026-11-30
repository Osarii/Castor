# p35: memoria del escritorio

Revisión de código del 30 de noviembre de 2026. No se ejecutó la app real ni se midió memoria. El árbol estaba limpio al comenzar; no había cambios parciales para continuar.

## Causas confirmadas y cambios

| Evidencia | Cambio |
| --- | --- |
| `fondos.svelte.ts` y `SelectorFondo.svelte` creaban dos URL incluso cuando imagen y fotograma eran el mismo Blob. Aplicar conservaba además las URL y los Blob de la previsualización. Restaurar dejaba sus URL vivas hasta cerrar el selector. | Compartir una URL para el mismo Blob; liberar la previsualización al aplicar, restaurar y desmontar. Servicio compartido en `modulos/escritorio/imagenesFondo.ts`. No cambia el archivo guardado. |
| `TrazaAgente.svelte` solicitaba cuadros mientras avanzaba, sin consultar la visibilidad del documento ni de su ventana. Su `will-change` era permanente. | Pausar el bucle y retirar la promoción sugerida al ocultar/minimizar; reanudar al volver. La misión sigue ejecutándose. El listener se libera al desmontar. |
| Las ventanas minimizadas quedaban con `visibility:hidden`, conservando sus cajas de disposición. | Usar `display:none` después de terminar el vuelo. Restaurar ya quita el estado oculto y espera `tick()` antes de medir. Se conserva el componente y sus borradores. La liberación efectiva de texturas depende de WebKit. |
| Cada guardado de chat/contexto hacía un `snapshot` completo inmediatamente antes de `JSON.stringify`. | Serializar directamente el estado reactivo, evitando un grafo temporal adicional. Se mantienen las mismas claves y formato de almacenamiento. |

La prueba con proxies reales de Svelte descubrió además que `asegurarConversacion` devolvía el objeto sin proxy recién insertado: el primer mensaje agregado por esa ruta podía quedar fuera del estado serializado. Ahora devuelve la conversación desde el estado reactivo. La prueba verifica texto, acciones pendientes y contexto después de recargar.

Única corrección visual: al congelar un GIF grande, el canvas pequeño dibujaba a tamaño original y recortaba el fotograma. Ahora lo escala completo. No se cambió la paleta, el diseño ni las funciones.

## Revisado sin cambios

- **Capas y fondos:** el cristal de las ventanas interiores ya usa tinte sin blur; `glass.css` evita blur anidado en riel/título/estado. Quedan filtros de barras, menús y diálogos visibles por diseño; no se confirmó que expliquen los 233 MB. El fondo ASCII/GIF ya pausa según visibilidad y movimiento reducido. Las fotos de más de 16 MP ya se reducen al seleccionarlas; imágenes menores pueden seguir superando la pantalla. No se degradó resolución ni se alteró el ajuste «Centrar» sin medición del monitor y su escala.
- **Carga inicial:** registro y paneles usan importaciones dinámicas; el marco demora el montaje del contenido hasta pintarse y no monta una ventana inicialmente minimizada. No se agregaron precargas ni dependencias.
- **Terminal:** xterm tiene 500 líneas de scrollback, sin parpadeo ni addon WebGL; el sondeo se detiene al ocultarse y libera observadores, escuchas, RAF y terminal al destruirse. El búfer nativo ya está acotado con contrapresión. No se cerraron procesos manuales al minimizar.
- **Actividad:** muestra el estado actual de tareas; no agrega un historial temporal por cuadro. Grabador y escáner móvil ya limpian sus recursos al desmontar. El diagnóstico de FPS es una vista explícita y detiene su bucle al salir.
- **Navegador:** `internet.rs` cierra y elimina la Webview al cerrar la pestaña; al cambiar de pestaña oculta la anterior. Cerrar el panel cierra su sesión. La geometría frontend detecta el documento oculto y el backend también oculta las vistas al minimizar la ventana nativa. No se confirmó una vista cerrada retenida por Quimera.
- **Suspensión nativa:** la política del builder no desactiva el throttling. La documentación de las dependencias Tauri instaladas describe la suspensión predeterminada de vistas ocultas y su dependencia de plataforma/versión. No garantiza matar inmediatamente un service worker ni bajar Networking. Destruir y recargar pestañas ocultas perdería formularios, historial o reproducción; no se hizo.
- **ThemeWidgetControlViewService:** no se persiguió ni se atribuyó a Quimera sin evidencia.

## Estimación, no medición

- Una imagen RGBA ocupa aproximadamente `ancho × alto × 4` bytes por copia: 1920×1080 ≈ 7,9 MiB; 3840×2160 ≈ 31,6 MiB; 16 MP ≈ 61 MiB. Eliminar URL duplicadas evita oportunidades de decodificación duplicada, pero WebKit puede compartir o retener cachés: el ahorro real puede ser **cero**. Para una foto de 4K, el orden de magnitud potencial es de decenas de MiB si existían copias decodificadas independientes. Con fondo predeterminado, este cambio no ahorra esa memoria.
- Retirar una superficie minimizada de 1920×1080 evita mantenerla como candidata de composición; cada búfer de ese tamaño ronda 7,9 MiB. No se suma como ahorro garantizado: WebKit puede haber descartado ya la superficie con `visibility:hidden`.
- El guardado del chat evita una copia temporal del grafo de objetos; no una segunda copia completa de todos los caracteres. El ahorro depende del número de mensajes/planes y no reduce el historial residente. La traza oculta deja de solicitar cuadros: mejora principalmente trabajo de CPU/GPU, sin cifra de RAM defendible.

No se puede proyectar un total ni prometer una reducción sobre los 233/136/66/65 MB observados en desarrollo.

## Cómo comparar en release

1. Usar builds release anterior y posterior, con las mismas opciones, monitor, escala, tamaño de ventana, tema y datos. Para compilar: en `prototipo/`, `CARGO_NET_OFFLINE=true bun --bun x tauri build --no-bundle`. No cambiar `CARGO_TARGET_DIR`. El comando requiere dependencias ya disponibles y puede ejecutar el build frontend configurado.
2. Abrir solo una versión a la vez, sin Vite ni inspector. Esperar 60 segundos. Anotar PID y memoria de Quimera, WebContent de la interfaz, Graphics and Media y Networking, identificando los procesos que pertenecen a esa instancia. No sumar servicios compartidos de macOS como si fueran privados.
3. Repetir tres veces: inicio sin páginas; abrir/aplicar/restaurar el mismo fondo grande varias veces y cerrar selector; abrir y minimizar/restaurar terminal y traza; abrir las mismas páginas, cambiar pestaña, minimizar, restaurar y cerrar todas. Registrar también después de 5–6 minutos para dar margen al throttling y a las cachés.
4. Comparar medianas y crecimiento tras diez ciclos, además de memoria estable. Verificar que vuelven los formularios, borradores, terminal y posición del GIF; comprobar el vuelo y el ajuste de terminal al restaurar. En Android repetir el ciclo de ocultar/volver con la misma imagen y escala del dispositivo.

## Pendientes y límites

El chat persiste y carga todos los proyectos y renderiza todos sus mensajes: sigue sin tope. Resolverlo sin perder datos requiere paginación/archivo y acceso a mensajes anteriores; no se truncó el historial. El cambio de guardado reduce el pico temporal, no ese crecimiento. Las páginas de terceros mantienen su consumo propio; hay que medir si su actividad oculta se reduce en la versión concreta de macOS/WebKit. Tampoco se verificó la política del motor en Android en hardware.

Pruebas añadidas: URL estática compartida y revocación de ambos recursos del GIF; efecto real de la traza con reloj controlado (oculta, visible, cancelación y fin); persistencia del chat con proxies reales. No sustituyen una prueba visual ni un perfil de memoria en release.

Validación final: `bun test src`: 562 pruebas pasan, ninguna falla. `bun run check`: 0 errores y 0 advertencias; ningún archivo de código supera 950 líneas. `git diff --check` limpio. No se tocó Rust, no se ejecutó Cargo ni se instalaron dependencias.
