# Auditoría: URL de Ollama hacia Castor

Rama `claude/weir-union` (commit de Codex `f0d64da`). Auditoría independiente, sin fiarse del informe de Codex.

## Verificaciones
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`: limpios.
- `cargo test --workspace`: 168 + 6 + 8 pruebas, 0 fallos.
- `bun test`: 28 pruebas OK. `bun run build`: entrada 49.7 KB gzip (< 150 KB); terminal (84 KB) y lienzo (62 KB) diferidos.
- Weir.app reconstruida y reiniciada: 49 MB en reposo (`footprint`, meta < 80 MB).
- Prueba del usuario en Avanzado con `http://100.69.82.115:11434`: «Disponible», 11.5 ms, v0.40.14.
- Sin secretos en `bin`, `infra`, `fiber/src`, `desktop/ui/src`.

## Contenido revisado
- `bin/castor-con-pc.sh` + `fiber/src/bin/castor-ollama-url.rs`: resuelven la URL con `resolver_ollama_url` (misma precedencia) y arrancan Castor con `CASTOR_OLLAMA`.
- `estado_servicios` advierte «Castor usa otro servidor de modelos» si la URL que reporta Castor difiere de la configurada; pruebas en Rust y UI.
- `infra/tailscale/LEEME.md`: ya no recomienda `0.0.0.0` sin cortafuegos (IP de Tailscale o regla a `100.64.0.0/10`).

## Reservas (no bloquean)
- Codex no escribió `informes/castor-ollama.md`.
- El código Go de Castor no está en el repo: no se verificó que `/health` devuelva `ollama.url`. La advertencia depende de eso; si Castor no lo devuelve, simplemente no se muestra.
- No se probó en vivo arrancar Castor con `castor-con-pc.sh`.

## Veredicto: APPROVED
