# Informe: modo repo

Se incorporó `modo: "repo"` con `campos_en`: solo esos archivos se decodifican y renderizan; los restantes se preservan como bytes opacos. Se añadieron escapes por contexto de comillas para código, el ejemplo `renderizar_plantilla`, documentación y pruebas focalizadas.

Verificaciones correctas:

- `cargo fmt --check -p fiber`
- `cargo clippy -p fiber --all-targets`
- `cargo test -p fiber templates::tests --lib` (10 pruebas)
- `cargo test -p fiber --test validar_plantilla` (16 pruebas)

`cargo test -p fiber` se ejecutó completo con el estado final durante 64.23 s, pero no quedó verde: 21 pruebas ajenas al cambio fallan porque el entorno restringido devuelve `Operation not permitted` a `sandbox-exec`, `/bin/ps` y listeners locales. Por ello este informe no termina en `LISTO`.

Actualización: se añadieron `{{@abre}}` y `{{@cierra}}` para emitir llaves literales en archivos de `campos_en`, sin volver a interpretar la salida ni los valores de campos. El validador acepta esos marcadores reservados y en modo repo aplica 800 archivos y 16 MiB para ZIP y contenido descomprimido.

Verificaciones de esta actualización:

- `cargo fmt --check -p fiber` — correcto.
- `cargo clippy -p fiber --all-targets` — correcto.
- `cargo test -p fiber templates::tests` — 11 correctas.
- `cargo test -p fiber --test validar_plantilla` — 17 correctas.
- `cargo test -p fiber` — ejecutado completo en segundo plano durante 64.02 s: 172 correctas y 21 fallidas. Las fallas corresponden al entorno restringido: `sandbox-exec`, `/bin/ps` y listeners locales devuelven `Operation not permitted`.
