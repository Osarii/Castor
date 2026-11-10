My request for Codex: Sí: implementa la tarea «desplegar Weir en un VPS gratuito (Oracle Cloud) con la UI web, Fiber y Castor en el servidor y Ollama en la PC del usuario». Es autónoma: si el usuario no está, decidí vos la opción más simple y segura, no preguntes, y documentá cada decisión.

## My request for Codex

Sí: implementa la tarea «desplegar Weir como servicio web».

### Objetivo
El usuario quiere abrir Weir desde su Mac **solo con el navegador** (como Discord): todo el backend corre en un servidor gratuito, no en su Mac. Solo lo usará él el día de una presentación. Debe ser **gratis y seguro**. La GPU (Ollama) queda en su PC de casa (RTX 4060 8 GB), alcanzada desde el servidor por una red privada (Tailscale), sin exponer Ollama a internet.

### Arquitectura objetivo
- **VPS Oracle Cloud Always Free (ARM, Ubuntu, aarch64):** Fiber (Rust), Castor (Go), y un servidor HTTP que sirva la UI Svelte compilada (`desktop/ui/dist`) y exponga la API.
- **Login delante de todo:** nada de ejecutar agentes sin autenticación. Opción por defecto: Cloudflare Tunnel + Cloudflare Access (código por correo, gratis); si no se puede automatizar, autenticación propia sencilla en el servidor (un token largo o usuario/clave con hash) y HTTPS vía el túnel. Nunca dejes puertos de la API abiertos sin autenticación.
- **Ollama remoto:** la URL de Ollama se toma de la variable de entorno `OLLAMA_URL` (ej. `http://100.x.y.z:11434`, IP Tailscale de la PC). Sin valor por defecto inseguro.

### Qué investigar primero (lee poco, acotado)
- `fiber/` (motor, `tiny_http` ya está como dependencia), `desktop/src-tauri/src/backend.rs` y `real_backend.rs` (hoy la UI habla con el backend por comandos Tauri `invoke`), `desktop/ui/src` (cómo la UI llama al backend), y la carpeta de Castor (Go; ubícala con `ls`/`git ls-files`).
- `docs/roadmap/Fiber - motor de orquestacion.md` y los informes en `docs/roadmap/prompts-gravity-rust/informes/` (los de visual-fase1..4 y auditoría si existe).

### Qué implementar
1. **Capa HTTP equivalente a los comandos Tauri:** un binario nuevo (p. ej. `fiber/src/bin/weir-server.rs` o un crate `weir-server`) que exponga por HTTP/WebSocket los mismos comandos que la UI usa vía `invoke`, reutilizando la lógica de `backend.rs` en lugar de duplicarla (extraé a un módulo compartido si hace falta, sin romper la app Tauri ni sus pruebas).
2. **Adaptador en la UI:** una capa fina (`src/lib/api.js` o similar) que use `invoke` si corre dentro de Tauri y `fetch`/WebSocket si corre en el navegador, con la misma interfaz. Sin React. No cambies el diseño visual ni textos.
3. **Autenticación** en el servidor (ver arriba), con pruebas: sin credencial, respuesta 401 y ningún agente se ejecuta.
4. **Terminal de solo lectura** se mantiene así en la versión web.
5. **Empaquetado para Linux ARM64:** script `infra/oracle/build.sh` (compilación cruzada o compilación en el propio VPS; documentá cuál) para Fiber, el servidor y Castor, y `infra/oracle/desplegar.sh` que copie binarios y `dist/`.
6. **Servicios systemd** (`infra/oracle/*.service`) con reinicio automático y arranque al boot; variables en `/etc/weir/env` (nunca claves en el repo).
7. **Guía `infra/oracle/LEEME.md`** (en español neutro, sin modismos mexicanos), paso a paso para el usuario: crear la cuenta Always Free, la VM ARM, abrir solo lo necesario, instalar Tailscale en el VPS y en la PC, apuntar `OLLAMA_URL`, configurar Cloudflare Tunnel y Access, desplegar, y **lista de verificación del día anterior a la presentación** (probar desde fuera de su red). Incluye cómo configurar en su PC que Ollama escuche solo en la interfaz Tailscale (`OLLAMA_HOST`).
8. **Espacio de trabajo en el servidor:** documentá y configurá dónde viven los proyectos y worktrees de los agentes en el VPS (directorio propio, permisos, sin acceso al resto del sistema).

### Reglas
- No pidas ni escribas contraseñas, claves ni tokens reales; usá archivos de ejemplo (`env.example`) con marcadores. No intentes crear cuentas ni desplegar de verdad: dejá todo listo y probado localmente (servidor corriendo en `127.0.0.1` con un Ollama falso o el real si está).
- No toques `server/`, `src/` (Node viejo). No hagas push ni merge. Commits locales con rutas explícitas, solo de tus archivos; no incluyas cambios ajenos que ya estaban en el worktree.
- Un cambio a la vez, con pruebas: `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`, y en `desktop/ui` (PATH `$HOME/.bun/bin:$HOME/.cargo/bin:/opt/local/bin`) `bun test` y `bun run build`. Nada debe romperse en la app de escritorio.
- Probá en local: levantá el servidor, abrí la UI web en un navegador, comprobá login, una misión de ejemplo y que sin login no ejecuta nada. Dejá capturas en `docs/roadmap/prompts-gravity-rust/informes/ui/` si sirven.

### Entregable
Informe `docs/roadmap/prompts-gravity-rust/informes/desplegar-oracle.md` con: qué se hizo, decisiones tomadas, qué prueba local se hizo, qué falta que haga el usuario a mano, riesgos. Termina el informe con la línea `DESPLIEGUE: TERMINADO` o `DESPLIEGUE: INCOMPLETO`.
