# Carpetas del MCP de Quimera

El MCP usa `biblioteca/` dentro de `CASTOR_DATA_DIR` cuando existe. Si falta y la carpeta configurada se llama `fiber`, usa la biblioteca hermana, incluso cuando solo tiene `catalogo.json`. La entrega de aportes a las fases conserva su resolver.

Para `ui_*`, el MCP lee primero el `ui-bridge.json` local y devuelve su error si es inválido. Cuando el archivo falta bajo `fiber`, busca en la carpeta padre y rechaza enlaces simbólicos allí. Si el puerto en localhost está cerrado, conserva el archivo e indica cómo abrir la versión de desarrollo con `CASTOR_UI_BRIDGE=1`.

## Verificación

| Corrida | Aprobadas | Fallidas | Ignoradas |
| --- | ---: | ---: | ---: |
| `cargo test --locked` en `fiber-rs`, antes | 830 | 19 | 20 |
| `cargo test --locked` en `fiber-rs`, después | 839 | 19 | 20 |

Las nueve pruebas nuevas pasaron. Los dos comandos terminaron con código 101 por las mismas 19 pruebas de aislamiento. El sandbox de Codex impidió que `sandbox-exec` aplicara los perfiles de Seatbelt, y Cargo se detuvo al terminar las pruebas de la biblioteca Rust. La solicitud para repetir la corrida base fuera del sandbox fue rechazada.

`cargo check --locked` en `src-tauri` pasó con código 0.

Después, Claude repitió `cargo test --locked` en `fiber-rs` fuera del sandbox de Codex: 858 aprobadas, 0 fallidas y 20 ignoradas en la biblioteca Rust, y todas las pruebas de integración aprobadas. Las 19 fallas anteriores eran del sandbox.

Claude hizo los dos commits porque el sandbox de Codex no permitió escribir en Git.
