# Weir para macOS

La app usa Tauri 2 y el WebView del sistema. Fiber sigue ejecutándose en Node; Castor es opcional. No instala ni llama agentes al iniciar.

## Preparar

Instala Node.js 22 o posterior y Rust con el instalador oficial de rustup (no Homebrew ni MacPorts):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
cargo install tauri-cli --locked
cd frontend && npm install && cd ../desktop/src-tauri
```

Si Node no está en el `PATH` de macOS, define `WEIR_NODE` con la ruta completa al ejecutable `node`.

## Ejecutar y empaquetar

Desde `desktop/src-tauri`:

```sh
cargo tauri dev
cargo tauri build
```

El `.app` queda en `desktop/src-tauri/target/release/bundle/macos/`. Fiber escucha solo en `127.0.0.1:4327`; se conserva su código de operador y su protección CSRF. Los logs de los procesos iniciados por Weir quedan en `~/Library/Application Support/Weir/logs/`. Al cerrar, Weir termina únicamente los grupos de procesos que inició.
