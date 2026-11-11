My request for Codex: Sí: implementa la tarea «Weir.app en la Mac usa el Ollama de la PC de casa por Tailscale, con la URL configurable desde la propia app» y deja el informe `orchestor/docs/roadmap/prompts-gravity-rust/informes/ollama-remoto.md`.

## My request for Codex

Sí: implementa la tarea. Es autónoma: si el usuario no está, decide tú y registra lo decidido en el informe. Trabaja en `/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.claude/worktrees/weir-union` (rama `claude/weir-union`; Mac Intel, MacPorts, nunca Homebrew; PATH `$HOME/.bun/bin:$HOME/.cargo/bin:/opt/local/bin`). Español neutro (el usuario es de Costa Rica). No hagas push ni merge. Commits locales con rutas explícitas.

Objetivo: el usuario abre Weir.app (Tauri) en su Mac y todo funciona usando el Ollama que corre en su PC de casa, alcanzada por Tailscale (IP `100.x.y.z`, puerto 11434). Hoy la URL de Ollama solo se lee de las variables `OLLAMA_URL`/`CASTOR_OLLAMA`, y una app abierta desde el Finder no hereda variables de entorno, así que no se puede configurar.

Tareas:
1. Averigua cómo se arranca Castor desde la app/Fiber y de dónde saca su URL de Ollama (`CASTOR_OLLAMA`, `consultar_salud_castor`, `fiber/src/real_backend.rs`, `infra/oracle/env.example`). Descríbelo en el informe.
2. Archivo de configuración de usuario (JSON) en el directorio de datos de la app o `~/.config/weir/config.json`, con al menos `ollama_url`. Precedencia: variable de entorno > archivo > valor por defecto. Fiber y, si lo arranca Fiber, Castor deben usarlo. Valida la URL (solo `http(s)`, sin credenciales dentro), y no guardes secretos en claro.
3. UI (Svelte 5, sin React, sin ningún texto de espacio/planetas, español neutro): en la sección «Avanzado», un campo «Servidor de modelos (Ollama)» con botón «Probar conexión» que muestre disponible/no disponible y la latencia, y «Guardar». Nuevo comando Tauri y, si corresponde, su equivalente en `api.js`/servidor web con autenticación. Mantén la entrada < 150 KB gzip, con carga diferida para lo pesado.
4. El estado de servicios ya muestra Ollama (`estado_servicios`); asegúrate de que refleje la URL configurada y de que, si la PC no responde, muestre un mensaje claro y no se cuelgue (tiempo de espera corto).
5. Pruebas unitarias para la precedencia, la validación de la URL y el comando; no dependas de una PC real.
6. Guía corta `orchestor/infra/tailscale/LEEME.md` (español neutro): instalar Tailscale en la Mac y la PC, poner la IP en el campo, probar con `curl http://100.x.y.z:11434/api/version`, y qué hacer si falla.

Verificación obligatoria antes de cerrar: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, y en `orchestor/desktop/ui` `bun test` y `bun run build`. Reconstruye Weir.app (`cargo tauri build --bundles app`), reinícala y mide la memoria en reposo con `footprint` (meta < 80 MB). Termina el informe con `OLLAMA REMOTO: TERMINADO` o `OLLAMA REMOTO: INCOMPLETO`.
