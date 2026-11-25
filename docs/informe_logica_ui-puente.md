# Informe: puente de UI en Tauri

Se añadió `ui_bridge.rs` al arranque de Tauri solo en builds debug. El servidor HTTP se activa únicamente con `CASTOR_UI_BRIDGE=1`, escucha en loopback, genera un token aleatorio de 32 caracteres hexadecimales y publica puerto/token en `ui-bridge.json`. El hilo de escucha se detiene al destruir la ventana principal y elimina el archivo.

La ruta `POST /ui` valida el Bearer token con comparación de tiempo constante, limita cabeceras y cuerpo y solo acepta las seis acciones fijas. Los valores del cliente se serializan como literales JSON; nunca se reciben ni evalúan scripts arbitrarios. El webview devuelve snapshot, texto o resultado de interacción por callback.

## Comprobaciones

- `cargo check --manifest-path prototipo/src-tauri/Cargo.toml`: correcto.
- `cargo test --manifest-path prototipo/src-tauri/Cargo.toml ui_bridge::tests`: 4 pruebas correctas.
- `cargo clippy --manifest-path prototipo/src-tauri/Cargo.toml`: sin errores; informa tres avisos preexistentes en `src/vista_fases.rs`.

No se abrió la app. El archivo se escribe en `CASTOR_DATA_DIR` o, en su ausencia, en el directorio de datos de la app.
