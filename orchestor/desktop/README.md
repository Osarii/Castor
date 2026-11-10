# Weir · Mission Control (macOS)

Aplicación de escritorio nativa para Weir construida con **Tauri 2** (Rust + WebView del sistema) y una interfaz en **Svelte 5** empaquetada con **Vite** y **Bun**.

- **Sin Node.js en el producto:** la aplicación utiliza el motor **Fiber** escrito íntegramente en Rust como dependencia directa en el workspace de Cargo (`orchestor/Cargo.toml`). No hay servidor Node en segundo plano ni sidecars de JavaScript en tiempo de ejecución.
- **Sin Node para compilar la interfaz:** Svelte se compila con Bun (`~/.bun/bin/bun`) a activos estáticos (`desktop/ui/dist/`), sin requerir Node en la máquina de desarrollo.
- **Backend real en Rust (`RealFiberBackend`):** los comandos Tauri leen proyectos y misiones de la evidencia histórica real (`evidence/`) y de la carpeta de datos de la app (`~/Library/Application Support/Weir/`). Validan contratos S0 con las reglas estrictas de `fiber::contracts` y ejecutan misiones en hilos desacoplados emitiendo eventos canónicos de la sección 8 hacia Tauri.
- **Cancelación segura:** `cancelar_mision` señala atómicamente el flag de cancelación, mata de inmediato los grupos de procesos hijos y garantiza que una misión cancelada o interrumpida **nunca** quede con veredicto `VERIFIED` (pasa a `CANCELLED`).
- **Castor independiente:** Castor corre como servicio aparte en Go (`http://127.0.0.1:8080`). La aplicación consulta su endpoint `GET /health` para reportar el estado de Castor y de la PC (Ollama en `11434` y reranker en `11435`). El puente de ayuda de Castor permanece apagado por defecto y se puede activar o desactivar desde la interfaz.
- **Tamaño y memoria medidos:**
  - Binario release `weir-desktop`: **10.79 MiB** (11.3 MB).
  - Paquete macOS `.app` (`Weir.app`): **10.80 MiB** (11.06 MB).
  - Memoria en reposo (RSS): **~46 MB** (incluyendo el runtime WebKit completo de macOS, comparado con los >150 MB de Electron).

## Workspace de Cargo

La aplicación forma parte del workspace central `orchestor/Cargo.toml` junto al crate `fiber`:

```toml
[workspace]
members = [
    "fiber",
    "desktop/src-tauri",
]
resolver = "2"
```

## Pruebas y compilación

### 1. Interfaz Svelte (Bun)

Desde `desktop/ui`:

```sh
export PATH="$HOME/.bun/bin:$PATH"
bun test        # 9 pruebas unitarias de Mission Control
bun run build   # genera desktop/ui/dist en ~800ms
```

### 2. Backend y Paridad de API (Rust)

Desde `orchestor/`:

```sh
export PATH="$HOME/.cargo/bin:$PATH"

# Pruebas unitarias y de integración de la app (18 pruebas en total)
cargo test -p weir-desktop

# Toda la suite del workspace (Fiber + Desktop, 112 pruebas en verde)
cargo test --workspace

# Linter y formateo
cargo clippy --workspace --all-targets
cargo fmt --all --check
```

### 3. Empaquetado con Tauri 2

Desde `desktop/src-tauri`:

```sh
export PATH="$HOME/.bun/bin:$HOME/.cargo/bin:$PATH"

# Modo desarrollo
cargo tauri dev

# Empaquetado release (.app final en target/release/bundle/macos/Weir.app)
cargo tauri build
```

## Comandos Tauri expuestos

| Comando | Parámetros | Descripción |
|---|---|---|
| `estado_servicios` | — | Estado del motor Fiber, `GET /health` de Castor (`127.0.0.1:8080`) y la PC (Ollama y reranker). |
| `listar_proyectos` | — | Lista proyectos registrados en `live-projects` y aquellos descubiertos en la evidencia histórica. |
| `listar_misiones` | `proyecto?: string` | Lista de misiones cargadas desde `evidence/` y la memoria activa, ordenadas cronológicamente. |
| `detalle_mision` | `id: string` | Detalle completo de una misión: veredicto, asignaciones S0, ciclos de prueba/auditoría, recibos, tokens y línea de tiempo de eventos. |
| `validar_manifiesto` | `manifiesto: string` | Valida un manifiesto JSON contra el contrato S0 canónico de Fiber, calculando hashes SHA-256 y presupuesto. |
| `crear_mision` | `manifiesto: string` | Arranca la misión en un hilo secundario y emite eventos en tiempo real hacia la interfaz. |
| `cancelar_mision` | `id: string` | Cancela la misión activa, mata los grupos de procesos y asegura veredicto `CANCELLED` (nunca `VERIFIED`). |
| `configurar_puente_castor` | `activo: bool` | Enciende o apaga el puente opcional Fiber → Castor (apagado por defecto). |
