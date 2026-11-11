# Token de Castor en Weir

## Implementado

- `castor_token` en `config.json`, con prioridad de `CASTOR_TOKEN`; la respuesta de configuración solo expone presencia y origen. `Debug` enmascara el secreto y Unix crea el archivo con modo 0600.
- La búsqueda de Fiber usa Bearer y etiqueta saneada; la consulta de salud sigue pública. La prueba de conexión consulta `/search` y distingue 401 de 403. Avanzado permite escribir, mostrar, probar y guardar el token.
- Guía de cuentas y rotación actualizada.

## Verificado

- `cargo check --workspace`: pasó.
- `cargo fmt --check`: pasó.
- `cargo clippy --workspace --all-targets -- -D warnings`: pasó.
- `cargo test --workspace`: 186 pruebas pasaron antes de agregar una prueba HTTP local. La prueba HTTP local nueva pasó por separado.
- `bun test`: 29 pruebas pasaron.
- `bun run build`: pasó. Entrada JS 49,78 KB gzip; terminal 83,99 KB y lienzo 61,70 KB en chunks separados.
- Binarios Go `servidor` y `castor-cuentas` compilados con `sqlite_fts5` sin modificar el checkout de Castor. Cuenta temporal creada.

## No verificado y límites

- La prueba de extremo a extremo con Castor no terminó: el servidor requiere una base de búsqueda SQLite que no existe en el checkout y detuvo el arranque (`unable to open database file`). No se verificó el registro de la etiqueta con `castor-cuentas registros`.
- No se midió la memoria en reposo de la aplicación Mac (< 80 MB).
- La etiqueta actual identifica el ciclo (`ciclo-N`), no el identificador estable de la misión. La prueba HTTP local comprobó Bearer y 401/403; falta inspeccionar `X-Weir-Prueba` contra un servidor local.

TOKEN CASTOR: INCOMPLETO
