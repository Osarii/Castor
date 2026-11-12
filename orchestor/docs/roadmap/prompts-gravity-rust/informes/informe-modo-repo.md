# Informe: modo repo

Se incorporó `modo: "repo"` con `campos_en`: solo esos archivos se decodifican y renderizan; los restantes se preservan como bytes opacos. Se añadieron escapes por contexto de comillas para código, el ejemplo `renderizar_plantilla`, documentación y pruebas focalizadas.

Verificaciones correctas:

- `cargo fmt --check -p fiber`
- `cargo clippy -p fiber --all-targets`
- `cargo test -p fiber templates::tests --lib` (10 pruebas)
- `cargo test -p fiber --test validar_plantilla` (16 pruebas)

`cargo test -p fiber` se ejecutó completo con el estado final durante 64.23 s, pero no quedó verde: 21 pruebas ajenas al cambio fallan porque el entorno restringido devuelve `Operation not permitted` a `sandbox-exec`, `/bin/ps` y listeners locales. Por ello este informe no termina en `LISTO`.
