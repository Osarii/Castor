# Informe: combinaciones de teclas en ui_tecla

Se amplió `ui_tecla` para aceptar teclas de una lista cerrada y combinaciones con modificadores separados por `+`, además del formato compacto `⌘K`. Se normalizan `ESC`, `Ctrl`, `Cmd`/`Command`/`⌘`, `Return`, `Del` y `Space`. Se rechazan entradas vacías, alias repetidos, combinaciones incompletas y teclas fuera de la lista.

El puente emite `keydown`, `keypress` y `keyup` con `key`, los cuatro indicadores de modificador y `bubbles:true`. La normalización está duplicada en `fiber-rs` y `src-tauri`, documentada junto a las funciones y en `docs/mcp-castor.md`.

Validación ejecutada en `target-ui`:

- `cargo test --manifest-path prototipo/src-tauri/Cargo.toml ui_bridge --lib`: 6 pruebas correctas.
- `cargo test --manifest-path prototipo/fiber-rs/Cargo.toml --lib mcp`: 13 pruebas correctas.

No se probó la interacción en un webview real. Las pruebas verifican el JavaScript emitido y el payload validado entre cliente y puente.
