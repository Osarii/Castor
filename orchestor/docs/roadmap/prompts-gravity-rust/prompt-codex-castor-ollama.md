My request for Codex: Sí: implementa la tarea «que la URL de Ollama configurada en Weir llegue también a Castor, y corregir la guía de Tailscale».

## My request for Codex

Sí: implementa la tarea. Decide tú si el usuario no está. Rama `claude/weir-union` (worktree `.claude/worktrees/weir-union`), sin push ni merge; commits locales con rutas explícitas; español neutro.
1. Añade `bin/castor-con-pc.sh` (o equivalente) que lea la URL de `config.json` (misma precedencia y validación que `fiber::config`) y arranque Castor con `CASTOR_OLLAMA=<url>`; si Castor ya corre con otra URL, que el estado de servicios lo advierta en la UI («Castor usa otro servidor de modelos»).
2. Corrige `infra/tailscale/LEEME.md` para escuchar solo en la IP de Tailscale (o `0.0.0.0` con regla de cortafuegos a `100.64.0.0/10`).
3. Pruebas para la lectura de la URL y la advertencia. Verifica `cargo fmt --check`, `clippy -D warnings`, `cargo test --workspace`, `bun test`, `bun run build` (entrada < 150 KB gzip). Informe `informes/castor-ollama.md` que termine con `CASTOR OLLAMA: TERMINADO` o `INCOMPLETO`.
