# Weir en Windows nativo

Rama local `claude/weir-windows`, actualizada desde `origin/claude/weir-windows`. Trabajo realizado en el worktree existente `work/weir-windows`, sin worktrees anidados, push ni merge.

## Resultado

La persistencia de las URL de Ollama y Castor está verificada en la aplicación instalada. La compilación nueva guardó ambas, mostró confirmación y las recuperó tras cerrar por completo y volver a abrir Weir. El archivo efectivo es `%APPDATA%\Weir\config.json` y contiene:

```json
{
  "castor_url": "http://127.0.0.1:8080",
  "ollama_url": "http://100.69.82.115:11434"
}
```

## Diagnóstico y causa

El pendiente anterior era un artefacto de la prueba, no un fallo reproducible de persistencia: se había pulsado «Probar conexión», que deliberadamente no guarda, pero no «Guardar». Al repetir la prueba correctamente en la versión instalada, ambos botones «Guardar» crearon/actualizaron `config.json`, y la aplicación volvió a mostrar las dos URL después de reiniciarse.

La UI WebView no lee ni escribe el archivo directamente. Los comandos Tauri de `desktop/src-tauri/src/lib.rs` delegan en la única instancia de `RealFiberBackend`; esa instancia resuelve su directorio con `WEIR_DATA_DIR`, luego `%APPDATA%\Weir` en Windows y finalmente el respaldo `.data`. `fiber/src/config.rs` recibe el mismo `data_dir`, por lo que lectura y escritura usan el mismo archivo. No se observaron diferencias de permisos ni de separadores `\` entre la UI y el host.

Sí había dos riesgos reales aunque no causaron el incidente observado:

- La lógica del directorio de datos estaba duplicada en `real_backend.rs` y `server.rs`, con respaldos Unix distintos.
- `config.json` se escribía directamente con `fs::write`; una interrupción podía dejarlo truncado. Además, la carga inicial de configuración descartaba silenciosamente cualquier error en la UI.

## Corrección

- `fiber/src/config.rs` contiene ahora la única función `default_data_dir`; Tauri, Fiber, el servidor y los binarios auxiliares la reutilizan.
- Con un `data_dir` explícito, la ruta siempre es `<data_dir>/config.json`; `WEIR_CONFIG_PATH` conserva prioridad explícita.
- El guardado crea el directorio, escribe y sincroniza un temporal en el mismo directorio y lo sustituye atómicamente. En Windows usa `MoveFileExW` con `MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH`; en Unix usa `rename` en el mismo sistema de archivos.
- Los errores de guardado ya se mostraban; ahora los errores de carga inicial también aparecen como alerta visible en Avanzado.
- Se añadieron regresiones para guardar/releer ambas URL en un directorio temporal inexistente y reemplazar un `config.json` existente sin dejar temporales. Estas pruebas se ejecutan tanto en Windows como en Unix.

Commit de implementación: `38dd33a` (`fix(weir): persist Windows service URLs safely`).

## Pruebas y compilación

| Comando | Resultado |
|---|---|
| `cargo fmt --all -- --check` | Pasa |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pasa |
| `cargo test --workspace` | Pasa: 113 Fiber y 8 de paridad Tauri |
| `bun test` | Pasa: 29 pruebas |
| `bun run build` | Pasa |
| `cargo tauri build --bundles nsis` | Pasa: NSIS x64 de 3.22 MiB |

Instalador: `orchestor/target/release/bundle/nsis/Weir_0.1.0_x64-setup.exe`. La actualización directa devolvió código 2 debido a la instalación previa virtualizada dentro del contenedor de Codex; se desinstaló únicamente Weir (`exit 0`) y se instaló el paquete nuevo (`exit 0`). `%APPDATA%\Weir` se conservó.

## Verificación instalada

- Ollama y Castor se guardaron con la compilación nueva: verificado.
- Ambas URL reaparecieron tras cerrar por completo y reabrir: verificado.
- `config.json` quedó válido, sin archivos temporales residuales: verificado.
- Ollama `http://100.69.82.115:11434`: verificado en positivo el 11 de noviembre de 2026. El proceso anterior aceptaba TCP pero estaba bloqueado y acumulaba conexiones `CloseWait`; tras reiniciarlo enlazado a la IP de Tailscale, `/api/version` devolvió v0.40.14 y «Probar conexión» en Weir mostró **Disponible**, v0.40.14, con **2.2 ms** de latencia.
- Castor `http://127.0.0.1:8080`: no verificado en positivo. Este checkout no contiene el servicio Go de Castor, no hay un proceso escuchando en 8080 y Go no está instalado, por lo que no fue posible arrancarlo desde este worktree.

## Memoria en reposo

Medición final con la aplicación instalada abierta en Avanzado, sumando `weir-desktop.exe` y sus seis descendientes `msedgewebview2.exe` (7 procesos):

- Conjunto de trabajo privado: **93.25 MiB**.
- Memoria comprometida (`PrivateBytes`): **191.20 MiB**.

Método: árbol de procesos obtenido con `Win32_Process` desde el PID raíz de Weir; contadores por PID de `Win32_PerfFormattedData_PerfProc_Process.WorkingSetPrivate` y `PrivateBytes`, sumados y convertidos a MiB. Ambas cifras quedan por debajo de la meta de 300 MiB.

El informe anterior dio 436.5 MiB porque sumó `WorkingSet64`, el conjunto de trabajo total de cada proceso. Ese contador incluye páginas compartidas de WebView2 en cada proceso y las cuenta repetidamente. La columna «Memoria» del Administrador de tareas representa el conjunto de trabajo privado, por eso mostraba aproximadamente 105 MB para el grupo; la nueva medición comparable es 93.25 MiB. No se recortaron efectos ni diseño visual.

## Cierre

La persistencia, la corrección y la conexión con Ollama están verificadas. El firewall ya tenía activa la regla de entrada «Ollama - solo Tailscale (TCP 11434)»; no se abrió una regla más amplia. Castor continúa detenido y no fue necesario para cerrar esta verificación específica de persistencia y Ollama.

Log: `orchestor/logs/weir-windows-persistencia.txt`.

WEIR WINDOWS: TERMINADO
