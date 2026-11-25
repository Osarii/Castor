# Informe: herramientas MCP para la interfaz

Rama: `logica/ui-mcp`

Se añadieron `ui_snapshot`, `ui_click`, `ui_escribir`, `ui_tecla`, `ui_esperar` y `ui_texto` a `castor-mcp`. Las herramientas requieren `CASTOR_MCP_PERMITIR_UI=1`, leen `ui-bridge.json` desde la carpeta de datos y conectan únicamente a `127.0.0.1`. El cliente valida puerto, token, referencias y argumentos, aplica tiempos límite y limita las respuestas a 128 KiB; admite respuestas HTTP con longitud fija o chunked y comunica los rechazos 401.

Se agregaron las herramientas a `tools/list`, documentación de uso y una prueba con servidor HTTP falso que comprueba el protocolo de cada acción, permiso denegado, respuesta 401, puente ausente y referencias inválidas.

## Verificación

- `cargo clippy --all-targets`: correcto; reportó advertencias existentes fuera de los archivos modificados.
- `cargo test -- --skip captura`: correcto en el segundo intento, 190 pasaron, 2 ignoradas y 1 filtrada. El primer intento mostró fallos concurrentes en pruebas existentes que no se reprodujeron al repetirlo.
- Pruebas puntuales de publicación `tools/list` y del puente UI: correctas.
- Los comandos Rust usaron `CARGO_TARGET_DIR=/Users/osariii/Documents/Castor_PF_ui_mcp/target-ui`.

No se añadió ninguna dependencia.
