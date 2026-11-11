# Despliegue

## Mac (Intel, MacPorts)

```sh
export PATH="$HOME/.cargo/bin:$HOME/.bun/bin:$PATH"
cd orchestor/desktop/ui && bun install && bun run build   # genera desktop/ui/dist
cd ../src-tauri && cargo tauri build                        # .app en target/release/bundle/macos/Weir.app
```

Fuente: `orchestor/desktop/README.md` (no se recompiló el paquete para este documento).

## Motor Node (opcional, para medir)

Ver `orchestor/README.md`: `ORCHESTOR_API_PORT` (4327 por omisión; **es la API de Weir.app, no usarla para pruebas**, usar 4328), `ORCHESTOR_DATA_DIR`, `ORCHESTOR_MISSION_ENABLED=1`, `ORCHESTOR_MISSION_IMPLEMENTERS`, `ORCHESTOR_MISSION_MANIFEST`, `ORCHESTOR_MISSION_CODEX_HOME`, `ORCHESTOR_OPERATOR_CODE` (o `ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1` solo en loopback), `ORCHESTOR_AGY_KEYCHAIN_CLI=1` solo para una corrida de Antigravity autorizada.

## Castor y Ollama

- Castor Search: `http://127.0.0.1:8080` (`ORCHESTOR_FIBER_CASTOR_URL` lo cambia; puente Fiber→Castor apagado por omisión, se activa desde la UI o con `ORCHESTOR_FIBER_CASTOR`).
- Reranker: `ORCHESTOR_FIBER_CASTOR_RERANKER` o `CASTOR_RERANKER` (por omisión `http://192.168.1.145:11435/v1/rerank`, la PC).
- Ollama en la PC: puerto 11434. `fiber/src/castor.rs` y `fiber/src/backend.rs` leen esas URLs.
- `bin/castor-con-pc.sh` arranca `castor-servidor` apuntando a Ollama: toma la URL del entorno o de `config.json` (vía `cargo run -p fiber --bin castor-ollama-url`) y la exporta como `CASTOR_OLLAMA`.

## Windows

- Rama `claude/weir-windows` (en origin) y `codex/castor-remoto-windows`: Fiber y Tauri portados.
- **Problema conocido, sin resolver:** la URL de Ollama no se guarda entre sesiones en Windows. Requiere la PC para reproducirlo y arreglarlo.
- La app guarda su configuración con `WEIR_CONFIG_PATH` y datos en `WEIR_DATA_DIR`.

## Verificación

| Comando | Resultado (2026-11-11) |
|---|---|
| `node --test tests/*.test.mjs` (en `main`) | 177 pasan, 1 falla: aserción vieja de modo single, ya corregida en `claude/ahorro-tokens-medicion` |
| `cargo test -p fiber --lib` | 168 pasan, 0 fallan |
| Go: `go test -tags sqlite_fts5 ./internal/benchmark ./internal/search` (rama `castor-engine-search`) | ok |
