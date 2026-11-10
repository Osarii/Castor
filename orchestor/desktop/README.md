# Weir · Mission Control (macOS)

Aplicación de escritorio nativa para Weir construida con **Tauri 2** (Rust + WebView del sistema) y una interfaz en **Svelte 5** empaquetada con **Vite** y **Bun**.

- **Sin Node.js en el producto ni para compilar:** la interfaz se compila con Bun (`~/.bun/bin/bun`) a activos estáticos (`desktop/ui/dist/`) y la aplicación instalada no incluye ningún runtime de JavaScript ni lanza procesos de Node.
- **Comunicación IPC:** la interfaz se comunica con el backend de Rust exclusivamente mediante comandos de Tauri (`invoke`), con capacidades mínimas (`capabilities/default.json`) y una política `Content-Security-Policy` estricta.
- **Castor independiente:** Castor corre como servicio aparte en Go (`http://127.0.0.1:8080`). La aplicación únicamente consulta su endpoint `GET /health` con timeout corto para mostrar el estado de Castor y de la PC (Ollama en `11434` y reranker en `11435`); no lo arranca ni lo detiene.

## Requisitos y preparación

1. **Rust y Tauri CLI** (instalador oficial `rustup`, sin Homebrew):
   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source "$HOME/.cargo/env"
   cargo install tauri-cli --locked
   ```

2. **Bun** (para instalar dependencias de la interfaz, correr pruebas de UI y generar `desktop/ui/dist`):
   ```sh
   curl -fsSL https://bun.sh/install | bash
   export PATH="$HOME/.bun/bin:$PATH"
   ```

3. **Instalar dependencias de la interfaz Svelte:**
   ```sh
   cd desktop/ui
   bun install
   ```

## Pruebas y compilación de la interfaz

Desde `desktop/ui`:

```sh
export PATH="$HOME/.bun/bin:$PATH"
bun test
bun run build
```

Desde `desktop/src-tauri`:

```sh
cargo test
cargo clippy --all-targets
```

## Desarrollo y empaquetado con Tauri 2

Desde `desktop/src-tauri`:

```sh
export PATH="$HOME/.bun/bin:$HOME/.cargo/bin:$PATH"

# Modo desarrollo (levanta Vite en 127.0.0.1:1420 y abre la ventana de Tauri)
cargo tauri dev

# Empaquetado de depuración o producción (.app en macOS)
cargo tauri build --debug
cargo tauri build
```

El paquete `.app` se genera en `desktop/src-tauri/target/debug/bundle/macos/Weir.app` (con `--debug`) o en `desktop/src-tauri/target/release/bundle/macos/Weir.app`.

## Comandos Tauri expuestos

| Comando | Parámetros | Descripción |
|---|---|---|
| `estado_servicios` | — | Estado del motor Fiber, `GET /health` de Castor (`127.0.0.1:8080`) y la PC (Ollama y reranker). |
| `listar_proyectos` | — | Lista de proyectos registrados con su rama, commit base y contrato de pruebas. |
| `listar_misiones` | `proyecto?: string` | Lista de misiones con estado y veredicto (`VERIFIED`, `FAILED`, `BLOCKED`, `RUNNING`, `CANCELLED`). |
| `detalle_mision` | `id: string` | Detalle completo de una misión: veredicto con motivo, asignaciones S0, ciclos (candidato, pruebas, auditoría), consultas a Castor, recibos con tokens y línea de tiempo de eventos. |
| `validar_manifiesto` | `manifiesto: string` | Valida un manifiesto JSON contra las reglas del contrato S0 y calcula el presupuesto de invocaciones y hashes SHA-256. |
| `crear_mision` | `manifiesto: string` | Valida el manifiesto S0 y registra una nueva misión en el backend. |
| `cancelar_mision` | `id: string` | Cancela una misión en curso (`RUNNING`), dejándola en `CANCELLED` (nunca `VERIFIED`). |
| `configurar_puente_castor` | `activo: bool` | Enciende o apaga el puente opcional Fiber → Castor (apagado por defecto). |
