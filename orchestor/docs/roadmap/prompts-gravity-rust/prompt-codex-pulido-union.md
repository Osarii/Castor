My request for Codex: Sí: implementa la tarea descrita abajo en el worktree de la rama `claude/weir-union` de Weir y deja el informe `orchestor/docs/roadmap/prompts-gravity-rust/informes/pulido-union.md`.

## My request for Codex

Sí: implementa la tarea. Trabaja en `/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.claude/worktrees/weir-union` (Mac Intel, MacPorts, nunca Homebrew; PATH `$HOME/.bun/bin:$HOME/.cargo/bin:/opt/local/bin`). Si el usuario no está, decide tú mismo y registra lo decidido en el informe. No hagas push ni merge a `main`. Español neutro (el usuario es de Costa Rica): sin voseo ni modismos mexicanos.

Contexto: la rama ya tiene la UI de lienzo (Svelte 5, sin React, sin texto visible de espacio) y el servidor web `fiber/src/server.rs` con login. Quedan pulidos pequeños.

Tareas:
1. `fiber/src/server.rs`: el límite de intentos de `/api/login` usa la dirección remota; detrás de cloudflared todos comparten origen. Cuando el servidor escucha en loopback, toma el origen de `Cf-Connecting-Ip` (o, si falta, el primer valor de `X-Forwarded-For`); si no es loopback, ignora esos encabezados. Agrega pruebas para ambos casos.
2. UI: cambia el texto con voseo «Entrá con el botón Abrir detalle» (y cualquier otro voseo o modismo que encuentres en `desktop/ui/src` y en `infra/oracle/LEEME.md`) a español neutro.
3. UI: comprueba con el servidor de desarrollo (`bunx vite --port 5199 --host 127.0.0.1`, abre `/?ejemplo`, ciérralo al terminar) que el botón «Abrir detalle de <agente>» abre de verdad la vista de detalle del agente; si no lo hace, arréglalo con una prueba. Revisa también en una ventana de al menos 1280×800 si los cuadros blancos sobre los cables del flujo son marcadores de paso o un fallo de estilo; si es un fallo, corrígelo.
4. Repo: agrega `.serena/` a `.gitignore`; haz commit de `orchestor/docs/roadmap/prompts-gravity-rust/informes/ui-universo.md`, `informes/ui/*` y de este prompt (si faltan en la rama).

Verificación obligatoria antes de cerrar: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, y en `orchestor/desktop/ui` `bun test` y `bun run build` (entrada < 150 KB gzip, terminal y lienzo como chunks diferidos). Commits locales con rutas explícitas. Termina el informe con `PULIDO: TERMINADO` o `PULIDO: INCOMPLETO`.
