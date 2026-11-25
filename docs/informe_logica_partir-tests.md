# Informe: modularización de pruebas persistentes

**Rama:** `logica/partir-tests`  
**Fecha:** 2026-11-25

## Decisiones

- El único archivo `.rs`, `.svelte` o `.ts` que superaba el límite de 950 líneas era `prototipo/fiber-rs/tests/objetivos_persistentes.rs` (1373 líneas). Los demás archivos ya respetaban el límite.
- Se convirtió el test de integración en `tests/objetivos_persistentes/main.rs` con cuatro módulos por tema (`creacion_validacion`, `ciclo_aprobacion`, `recuperacion`, `integracion`) y `ayuda.rs` para las fixtures compartidas. Cargo reconoce el `main.rs` del directorio como un solo binario de integración.
- Se mantuvieron sin cambios los cuerpos de las pruebas y sus aserciones. La comparación de `cargo test --test objetivos_persistentes -- --list` antes y después fue idéntica.

## Verificaciones

- `cargo test --workspace` en `prototipo/fiber-rs`: 197 pasaron, 2 ignoradas, 5 fallaron en pruebas existentes de API/proveedores (`api::tests::flujo_completo_api_bootstrap_sesion_proyecto_mision_y_sse` y cuatro diagnósticos de proveedores que esperan disponibilidad local).
- `cargo test --workspace` en `prototipo/src-tauri`: 47 pasaron.
- `cargo clippy --workspace --all-targets -- -D warnings`: siguen 3 avisos existentes, comprobados en la rama base: dos `type_complexity` en `src/isolation/macos.rs` y un `needless_question_mark` en `src/autonomia.rs`.
- `bun install --frozen-lockfile`, `bun run check`, `bun test` y `bun run lineas`: completados; 258 pruebas Bun pasaron y el chequeo de líneas no encontró archivos sobre el límite.
- `git diff --check`: sin errores.

El `CARGO_TARGET_DIR` usado fue `/tmp/castor-partir-tests-target`, fuera del repositorio.
