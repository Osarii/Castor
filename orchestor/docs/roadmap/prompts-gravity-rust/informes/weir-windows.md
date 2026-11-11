# Weir en Windows nativo

Rama local `claude/weir-windows`, creada desde `origin/codex/castor-remoto-windows` en `3c6da71`. Worktree independiente en `work/weir-windows`. No hubo push ni merge.

## Resultado

Fiber y la app Tauri compilan con el target `x86_64-pc-windows-msvc`; pasan formato, Clippy y pruebas. La UI Svelte/Bun pasa sus pruebas y el instalador NSIS se genera e instala. La validación gráfica está incompleta porque la app instalada muestra `Could not find the WebView2 Runtime` en esta sesión Windows.

## Cambios

- `fiber/src/platform.rs` concentra metadatos, permisos, estado de salida y grupos de procesos por sistema operativo. En Windows se inicia un grupo nuevo y se termina el árbol con `taskkill /T` (con `/F` en la fase forzada).
- `safe_git.rs` resuelve `git.exe` por `PATH`, conserva variables indispensables de Windows, adapta `NUL` y normaliza el prefijo de ruta extendida `\\?\` antes de pasarlo a Git for Windows.
- `providers.rs` usa `split_paths` y `PATHEXT` para encontrar ejecutables Windows. Se eliminaron rutas absolutas Unix como valor predeterminado en Windows.
- Escrituras y carpetas privadas de `live_projects`, `live_runner`, `worktrees` y `execution_coordinator` usan el auxiliar de permisos. El token inicial del servidor usa el directorio de datos de Weir en Windows.
- `processes.rs`, `trusted_runner.rs`, `scope_audit.rs` y `real_backend.rs` compilan y ejecutan sus caminos Windows. `bin/castor-con-pc.ps1` equivale al script `.sh` destinado al usuario.
- Se generó `desktop/src-tauri/icons/icon.ico` a partir del PNG existente. El workflow Windows ahora verifica build, formato, Clippy, pruebas Rust, pruebas Bun, build UI y NSIS.

## Degradaciones y límites

- Los permisos POSIX `0600/0700` se sustituyen en Windows por la DACL heredada del perfil del usuario. No se modifica la ACL explícitamente.
- La biblioteca estándar estable no expone índice NTFS, número de enlaces ni volumen por handle. La identidad usa tiempo de creación, tamaño, modificación y hash; la detección de enlaces duros en auditoría no ofrece la misma garantía que Unix. Una operación sensible que exija paridad estricta de identidad debe revisarse antes de producción.
- Las suites de `execution_coordinator`, `processes`, `safe_git`, `scope_audit`, `worktrees`, `trusted_runner`, `live_runner` y `fiber/tests/mission_e2e.rs` dependen de `/bin/sh`, señales, permisos o symlinks Unix y se compilan solo en Unix. La prueba de pinning de un script ejecutable de `providers.rs` también es Unix; cuatro pruebas de perfiles Seatbelt se limitan a macOS. Permanecen 111 pruebas Fiber y 8 pruebas de paridad Tauri activas en Windows.
- No se añadió equivalente de `bin/corrida-medida.sh`: es un circuito experimental macOS con `agy`, Keychain, rutas `Library` y scripts de shell, no un comando necesario para el usuario final Windows.

## Comandos ejecutados

| Comando | Resultado |
|---|---|
| `cargo build --workspace` | Pasa |
| `cargo fmt --all -- --check` | Pasa |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pasa |
| `cargo test --workspace` | Pasa: 111 Fiber y 8 Tauri |
| `bun install --frozen-lockfile` | Pasa: 93 paquetes |
| `bun test` | Pasa: 29 pruebas |
| `bun run build` | Pasa: entrada 49.76 KB gzip (<150 KB); terminal y lienzo diferidos |
| `cargo tauri build --bundles nsis` | Pasa: NSIS x64 de 3.22 MiB |
| Instalador `/S` | Código 0 y entrada de desinstalación de Weir 0.1.0 |

Instalador: `orchestor/target/release/bundle/nsis/Weir_0.1.0_x64-setup.exe`. Instalación local: `%LOCALAPPDATA%\Weir\weir-desktop.exe`.

## Dependencias instaladas

Con `winget`: Rustup 1.29.3 (Rust 1.99.1 MSVC), Visual Studio Build Tools 2022 17.14.44 con C++/SDK, Bun 1.4.4 y NSIS 3.13. Con `cargo install`: tauri-cli 2.12.4. WebView2 Runtime 152 ya estaba instalado. La actualización oficial a 157 se inició, pero el aviso de administrador se interrumpió y `winget list` aún reporta 152.

## Pendiente de verificación

La aplicación instalada mostró el diálogo `Could not find the WebView2 Runtime`. Por eso no se pudieron comprobar el arranque de la interfaz, las dos URL de Avanzado, su persistencia tras reiniciar, el botón «Probar conexión» ni la memoria de la app y WebView en reposo. Se debe completar la actualización de WebView2 para este usuario y repetir estas pruebas; no se inventa un valor de memoria. El log está en `orchestor/logs/weir-windows.txt`.

WEIR WINDOWS: INCOMPLETO
