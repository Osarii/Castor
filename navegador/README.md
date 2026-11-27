# Lodge: estado del motor y del navegador

Lodge está en fase experimental. La rama contiene dos rutas que deben distinguirse:

1. **`browser-core` + host Slint:** un motor propio de documentos estáticos, escrito en Rust. Es el motor integrado en la vista básica actual.
2. **`prototipos/servo-lodge`:** una prueba de Servo 0.8 abierta en una ventana aparte. Sirve para evaluar un motor web existente; todavía no sustituye a `browser-core`.

No es aún un navegador completo ni está listo para distribuirse como reemplazo de Brave/Chromium.

## Qué funciona en `browser-core`

- Solicitudes HTTP(S) con límites configurables: conexión, tiempo total, redirecciones y cuerpo; descompresión gzip, Brotli y deflate dentro del límite.
- Cancelación de navegación y descarte de respuestas viejas para que no sobrescriban una pestaña activa.
- Rechazo de downgrade HTTPS→HTTP y política por host antes del documento y cada redirección. La lista incrustada incluye 2 893 dominios; por ahora protege solo documentos, no subrecursos.
- Extracción acotada de título, texto visible y enlaces HTTP(S) de HTML estático.
- Un DOM propio y un subconjunto de CSS/layout que dibuja texto y fondos en Slint.
- Vista Lodge opcional (`--features navegador`) con hasta cinco pestañas, URL, historial, atrás/adelante, recargar y parar.
- `Sec-GPC: 1` y ausencia de cabecera `Referer` en el cliente de red.

El host es independiente del Quimera Tauri actual. La feature del navegador está apagada por defecto; no se migraron a esta ventana los proyectos, chats ni Fiber de Quimera.

## Qué funciona en la prueba de Servo

- El crate aislado compila para Windows con Servo 0.8.0.
- El botón **Probar Servo** en Lodge lanza el binario experimental y le pasa la URL actual.
- Servo abre su propia ventana/contexto gráfico; la URL `https://example.org/` llegó a renderizar texto e iconos.
- El prototipo reenvía movimiento y clic de mouse, rueda, teclado básico y F5 para recargar.

Servo aún no está embebido en la ventana Slint. No comparte pestañas, historial, perfil, cookies ni política de bloqueo con el host. La pantalla inicial blanca observada se corrigió separando el evento de frame listo del wakeup de Servo; después de ese cambio la página de ejemplo se dibujó.

## Cómo compilar y abrir

Desde `navegador/prototipos/servo-lodge`:

```powershell
cargo build
cargo run -- https://example.org/
```

Desde esa misma carpeta se puede iniciar Lodge así:

```powershell
cargo run --manifest-path ../../host-native/Cargo.toml --features navegador
```

En Lodge, abre **Lodge (experimental)** desde el menú del lienzo y pulsa **Probar Servo**. El puente busca el ejecutable debug en `prototipos/servo-lodge/target/debug`; el build de release aún no está cableado.

## Consumo de memoria: lectura actual

En una ejecución de la prueba Servo con una sola página (`example.org`), Windows reportó **~242 MiB de Working Set** para el proceso principal. Es una observación puntual del prototipo debug, no una prueba comparativa: no se midieron en las mismas condiciones el motor propio, Servo release y Chromium, ni varias páginas o estados de reposo. Por tanto, no permite concluir que Servo ahorre RAM.

No existe un navegador web general de consumo cero o casi cero: incluso una página simple necesita el motor, parsers HTML/CSS, DOM y layout, fuentes, decodificación de imágenes, compositor/superficie gráfica, red y estructuras del sitio. Las páginas pueden crear heaps JavaScript, canvases y buffers grandes; el navegador no siempre puede recuperarlos sin romper estado visible para la página.

Chromium añade memoria base por su arquitectura multiproceso y procesos de render separados; ese coste compra aislamiento y permite que un renderer falle sin derribar todo el navegador. Reducir o compartir procesos puede bajar parte del coste, pero debilita el aislamiento, aumenta el radio de fallo y no elimina el estado de cada página. El propio diseño de Servo sigue usando SpiderMonkey para JavaScript y WebRender para pintar; cambiar a Servo evita depender de Chromium, pero no elimina esos subsistemas ni garantiza una huella menor. Fuentes: [arquitectura de Servo](https://book.servo.org/design-documentation/architecture.html), [modelo multiproceso de Chromium](https://www.chromium.org/developers/design-documents/multi-process-architecture/) y [guía de memoria de Chromium](https://www.chromium.org/developers/memory-usage-backgrounder/).

Para acercarse a una huella menor hay que fijar un presupuesto y medirlo en páginas y condiciones iguales. Las palancas son limitar pestañas y cachés, diferir recursos, descargar/recrear pestañas de fondo bajo presión de memoria y evitar funciones web que el producto no necesita. Descartar pestañas ahorra memoria a cambio de volver a cargarlas y puede perder estado no guardado. Un motor estático sencillo puede ser más pequeño, pero no ejecuta muchas aplicaciones web y no ofrece compatibilidad equivalente.

## Verificación disponible

- `cargo check --features navegador` del host Slint: pasó en Windows.
- `cargo check` y `cargo build` del prototipo Servo 0.8: pasaron en Windows.
- La página pública `https://example.org/` se observó renderizada en Servo.
- Las pruebas anteriores del `browser-core` y de fases P02–P06 están descritas en [`../docs/navegador/`](../docs/navegador/). No se volvieron a ejecutar todas en esta integración.

## Pendiente antes de considerarlo funcional

- Integrar Servo dentro de Lodge o decidir mantenerlo como proceso separado.
- Navegación completa, controles e historial compartidos, persistencia de perfil, cookies y permisos.
- Cargar y filtrar subrecursos; completar JavaScript, CSS, imágenes, fuentes, multimedia y accesibilidad en el motor propio si continúa.
- Probar sitios representativos, seguridad y bloqueos sin convertir páginas maliciosas en una vía de ejecución no aislada.
- Medir Working Set y Private Bytes de todos los procesos en builds release con conjunto fijo de páginas, pestañas, extensiones, cachés y tiempos de reposo.

Hasta cerrar esos puntos, Lodge es un prototipo de navegador con dos motores en evaluación, no un navegador privado ni completo.
