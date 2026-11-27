# Quimera

App de escritorio (Tauri 2 + Svelte 5) que orquesta agentes de código (Claude, Codex y Antigravity) con el motor **Fiber**, escrito en Rust. Todo el código es Rust y Svelte; no hay Node en la app ni servidores externos.

## Estructura
- `prototipo/src` — interfaz Svelte 5.
- `prototipo/src-tauri` — aplicación Tauri (Rust); arranca el servidor Quimera embebido.
- `prototipo/servidor-rs` — servidor Quimera local en Rust (cuentas, sesiones, proyectos, dispositivos).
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

## Seguridad y registro de integraciones

| Documento | Contenido |
| --- | --- |
| [Seguridad del proyecto](docs/SEGURIDAD.md) | Controles, privacidad, referencias ISO, evidencia y límites. |
| [Integraciones de seguridad y mejoras](docs/INTEGRACIONES-SEGURIDAD-Y-PROYECTO.md) | Funciones incorporadas, commits, verificaciones y pendientes. |
| [OWASP Top 10:2025](docs/OWASP-TOP-10-2025.md) | A01–A10, cobertura real, relación con la presentación y plan de comprobación. |
| [Operación y validación](docs/SEGURIDAD-OPERACION-Y-VALIDACION.md) | Arquitectura, configuración, contratos de entrada y pruebas en entorno real. |
| [Trabajo realizado](docs/REGISTRO-TRABAJO-REALIZADO.md) | Motivo, alcance, archivos y evidencia de los cambios y de las entregas documentales. |

Los documentos distinguen implementación, verificación local y despliegue pendiente. No acreditan por sí solos una certificación de seguridad ni la publicación de una actualización.
