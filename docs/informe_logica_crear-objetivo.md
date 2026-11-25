# Informe: creación de objetivos por fases desde la UI

Fecha: 2026-11-25 · Rama: `logica/crear-objetivo` · Sin push ni fusiones.

## Cambios

- La vista de fases previstas ofrece «Crear objetivo con estas fases» cuando ya hay un plan. Envía la plantilla del objetivo actual, las cuentas explícitas por fase, las cuentas disponibles del proveedor con sesión para el reparto, `repartir_cuentas` y `concurrencia_maxima_fases`.
- Valida concurrencia como entero de 1 a 4, previene envíos repetidos y muestra carga/errores en UI. Tras crear, recarga objetivos y anuncia que quedó en pausa.
- El comando Tauri aplica las dos opciones de política al objetivo nuevo. `listar` expone las variantes originales de tarea para reutilizar manifiestos validados de plantilla.
- Se añadió prueba Bun para el payload Tauri de creación por fases.

## Verificación

- `bun install --frozen-lockfile`: OK.
- `bun test`: 263 aprobadas.
- `bun run check`: 0 errores, 0 avisos; `bun run lineas`: ningún archivo excede 950 líneas.
- `cargo clippy --all-targets -- -D warnings`: OK.
- `cargo test --no-fail-fast -- --skip captura`: el comando indicado falla en 7 pruebas existentes de `isolation::macos`, porque `sandbox_apply` devuelve `Operation not permitted` en el sandbox de este entorno. Excluyendo esas pruebas (`--skip isolation::macos::tests`), pasaron 195 unitarias + 1 binaria y todas las integraciones, incluidas 12 de fases concurrentes.
- `src-tauri cargo test --lib`: 48 aprobadas.

No se ejecutaron agentes reales ni la aplicación Tauri.
