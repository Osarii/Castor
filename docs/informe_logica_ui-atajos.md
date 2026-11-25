# Informe: compatibilidad de `ui_tecla` con atajos de Castor

Se revisaron los handlers de `prototipo/src`: `Paleta.svelte` registra `teclasGlobales` en `<svelte:window onkeydown={...}>`, compara `e.key.toLowerCase()` con `k`/`n` y revisa `metaKey`/`ctrlKey` y modificadores; `Arbol.svelte` registra igualmente el atajo `j` con `onkeydown`. Los handlers de campo se limitan a flechas, Enter y Escape. No se encontraron comprobaciones de `code`, `keyCode`, `which`, fase de captura ni `isTrusted`.

El emisor de `tecla` ahora adjunta `code`, `keyCode`, `which`, `location`, `cancelable` y `composed`, y conserva `key` minúscula según la entrada. Despacha una vez desde el elemento activo con propagación: así el evento llega al listener en `window` sin duplicar el atajo. Los eventos emitidos por `dispatchEvent` tienen `isTrusted === false`; si un handler llegara a exigirlo, no puede falsificarse desde JavaScript y la alternativa sería exponer una acción de automatización segura que llame a la acción existente.

Se añadieron pruebas unitarias para `Meta+k`, `Control+n` y `Meta+Shift+j`, además de actualizar `docs/mcp-castor.md`.

Validación: `CARGO_TARGET_DIR=/tmp/castor-ui-atajos-target cargo test --manifest-path prototipo/src-tauri/Cargo.toml ui_bridge --lib` pasó con 7 pruebas correctas; `git diff --check` pasó. El intento inicial con target relativo dejó una carpeta de seguimiento RTK que fue eliminada; la compilación final quedó fuera del worktree. No se probó en un webview real.
