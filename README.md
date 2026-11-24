# Castor

App de escritorio (Tauri 2 + Svelte 5) que orquesta agentes de código (Claude, Codex y Antigravity) con el motor **Fiber**, escrito en Rust. Todo el código es Rust y Svelte; no hay Node en la app ni servidores externos.

## Estructura
- `prototipo/src` — interfaz Svelte 5.
- `prototipo/src-tauri` — aplicación Tauri (Rust); arranca el servidor Castor embebido.
- `prototipo/servidor-rs` — servidor Castor local en Rust (cuentas, sesiones, proyectos, dispositivos).
- `prototipo/fiber-rs` — motor Fiber: objetivos por fases, aislamiento y proveedores.
- `docs/` — estado, contratos e informes. Empieza por `docs/EMPEZAR.md` y `docs/ESTADO.md`.

## Arrancar
```bash
cd prototipo
bun install --frozen-lockfile
bun run tauri dev
```
Necesita Rust, Bun y las variables de `docs/EMPEZAR.md` (`.env.local`). En Windows usa `bun run tauri ...` (no existe `bunx`).

## Pruebas
```bash
cd prototipo && bun test && bun --bun svelte-check --tsconfig ./tsconfig.json
cd src-tauri && cargo test && cargo clippy -- -D warnings
cd ../servidor-rs && cargo test
```

## Reglas del proyecto
Solo Rust y Svelte; todo real, sin simulación; nada que gaste cuota de agentes se ejecuta sin que el operador pulse «Continuar».

## Seguridad del mini proyecto

Consulta el [README de seguridad](docs/SEGURIDAD.md) para ver las protecciones, las pruebas, el inventario de archivos y el material para la presentación.

## Registro de integraciones

Consulta el [registro de seguridad y mejoras del proyecto](docs/INTEGRACIONES-SEGURIDAD-Y-PROYECTO.md) para ver las medidas incorporadas, la trazabilidad de los cambios, las verificaciones realizadas y los pendientes de despliegue.

Consulta también el [mapa OWASP Top 10:2025 de Castor](docs/OWASP-TOP-10-2025.md), con controles existentes, evidencia y pendientes por categoría.
