# Plantillas en fiber-rs: informe

Fecha: 2026-11-20. Código: `prototipo/fiber-rs/src/plantillas.rs` (módulo), `mission_orchestration.rs` (`ejecutar_mision_plantilla`), `mission.rs` y `contracts.rs` (campos `plantilla` y `datos_proyecto` del manifiesto).

## Enfoque
El agente escribe lo mínimo. Una plantilla en `.zip` local trae huecos con nombre y origen:
- `fuente: "proyecto.<ruta>"`: se rellena directo con los datos del proyecto (sin modelo).
- `fuente: "redactar"`: lo escribe el agente (solo esos; si no hay ninguno, el redactor no se invoca).
- Sin `fuente`: se trata como `redactar` (compatible con el diseño de Gravity).
Si falta un dato de un hueco directo, el error lista todos los faltantes. Fiber valida, escapa por contexto, renderiza y escribe en el candidato (no el agente).

## Qué se portó y cambió respecto a Gravity
Módulo de plantillas portado de `gravity/motor-validador` (zip, modo repo, límites 800 archivos / 16 MiB, zip-slip, binarios tal cual). Cambios: se añadieron `fuente` y los datos del proyecto; el nombre de plantilla se resuelve en `ORCHESTOR_PLANTILLAS_DIR` y rechaza `..` y separadores; la lectura del zip usa `flate2` (Rust puro) en lugar de FFI a libz, así que ya no depende de unix.

## Dependencias
Una sola directa nueva: `flate2 = "1.1"`. Transitivas añadidas al `Cargo.lock`: adler2, crc32fast, miniz_oxide, once_cell, simd-adler32, zlib-rs (todas Rust).

## Verificado (macOS, 2026-11-20)
`cargo test --offline` completo: 84 pasan, 1 ignorada, 0 fallos. `cargo clippy --all-targets -- -D warnings` limpio. Cubre: relleno directo sin invocar al redactor, hueco creativo que solo pide su clave, clave faltante/extra, largo, `{{` sobrante, escape de HTML, zip-slip, zip bomba, 800 archivos, binarios, nombre con `..`.

## No verificado
UI en Svelte (elegir plantilla y ver los huecos), Windows real, corrida real con agentes (no se gastó cuota), carga de plantillas desde Supabase (fase posterior, ver `mejoras-futuras.md`), `cargo fmt --check` de todo el crate (el reformateo masivo que hizo Codex se descartó para no ensuciar el diff).

## Nota de proceso
Codex no pudo commitear ni escribir este informe (sandbox); lo hizo el asistente. Codex reformateó 27 archivos ajenos con `cargo fmt`: se revirtieron, quedando solo los cambios de plantillas (copia del parche completo fuera del repo).
