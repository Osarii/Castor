# Prompt para Codex: Castor en la PC, Weir en Windows

My request for Codex: Sí: implementa la tarea «que Weir (Tauri) use un Castor remoto configurable por Tailscale y que compile y se pruebe para Windows».

## My request for Codex

Sí: implementa la tarea. Si el usuario no está, decide tú y documenta la decisión. Trabaja en un worktree nuevo desde `main`, commits locales con rutas explícitas, sin push ni merge. Español neutro, sin modismos mexicanos. Mac Intel con MacPorts: nunca Homebrew.

### Contexto
- Arquitectura objetivo: Castor (Go) y Ollama corren en la PC del usuario (RTX 4060). Cada usuario instala Weir (Tauri 2 + Svelte 5) en su equipo, entra a la red Tailscale y la app habla con la PC. Nada se publica en internet. Oracle queda descartado.
- Hoy la URL de Castor solo se lee de variables de entorno (`CASTOR_URL` en `fiber/src/server.rs:105`, `ORCHESTOR_FIBER_CASTOR_URL` en `fiber/src/bin/fiber.rs:223` y `fiber/src/castor.rs:96`), con valor por defecto `http://127.0.0.1:8080` (`DEFAULT_CASTOR_URL` duplicado en `server.rs`, `backend.rs`, `castor.rs`). `backend.rs:876` tiene el mensaje fijo «Castor no responde en 127.0.0.1:8080».
- La URL de Ollama ya es configurable: `fiber/src/config.rs` (`resolver_ollama_url`, `config.json`, ajuste «Servidor de modelos (Ollama)» en Avanzado con «Probar conexión»).

### Tareas
1. **URL de Castor configurable**, con la misma precedencia y validación que la de Ollama: variable de entorno > `config.json` (`castor_url`) > valor por defecto. Un único `DEFAULT_CASTOR_URL`. Todos los puntos que hoy leen el entorno deben usar la función común.
2. **Ajuste en la UI** (Avanzado), junto al de Ollama: «Servidor de Castor», con «Probar conexión» y «Guardar», mostrando el origen (entorno / archivo / por defecto) como ya se hace con Ollama. El mensaje de `backend.rs:876` debe mostrar la URL realmente usada.
3. **Guía** `infra/tailscale/LEEME.md`: añade cómo exponer Castor en la PC solo en la IP de Tailscale (no `0.0.0.0` sin cortafuegos a `100.64.0.0/10`), cómo invitar a otra persona al tailnet, y los pasos del usuario final en Windows (instalar, poner las dos URL en Avanzado).
4. **Windows**: asegura que el crate `fiber` y `desktop/src-tauri` compilen para `x86_64-pc-windows-msvc` (rutas, `default_data_dir`, scripts). Si no puedes compilar en esta Mac, añade un flujo de GitHub Actions (`windows-latest`, `cargo tauri build`) que produzca el instalador, y revisa a mano el código dependiente de plataforma (rutas con `/`, `HOME`, señales, `bin/*.sh`). Deja una lista de lo que el usuario debe probar en su amigo con Windows.
5. **Pruebas**: lectura y precedencia de `castor_url`, validación de URL inválida, mensaje de error con la URL usada, prueba de UI del nuevo ajuste.
6. **No toques** el soporte móvil (iPhone queda para después) ni `infra/oracle` (solo márcalo como descartado en su LEEME).

### Verificación (obligatoria)
`cargo fmt --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; en `desktop/ui` con PATH `$HOME/.bun/bin:$HOME/.cargo/bin:/opt/local/bin`: `bun test` y `bun run build` (entrada < 150 KB gzip, terminal y lienzo diferidos); reconstruir con `cargo tauri build --bundles app` y medir memoria en reposo con `footprint` (< 80 MB).

### Entrega
Informe `informes/castor-remoto-windows.md` en `docs/roadmap/prompts-gravity-rust/` que termine con `CASTOR REMOTO: TERMINADO` o `INCOMPLETO`, con lo no verificado (sobre todo Windows) dicho claramente. Log en `logs/castor-remoto-windows.txt`.
