# Informe: lógica de pruebas y auditoría

## Cambios

- Detección automática, sin ejecutar comandos, con prioridad documentada en código: Bun (script `test`), pytest (configuración o `conftest.py`), unittest (carpeta `tests/`, usando `-t .` cuando existe `tests/__init__.py`), Cargo, Make y Go. Los comandos detectados usan `python3 -m pytest -q`, `python3 -m unittest ...`, `bun run test` con lockfile Bun, `npm test` sin él, `cargo test`, `make test` y `go test ./...`.
- Si no hay detección, `test_command` permanece vacío y la UI muestra un aviso y permite editar el campo. Se elimina el comando de relleno implícito de esta ruta.
- El diff de auditoría incluye untracked dentro del alcance autorizado, reutilizando el índice temporal y los límites de `evidence::diff_fase`; el índice del usuario no se modifica.
- El prompt reserva REPAIR/BLOCK para fallas relevantes. Hallazgos aceptan severidad opcional y una respuesta REPAIR con hallazgos exclusivamente `low` se normaliza a PASS, manteniendo el contrato del veredicto.

## Decisiones

- Bun ejecuta el script declarado mediante `bun run test`; `bun test` podría ignorar un script `test` personalizado y no corresponder al proyecto.
- Unittest sin `tests/__init__.py` usa `discover -s tests` sin `-t .` para evitar exigir que `tests` sea paquete.
- El diff mostrado al auditor se limita a las rutas autorizadas para no revelar contenido ajeno a la misión.
- La compatibilidad conserva `severity` como campo opcional para respuestas previas del auditor.

## Validación

`CARGO_TARGET_DIR=/tmp/castor-pruebas-auditor-target cargo test --manifest-path prototipo/fiber-rs/Cargo.toml`: 253 pasaron, 2 ignoradas. `cargo test` de `src-tauri`: 47 pasaron. Clippy de ambos paquetes terminó sin errores de lint en el código cambiado; Fiber conserva 3 avisos preexistentes en `isolation/macos.rs` (2) y `autonomia.rs` (1). `bun run lineas` y `git diff --check` pasaron. `bun test` ejecutó 155 pruebas, 133 pasaron y 22 fallaron por dependencias ausentes (`vite`, Tauri JS y Supabase). `bun run check` no pudo resolver `vite`, el plugin Svelte y `@tsconfig/svelte`; `bun run lineas` volvió a pasar.

No se inició la app, agentes reales ni misiones, y no se modificó el índice Git del usuario. No se instalaron dependencias.
