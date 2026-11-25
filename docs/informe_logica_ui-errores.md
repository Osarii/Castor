# Informe: correcciones del puente UI

## Cambios

- El cliente MCP ahora lee y analiza el cuerpo JSON también cuando HTTP no es 200, presenta el mensaje `error` del puente y conserva el mensaje específico para HTTP 401/token.
- `ui_snapshot` marca cada elemento con `data-castor-ref`. `ui_click` y `ui_escribir` localizan el nodo actual por esa marca y dan un error que indica la referencia fallida y pide un nuevo `ui_snapshot` si ya no está conectado o visible.
- `ui_click` desplaza el elemento al centro antes de activarlo. `ui_escribir` valida inputs, textareas y contenido editable, y emite `input` y `change`.
- Se actualizaron las pruebas unitarias y `docs/mcp-castor.md`.

## Verificación

- `CARGO_TARGET_DIR=target-ui cargo test ui_bridge` en `prototipo/src-tauri`: 7 pruebas pasaron.
- `CARGO_TARGET_DIR=target-ui cargo test --lib mcp::tests::herramientas_ui_envian_acciones_y_validan_permiso_y_puente` en `prototipo/fiber-rs`: pasó.
- `CARGO_TARGET_DIR=target-ui cargo test --lib mcp` en `prototipo/fiber-rs`: 12 pasaron y 1 falló en `servidor_inyecta_ejecutor_y_unifica_doble_continuar` (esperaba `verificada`, recibió `esperando_aprobacion`); no está relacionado con UI.
- `git diff --check`: sin errores.

No se probó la interacción en una app abierta. Las referencias siguen la identidad del atributo hasta que otro snapshot las reasigna o la app las sustituye; ante ausencia/ocultamiento se requiere actualizar el snapshot.
