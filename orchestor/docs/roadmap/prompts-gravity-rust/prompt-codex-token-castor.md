My request for Codex: Sí: implementa la tarea «que Fiber y la UI de Weir envíen el token de usuario a Castor y registren quién hace cada prueba».

## My request for Codex

Sí: implementa la tarea. Decide tú si el usuario no está. Español neutro, sin modismos mexicanos. Mac Intel con MacPorts (nunca Homebrew) o Windows con la misma base; no dependas de la plataforma. Commits locales con rutas explícitas; sin push ni merge.

### Punto de partida
Crea un worktree propio (fuera de cualquier otro worktree, sin anidar) con la rama `claude/weir-token` a partir de `origin/codex/castor-remoto-windows` (repo `https://github.com/Osarii/Castor`; `git fetch origin codex/castor-remoto-windows`). Ya trae `castor_url` configurable (`fiber/src/config.rs`, `resolver_castor_url`) y el ajuste «Servidor de Castor» en Avanzado.

### Contexto
Castor (Go, rama `claude/castor-cuentas`) ahora exige `Authorization: Bearer <token>` en todo salvo `/health` (`CASTOR_AUTH=on` por defecto), responde 401 (token ausente o inválido) o 403 (usuario revocado) y registra cada petición por usuario. Acepta además el header opcional `X-Weir-Prueba: <etiqueta>` que se guarda con el registro. Fiber es el único que llama a Castor.

### Tareas
1. **Token en la configuración**: `castor_token` en `config.json` con precedencia `CASTOR_TOKEN` (entorno) > archivo. Nunca se imprime ni se registra en logs; en la UI se muestra enmascarado. El archivo de config debe crearse con permisos restringidos donde la plataforma lo permita.
2. **Envío**: todas las peticiones de Fiber a Castor (`castor.rs`, `backend.rs`, `real_backend.rs`, `server.rs`) añaden `Authorization: Bearer` cuando hay token. `/health` se consulta sin token y luego, si Castor responde 401 en una ruta protegida, la UI muestra un estado claro: «Castor pide cuenta: ponga su token en Avanzado» (401) o «Su cuenta fue revocada» (403), en vez de «Castor no responde».
3. **Etiqueta de prueba**: Fiber envía `X-Weir-Prueba` con el id de la misión o la prueba en curso (si existe), saneado (solo `[A-Za-z0-9._-]`, máx. 64).
4. **UI (Avanzado)**: campo «Token de Castor» (tipo contraseña, con «Mostrar/Ocultar»), «Probar conexión» que verifique el token contra una ruta protegida y diga si es válido, y «Guardar». Mostrar el origen (entorno / archivo). Sin guardar el token en `localStorage` ni en el bundle.
5. **Guía** `infra/tailscale/LEEME.md`: cómo obtener el token (`castor-cuentas crear <nombre>` en la PC del dueño), dónde ponerlo, qué significan 401/403 y cómo rotarlo.
6. **Pruebas**: precedencia y enmascarado del token, que no aparezca en errores ni en `Debug`, envío del header (servidor de prueba local), manejo de 401/403, saneado de la etiqueta, prueba de UI. Verifica `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `bun test` y `bun run build` (entrada < 150 KB gzip, terminal y lienzo diferidos), y mide la memoria en reposo (< 80 MB en Mac).
7. **Prueba de extremo a extremo** local: levanta el Castor Go de la rama `claude/castor-cuentas` (`buscador/`, `go build -tags sqlite_fts5`) en loopback, crea una cuenta con `castor-cuentas`, comprueba con Fiber que sin token da el estado «pide cuenta», con token funciona, y que `castor-cuentas registros` muestra la prueba con su etiqueta. Si no puedes hacerlo, dilo en el informe.

### Entrega
Informe `docs/roadmap/prompts-gravity-rust/informes/token-castor.md` con lo verificado y lo no verificado, y la última línea `TOKEN CASTOR: TERMINADO` o `INCOMPLETO`. Log en `orchestor/logs/token-castor.txt`.
