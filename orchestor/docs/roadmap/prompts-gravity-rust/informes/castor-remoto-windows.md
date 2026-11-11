# Castor remoto y Weir para Windows

## Decisiones

Se usa la IPv4 privada de Tailscale de la PC para Castor y Ollama, sin Oracle ni publicación en internet. `castor_url` se guarda en `config.json`; la prioridad es `CASTOR_URL`, `ORCHESTOR_FIBER_CASTOR_URL`, archivo y valor local. La URL inválida se rechaza al guardar; una variable inválida se omite igual que en Ollama. La tarjeta de Avanzado muestra origen y permite probar y guardar. Después de guardar, el estado de Castor toma la URL resuelta al consultar, sin reiniciar Weir.

## Verificación

- `cargo fmt --check`: pasó.
- `cargo clippy --workspace --all-targets -- -D warnings`: pasó en macOS.
- `cargo test --workspace`: una primera ejecución falló por tiempo de espera en la prueba preexistente de cancelación mientras compilaban otros procesos; se repitió y pasó: 184 pruebas en 10 suites.
- `bun test`: 29 pruebas pasaron.
- `bun run build`: pasó. Entrada JS 49,76 KB gzip y CSS 9,95 KB gzip; terminal y lienzo se cargan en fragmentos separados.
- `cargo tauri build --bundles app`: pasó; paquete de 14,09 MiB.
- `footprint` en reposo: 44 MB, por debajo de 80 MB.
- Windows: se añadió `.github/workflows/windows-weir.yml` para compilar y publicar instalador NSIS en `windows-latest`. No se ejecutó aquí: no hubo push ni PR. El intento de `cargo check --target x86_64-pc-windows-msvc` en macOS se detuvo en `ring` por ausencia de encabezados de MSVC.

## Riesgos y pruebas pendientes en Windows

La revisión manual encontró APIs Unix sin protección de plataforma en `fiber/src/scope_audit.rs`, `live_projects.rs`, `live_runner.rs`, `worktrees.rs`, `safe_git.rs`, `execution_coordinator.rs` y `trusted_runner.rs`; además hay señales Unix, rutas `/usr/bin` y scripts `.sh`. Por tanto, **no se afirma que `fiber` ni Tauri compilen en Windows todavía**. El flujo de CI expondrá estos fallos, pero no los corrige. En la PC Windows del amigo hay que comprobar: instalación NSIS, inicio de Weir, conexión a Tailscale, prueba y guardado de ambas URL en Avanzado, persistencia tras reiniciar, acceso a `/health` de Castor y `/api/version` de Ollama, estados con la PC suspendida, y que ningún puerto sea accesible fuera del tailnet.

Seguimiento, sin implementar: token opcional por usuario para Castor y Ollama compartidos.

CASTOR REMOTO: INCOMPLETO
