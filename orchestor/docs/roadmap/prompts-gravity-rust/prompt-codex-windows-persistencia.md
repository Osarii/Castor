My request for Codex: Sí: implementa la tarea «diagnosticar y corregir que las URL (Ollama y Castor) no persistan en Weir para Windows, y cerrar la verificación de Windows».

## My request for Codex

Sí: implementa la tarea. Decide tú si el usuario no está. Corres en la **PC Windows** del usuario. Español neutro, sin modismos mexicanos. Commits locales con rutas explícitas; sin push ni merge.

### Punto de partida
Rama `claude/weir-windows` del repo `https://github.com/Osarii/Castor` (la subiste tú). Haz `git fetch origin claude/weir-windows` y usa tu worktree existente de esa rama; no anides worktrees.

### Problema
En tu informe `weir-windows.md` (sección «Pendiente de verificación») dices que en la app instalada «Probar conexión» respondió para Ollama, pero al reinspeccionar la interfaz Ollama aparecía vacío y no existía `config.json` en `%APPDATA%\Weir`. Hay que saber si es un fallo real o un artefacto de la prueba (por ejemplo, no se pulsó «Guardar», la app escribe en otra ruta, o la lectura usa otro directorio).

### Tareas
1. **Diagnostica primero, sin tocar código.** Reproduce con la app instalada: escribe ambas URL, pulsa **Guardar** (no solo «Probar conexión»), cierra del todo y reabre. Comprueba dónde se escribe realmente el archivo (`default_data_dir` en `fiber/src/real_backend.rs`: `WEIR_DATA_DIR`, `%APPDATA%\Weir`, y el respaldo `.data`; revisa también la ruta que usa el comando Tauri de guardado en `desktop/src-tauri/src/lib.rs` y la que lee `fiber/src/config.rs`). Mira si los procesos de la UI y del host usan el mismo directorio, permisos, rutas con `\`, escritura atómica (renombrar sobre un archivo existente falla distinto en Windows) y errores tragados. Anota la causa concreta.
2. **Corrige** la causa. Asegura una única función para la ruta de datos, escritura atómica compatible con Windows (archivo temporal en el mismo directorio y reemplazo seguro), creación del directorio si falta, y errores visibles en la UI en vez de silenciosos.
3. **Pruebas** que fallen antes y pasen después: guardar y releer `config.json` con ambas URL en un directorio temporal (en Windows y Unix), reemplazo de archivo existente, directorio inexistente. Verifica `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `bun test`, `bun run build`.
4. **Verificación en la app instalada** (reconstruye el instalador NSIS): persistencia tras reiniciar de ambas URL; «Probar conexión» de Ollama (`http://100.69.82.115:11434`); si es posible, arranca Castor y prueba el suyo. Cuenta lo que no puedas verificar.
5. **Memoria**: mide el reposo así, y reporta las dos cifras con el método: (a) conjunto de trabajo privado sumado de `weir-desktop.exe` y todos los `msedgewebview2.exe` (como muestra el Administrador de tareas), y (b) memoria comprometida. Aclara por qué tu informe anterior dio 436.5 MB cuando el Administrador mostraba ~105 MB en total. La meta ahora es **< 300 MB sumando todos los procesos**; no recortes efectos ni diseño visual.
6. Actualiza `docs/roadmap/prompts-gravity-rust/informes/weir-windows.md` con la causa, la corrección y lo verificado.

### Entrega
Última línea del informe: `WEIR WINDOWS: TERMINADO` o `WEIR WINDOWS: INCOMPLETO`, con lo no verificado dicho claramente. Log en `orchestor/logs/weir-windows-persistencia.txt`.
