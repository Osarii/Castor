# URL de Ollama para Castor

- `bin/castor-con-pc.sh` resuelve la URL mediante `fiber::config` y arranca `castor-servidor` con `CASTOR_OLLAMA`. Respeta `OLLAMA_URL`, `CASTOR_OLLAMA`, `WEIR_CONFIG_PATH` y la búsqueda de `config.json` que usa Fiber. Requiere Cargo y el ejecutable de Castor en `PATH` (o `CASTOR_BIN`). Si no hay URL válida, termina con error.
- El estado de servicios conserva la URL informada por `/health` para compararla con la configurada; cuando difieren, la tarjeta de Castor muestra «Castor usa otro servidor de modelos». La tarjeta de la PC sigue comprobando la URL configurada.
- La guía de Tailscale usa la IP de Tailscale para `OLLAMA_HOST` y exige limitar a `100.64.0.0/10` cualquier escucha en `0.0.0.0`.

## Verificación

- `cargo fmt --check`: correcto.
- `cargo clippy --workspace --all-targets -- -D warnings`: correcto.
- `cargo test --workspace`: 182 pruebas aprobadas en 10 suites.
- `bun test`: 28 pruebas aprobadas.
- `bun run build`: correcto; entrada principal `index-*.js` de 49,74 KB gzip (< 150 KB).
- Lanzador con `config.json` temporal y Castor simulado: recibió la URL normalizada `http://100.64.0.20:11434`.

CASTOR OLLAMA: TERMINADO
