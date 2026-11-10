# Fase 4 · cierre visual

- Playwright Chrome: 5/5. Capturas PNG reales en `informes/ui/`: Lienzo, proyecto, misión, agente, terminal y Avanzado en claro y oscuro, más 200 proyectos.
- Corregidos selectores e2e obsoletos, excepción al mover Svelte Flow sin detalle y solapamiento de cabecera y marcos. Revisadas capturas de Lienzo y terminal; el tercer marco motivó distribuir proyectos en dos columnas.
- `bun test`: 20/20. `bun run build`: correcto. `cargo test --workspace`: 169 pruebas, 0 fallos. `cargo clippy --workspace --all-targets -- -D warnings` y `cargo fmt --check`: correctos.
- `cargo tauri build --bundles app`: correcto. Weir.app abierto. RSS principal + WebContent: 88,3 MB, sobre la meta aproximada de 80 MB. En Chrome con 200 proyectos: primera pantalla útil 1237 ms desde navegación al servidor Vite; p95 de frames tras pan 16,8 ms.
- No se pudieron medir primera pantalla útil ni fluidez en la ventana nativa: el servicio de control visual macOS falló al iniciar dos veces. Los números y el método están en `ui/medidas.json`.

FASE 4: INCOMPLETA
