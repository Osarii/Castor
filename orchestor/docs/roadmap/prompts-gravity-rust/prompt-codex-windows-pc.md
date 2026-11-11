My request for Codex: Sí: implementa la tarea «hacer que Fiber y la app Tauri de Weir compilen, pasen sus pruebas y se empaqueten en Windows nativo».

## My request for Codex

Sí: implementa la tarea. Decide tú si el usuario no está. Corres en la **PC Windows del usuario** (i5 11.ª gen, RTX 4060): aquí puedes compilar de verdad para `x86_64-pc-windows-msvc`, así que no dependas de compilación cruzada. Español neutro, sin modismos mexicanos. Commits locales con rutas explícitas; sin push ni merge.

### Punto de partida
Rama `codex/castor-remoto-windows` del repo `https://github.com/Osarii/Castor` (commit `3c6da71`, «Configurar Castor remoto en Weir y preparar verificación Windows»). **Ya está subida a origin.** Si no tienes el repo: `git clone https://github.com/Osarii/Castor.git`; si ya lo tienes: `git fetch origin codex/castor-remoto-windows`. Después crea tu worktree con `git worktree add <ruta-fuera-del-repo> -b claude/weir-windows origin/codex/castor-remoto-windows`. Crea la rama `claude/weir-windows` a partir de ella, en una ruta fuera de cualquier otro worktree (no anides worktrees). Código en `orchestor/` (workspace Cargo, `fiber/`, `desktop/src-tauri`, `desktop/ui` con Svelte 5 y Bun). Requisitos: Rust con target msvc, Visual Studio Build Tools (C++), WebView2, Bun, NSIS si falta; instálalos con `winget` o `scoop` si no están, y documenta lo que instales.

### Estado conocido
La revisión previa (informe `docs/roadmap/prompts-gravity-rust/informes/castor-remoto-windows.md`) encontró APIs Unix sin protección de plataforma en `fiber/src/`: `scope_audit.rs`, `live_projects.rs`, `live_runner.rs`, `worktrees.rs`, `safe_git.rs`, `execution_coordinator.rs`, `trusted_runner.rs`, y probables en `processes.rs`, `providers.rs`, `castor.rs`, `server.rs`, `config.rs`. También: señales Unix, rutas `/usr/bin`, scripts `.sh` (`bin/`). Existe `.github/workflows/windows-weir.yml` sin ejecutar.

### Tareas
1. Compila `cargo build --workspace` en Windows y corrige lo que falle. Prefiere `#[cfg(unix)]` / `#[cfg(windows)]` con una implementación real para Windows (no solo detener con error): permisos de archivos, terminación de procesos (`taskkill` o `windows-sys`/`std`), rutas de directorio de datos (`%APPDATA%` o equivalente en `default_data_dir`), búsqueda de ejecutables (`git`, agentes) por `PATH` en vez de `/usr/bin`, y separadores de ruta. Si una función no puede portarse, degrádala con un mensaje claro en español y regístralo en el informe.
2. Para los scripts `.sh` de `bin/` que el usuario final necesite (p. ej. `castor-con-pc.sh`), añade equivalentes `.ps1`.
3. Haz que pasen en Windows `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` y `cargo test --workspace`. Las pruebas que dependan de Unix se marcan con `#[cfg(unix)]` solo si no hay equivalente razonable, y se listan en el informe.
4. En `desktop/ui`: `bun install`, `bun test`, `bun run build` (entrada < 150 KB gzip; terminal y lienzo diferidos).
5. `cargo tauri build` en Windows (instalador NSIS). Instálalo, ábrelo y comprueba: arranque, Avanzado con las dos URL (Ollama y Castor) guardándose y persistiendo tras reiniciar, «Probar conexión», memoria en reposo razonable (< 120 MB de la app más su WebView; anota el valor).
6. Revisa y ajusta `.github/workflows/windows-weir.yml` para que coincida con lo que realmente funcionó localmente.
7. No toques el soporte móvil, ni `infra/oracle`, ni la lógica de cuentas (otra tarea en curso, rama de Castor).

### Entrega
Informe `docs/roadmap/prompts-gravity-rust/informes/weir-windows.md` con: qué se portó, qué se degradó, qué no se pudo verificar, resultados de cada comando y ruta del instalador. Log en `orchestor/logs/weir-windows.txt`. Última línea: `WEIR WINDOWS: TERMINADO` o `WEIR WINDOWS: INCOMPLETO`.
