My request for Codex: Sí: implementa la tarea descrita abajo en la rama unida de Weir (A + B) y deja el informe `orchestor/docs/roadmap/prompts-gravity-rust/informes/correccion-union.md`.

## My request for Codex

Sí: implementa la tarea. Trabaja en `/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor` (Mac Intel, MacPorts, nunca Homebrew; PATH `$HOME/.bun/bin:$HOME/.cargo/bin:/opt/local/bin`). Si el usuario no está, decide tú mismo y deja registrado lo que decidiste en el informe. No hagas push ni merge a `main`.

Contexto: la rama `claude/weir-oracle` agregó el servidor web `fiber/src/server.rs` con autenticación y `desktop/ui/src/lib/api.js`; la rama `claude/rust-weir-cccfcd` trae la UI de lienzo infinito. Ya están unidas en la rama actual. La UI web hoy no tiene forma de iniciar sesión.

Tareas:
1. UI: agrega una pantalla mínima de acceso (sin temática de espacio, sin React, estilo del resto de Weir, español neutro) que aparezca solo en modo web cuando una llamada devuelva 401. Pide el token, hace `POST /api/login`, y recarga. No debe cargarse en la entrada si pesa: mantén la entrada < 150 KB gzip. En Tauri nunca aparece.
2. UI web: en modo web, refresca el lienzo con sondeo cada ~5 s mientras la ventana esté visible (en Tauri se mantiene `listen`).
3. Servidor: quita el token por `?token=` (solo `Authorization: Bearer` y cookie `weir_auth` con `HttpOnly; SameSite=Strict`, y `Secure` si hay `X-Forwarded-Proto: https`); compara tokens en tiempo constante; limita `/api/login` a unos 5 intentos por minuto por origen; no imprimas el token autogenerado en el journal (escríbelo en `/var/lib/weir/token-inicial` con permiso 600 y dilo en el LEEME).
4. Servidor: documenta en LEEME.md y en un comentario que `Cf-Access-Authenticated-User-Email` solo es fiable con el servidor en loopback detrás de cloudflared; si `WEIR_LISTEN` no es loopback y hay `WEIR_ALLOWED_EMAILS`, rechaza el arranque o exige validar `Cf-Access-Jwt-Assertion`.
5. `infra/oracle/desplegar.sh`: cambia `chmod -R 755 /opt/weir` por permisos 755 en directorios y 644 en archivos, y 755 solo en los binarios.
6. Agrega pruebas para cada punto (401 sin token, login correcto e incorrecto, límite de intentos, `?token=` ya no sirve, cookie).

Verificación obligatoria antes de cerrar: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, y en `desktop/ui` `bun test` y `bun run build` (entrada < 150 KB gzip, sin chunks diferidos en la entrada). Reconstruye Weir.app, reinícala y mide la memoria en reposo (meta < 80 MB con `footprint`). Haz un commit local solo con tus archivos (rutas explícitas). Termina el informe con `CORRECCIÓN: TERMINADA` o `CORRECCIÓN: INCOMPLETA`.
