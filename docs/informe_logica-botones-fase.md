# Informe: acciones por fase en el resumen

Fecha: 2026-11-25 · Rama: `logica/botones-fase` · Sin push ni fusión.

## Implementación

- El resumen muestra **Integrar fase** solo cuando la tarea está `verificada`, tiene `rama_fase` y todavía no tiene `integrada_en`.
- El resumen muestra **Cancelar fase** solo cuando la tarea está `en_curso`.
- Ambas acciones piden confirmación, se desactivan mientras hay otra acción activa y recargan los objetivos mediante el flujo ya existente de `TrabajoPersistente`.
- `confirmar_integracion` se invoca con `{ id, tarea }`, sin `base_commit`, de acuerdo con el flujo de ramas por fase documentado en `informe_concurrencia_real.md`.
- Los errores `CONFLICTO_INTEGRACION` se conservan explícitamente en el mensaje mostrado.
- Se añadieron las propiedades serializadas de rama, commit e integración al tipo `TareaObjetivo`, wrappers de servicio y pruebas del modelo para habilitación de botones y reconocimiento de conflictos.

## Verificación

- `CARGO_TARGET_DIR=/tmp/castor-logica-botones-fase-target cargo clippy --all-targets -- -D warnings`: OK.
- `CARGO_TARGET_DIR=/tmp/castor-logica-botones-fase-target cargo test --no-fail-fast -- --skip captura`: 199 aprobadas, 7 fallidas y 2 ignoradas. Los 7 fallos son de `isolation::macos`; `sandbox-exec` devuelve `Operation not permitted` en este entorno restringido. Las demás suites concluyeron correctamente.
- `CARGO_TARGET_DIR=/tmp/castor-logica-botones-fase-target cargo test --lib` en `src-tauri`: 48 aprobadas.
- `bun install --frozen-lockfile`: OK.
- `bun test`: 264 aprobadas.
- `bun run check`: OK, 0 errores y 0 avisos.
- `bun run lineas`: OK, ningún archivo supera 950 líneas.

## Alcance omitido y riesgo

No se añadieron controles para estados distintos de verificación pendiente de integrar o fase en curso. La integración modifica la rama actual del repositorio mediante merge, por lo que se mantiene la confirmación explícita antes de ejecutarla.
