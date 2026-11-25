# Informe: lógica de UI y atajos

Fecha: 2026-11-25  
Rama: `logica/ui-atajos2`

## Hallazgos y cambios

- Los handlers `svelte:window onkeydown` de `Paleta.svelte` y `Arbol.svelte` comparan las teclas y modificadores; no comprueban `target`, foco del documento, `code` o plataforma. El puente anterior despachaba desde `document.activeElement || document.body`, haciendo depender el camino del evento del foco DOM dentro de WKWebView. Se cambió a despacho único sobre `window`, donde los handlers globales reciben directamente el evento. `isTrusted` sigue siendo falso por la limitación de `dispatchEvent`.
- `ui_click` y `ui_escribir` podían lanzar excepciones antes de devolver un valor a `eval_with_callback`; ahora capturan errores y el servidor los entrega como errores útiles. Una referencia ausente u obsoleta dice que se ejecute `ui_snapshot` de nuevo.
- `ui_tecla` rechaza explícitamente combinaciones fuera de la lista existente, por ejemplo `Meta+z`, y explica los modificadores admitidos.
- La captura de ventana intenta activar el proceso solicitado mediante System Events antes de enumerar ventanas. Si macOS deniega el acceso, el error dirige al permiso de Accesibilidad. La Grabación de pantalla sigue siendo necesaria para `screencapture`.
- `docs/mcp-castor.md` refleja el despacho global, los errores de refs y permisos para captura.

## Evidencia y límites

La inspección de los dos handlers confirmó que los atajos relevantes solo dependen de `key`, `metaKey`/`ctrlKey` y `shiftKey`; no hay comprobaciones de `target`, `document.hasFocus()`, `navigator.platform` ni `isTrusted`. La causa verificable en el puente era enviar el evento desde el elemento activo en lugar del `window` que aloja los listeners Svelte globales. Despacharlo directamente en `window` elimina esa dependencia; el comportamiento de eventos sintéticos en WKWebView aún requiere comprobarse con la ventana real.

No se arrancó la app ni se comprobó Meta+k → Escape → Control+n. Falta `prototipo/node_modules`, y las reglas de la tarea prohíben instalar con Node/npm. El host es macOS x86_64 y Rust está disponible.

## Decisiones

- No se modificaron los handlers de producción porque su lógica de teclado ya acepta las combinaciones indicadas y no exige eventos confiables.
- La elevación de ventana se hace con permiso explícito de Accesibilidad de macOS; no se intenta evitar los permisos del sistema.
- Se mantuvieron los límites de teclas, validación de parámetros y autorización existentes.

## Verificación

`CARGO_TARGET_DIR=/tmp/castor-atajos2-target cargo test --manifest-path prototipo/src-tauri/Cargo.toml ui_bridge --lib`: 9 pruebas pasaron.  
`CARGO_TARGET_DIR=/tmp/castor-atajos2-target cargo test --manifest-path prototipo/fiber-rs/Cargo.toml ui_tecla --lib`: 1 prueba pasó.
