# Corrección de la unión Weir

## Cambios

- La SPA web muestra un acceso mínimo en español al recibir 401, envía el token a `POST /api/login` y recarga. Tauri no muestra esta pantalla. El componente se carga de forma diferida.
- El lienzo web consulta datos cada cinco segundos mientras la ventana está visible. Tauri conserva `listen`.
- El servidor acepta Bearer y la cookie `weir_auth`; retiré la autenticación por `?token=` y la antigua página HTML de acceso. La cookie usa `HttpOnly; SameSite=Strict` y `Secure` si el proxy indica HTTPS. La comparación recorre la longitud del token esperado. El login limita a cinco intentos por minuto por dirección remota.
- El token generado por el servidor se guarda en `/var/lib/weir/token-inicial` con modo 600, sin escribir su valor en el journal. `WEIR_ALLOWED_EMAILS` exige una dirección de escucha loopback.
- El despliegue deja directorios de `/opt/weir` en 755, archivos en 644 y binarios en 755; deja de imprimir el token que genera en `/etc/weir/env`.

## Decisiones

Al no haber intervención del usuario, elegí una pantalla sencilla alineada con los colores neutros de Weir, usé la dirección remota como origen del límite de intentos y mantuve la generación habitual del token del script de despliegue en `/etc/weir/env`. La ruta `/var/lib/weir/token-inicial` corresponde a la generación propia del servidor cuando no se configura `WEIR_AUTH_TOKEN`.

## Verificación

- `cargo fmt --check`: correcto.
- `cargo clippy --workspace --all-targets -- -D warnings`: correcto.
- `cargo test --workspace`: 174 pruebas aprobadas en la pasada final.
- `bun test`: 26 pruebas aprobadas.
- `bun run build`: correcto. Entrada JS: 49,67 KB gzip, sin chunks diferidos precargados en la entrada; acceso: 0,76 KB gzip en chunk separado.
- `cargo tauri build --bundles app`: correcto; Weir.app de 13,96 MiB. Reiniciada con `open -n`.
- `footprint` en reposo: proceso principal 39 MB y WebContent 19 MB; total 58 MB (< 80 MB).

CORRECCIÓN: TERMINADA
