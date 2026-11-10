# Auditoría de ramas: UI visual (A) y despliegue Oracle (B)

Fecha: 2026-11-10. Auditor: Claude (sin fiarme de los informes). Nada de código editado, sin merge ni push.

## Veredictos

| Rama | Veredicto |
|---|---|
| A `claude/rust-weir-cccfcd` (HEAD 807ff86) | **APPROVED** (con 3 notas menores) |
| B `claude/weir-oracle` (8d4f2b6) | **CORRECTION NEEDED** (una falla de uso real: no hay pantalla de acceso; más 4 endurecimientos) |

## Rama A: UI visual

Verificado por mí:
- `cargo fmt --check` ok; `cargo clippy --workspace --all-targets -- -D warnings` ok; `cargo test --workspace` ok (145 + 6 + 11 + 7 pruebas, 0 fallas).
- `bun test` 20/20; `bun run build` ok.
- Entrada: `index-*.js` 48.1 KB gzip + CSS 9.9 KB = ~58 KB (< 150 KB). Terminal (84 KB gzip), UniverseCanvas y MissionControl son chunks diferidos, no están en la entrada.
- Weir.app (build de 16:50) incrusta el mismo `index-BOtaBHu3.js` que el `dist`. Sin React en package.json ni bun.lock.
- Reinicié Weir.app (`pkill` + `open -n`). Memoria en reposo, medida con `footprint` a los ~45 s: **52 MB (proceso) + 29 MB (WebContent) = 82 MB**. Con RSS: 50 + 54 MB. Codex dijo ~73 MB; yo medí 82 MB (con `cargo test` corriendo al lado). Meta «< ~80»: rozando el límite.
- A la vista: pantalla «Lienzo», sin ningún texto de espacio/planetas/galaxias (solo los identificadores internos del código y el icono Orbit, que no son visibles). Muestra «Tus proyectos aparecerán aquí» porque Fiber no tiene proyectos registrados.

Notas (no bloquean):
1. La memoria queda en 82 MB, no 73. Aceptable si la meta es «aproximada»; si no, bajar WebContent (cargar menos fuentes/CSS).
2. No pude ver el lienzo con datos ni abrir la terminal de solo lectura con un clic, porque no hay proyectos en este Fiber. Las pruebas unitarias cubren el adaptador, pero falta una captura con datos de ejemplo. Pedirle al usuario que registre un proyecto y lo mire.
3. Siguen sin commit 7 archivos de informe (`informes/ui-universo.md`, `informes/ui/*`): son evidencias, no código; hacer commit para que no se pierdan. `.serena/` no va al repo (agregar a `.gitignore`).
4. Informe de Codex citó el commit `1f6baaf`; la rama tiene `807ff86` (mismo mensaje, otro hash por reescritura). El contenido es el mismo.

## Rama B: despliegue Oracle

Verificado por mí:
- `cargo fmt --check`, `clippy -D warnings` y `cargo test --workspace` ok (160 + 6 + 7 pruebas; incluye pruebas del servidor para 401).
- La app Tauri sigue compilando: `desktop/src-tauri/src/backend.rs` quedó como `pub use fiber::backend::*;` y está en el workspace, y sus pruebas pasan.
- En vivo: `weir-server` sin credencial devuelve **401** en `/api/estado_servicios` y `/api/listar_proyectos` (no ejecuta nada); `/api/health` 200; un encabezado `Cf-Access-Authenticated-User-Email` sin lista configurada también da 401. Escucha solo en `127.0.0.1` (por defecto `127.0.0.1:3000`). Sin `WEIR_AUTH_TOKEN` genera un token aleatorio (no queda abierto).
- Sin claves ni secretos: solo ejemplos de prueba en tests y `env.example` con marcadores. `systemd`: usuario `weir`, `NoNewPrivileges`, `ProtectSystem=strict`, `PrivateTmp`.
- LEEME.md (284 líneas): español neutro, sin modismos mexicanos, pasos claros para Oracle, `ufw` (solo SSH + tailscale0), Tailscale, Ollama escuchando solo en la IP de Tailscale, `OLLAMA_URL`, Cloudflare Tunnel y Access, compilación y lista de verificación.

Fallas:
1. **Alta, de uso real:** la UI web no tiene pantalla para introducir el token (no hay «login» en `ui/src`). El servidor tiene `/api/login` y cookie `weir_auth`, pero el navegador no los usa. Con Cloudflare Access funciona por el encabezado; sin él, todo da 401.
2. Media: el encabezado `Cf-Access-Authenticated-User-Email` se confía sin validar el JWT `Cf-Access-Jwt-Assertion`. Solo es seguro mientras el servidor escuche en loopback detrás de cloudflared; si alguien cambia `WEIR_LISTEN` a `0.0.0.0` cualquiera lo falsifica. Documentarlo o validar el JWT.
3. Media-baja: el token se acepta por `?token=` (queda en registros y el historial) y se compara con `==` (no en tiempo constante); el token autogenerado se imprime en el journal. No hay límite de intentos en `/api/login`.
4. Baja: `desplegar.sh` hace `chmod -R 755 /opt/weir`; en la UI web `Universe.svelte` solo se actualiza con eventos de Tauri (`listen`), así que en web no hay refresco en vivo (hace falta sondeo).

## Plan de unión (no ejecutado)

`git merge-tree` de A con B da **un árbol limpio, sin conflictos textuales**: A no tocó `src-tauri/src/backend.rs` ni `real_backend.rs`, y B no tocó la UI nueva. Los riesgos son semánticos:
- A importa `tauri-client.js` (`adapter.js`, `Universe.svelte`, `MissionControl.svelte`); B lo convirtió en `export * from './api.js'`. Eso es compatible: A quedaría usando el adaptador web/Tauri sin cambios.
- `Universe.svelte` usa `listen` de `@tauri-apps/api/event` (ya protegido con `__TAURI_INTERNALS__`); en web falta sondeo.
- Orden recomendado: (1) merge de B en A en una rama nueva `claude/weir-union` (o A → B), no sobre `main`; (2) correr `cargo test --workspace`, `bun test`, `bun run build` y comprobar el límite de 150 KB; (3) aplicar el prompt de corrección de abajo sobre la rama unida; (4) reconstruir Weir.app y medir memoria; (5) con aprobación del usuario, merge a `main`. Nada de push sin su visto bueno.

## Prompt de corrección (para ejecutar sobre la rama unida)

My request for Codex: Sí: implementa la tarea descrita abajo en la rama unida de Weir (A + B) y deja el informe `informes/correccion-union.md`.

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
