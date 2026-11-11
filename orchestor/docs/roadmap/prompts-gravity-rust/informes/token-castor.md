# Token de Castor en Weir

## Cambios

- Fiber envía `X-Weir-Prueba: <id de misión>/ciclo-N` desde `LiveRunner`, sin estado global. El saneamiento conserva `/` y limita la etiqueta a 64 caracteres. Una prueba HTTP local comprueba la cabecera exacta.
- `tests/e2e/generar_castor_db.go` crea una base SQLite temporal con el esquema de `internal/db/db.go` y cuatro errores sintéticos. No contiene datos reales.
- `fiber castor-consultar <mision> <salida-prueba.txt>` permite reproducir la consulta desde el binario real.

## Prueba de extremo a extremo (11 de noviembre de 2026)

Desde `castor-cuentas/buscador`, con los binarios y bases en `/tmp/token-castor.pHZ2Tk`:

```sh
CGO_ENABLED=1 go build -tags sqlite_fts5 -o /tmp/token-castor.pHZ2Tk/servidor ./cmd/servidor
CGO_ENABLED=1 go build -tags sqlite_fts5 -o /tmp/token-castor.pHZ2Tk/castor-cuentas ./cmd/castor-cuentas
CGO_ENABLED=1 go run -tags sqlite_fts5 /Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.claude/worktrees/weir-token/orchestor/tests/e2e/generar_castor_db.go /tmp/token-castor.pHZ2Tk/busqueda.db internal/db/db.go
umask 077
CASTOR_CUENTAS_DB=/tmp/token-castor.pHZ2Tk/cuentas.db /tmp/token-castor.pHZ2Tk/castor-cuentas crear prueba-e2e > /tmp/token-castor.pHZ2Tk/credencial.txt
/tmp/token-castor.pHZ2Tk/servidor --sin-semantica --escuchar 127.0.0.1:18473 --db /tmp/token-castor.pHZ2Tk/busqueda.db --cuentas-db /tmp/token-castor.pHZ2Tk/cuentas.db
python3 /Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.claude/worktrees/weir-token/orchestor/tests/e2e/reranker_castor.py
curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:18473/health
curl -s -o /dev/null -w '%{http_code}' -H 'Content-Type: application/json' -d '{"texto":"axios","k":3}' http://127.0.0.1:18473/search
printf '# Error [ERR_MODULE_NOT_FOUND]: Cannot find package axios\n# code: ERR_MODULE_NOT_FOUND\n' > /tmp/token-castor.pHZ2Tk/error.txt
export CASTOR_TOKEN=$(sed -n 's/^Token: *//p' /tmp/token-castor.pHZ2Tk/credencial.txt)
CASTOR_URL=http://127.0.0.1:18473 CASTOR_RERANKER=http://127.0.0.1:18474/rerank target/debug/fiber castor-consultar mision-e2e /tmp/token-castor.pHZ2Tk/error.txt
CASTOR_TOKEN=token-invalido CASTOR_URL=http://127.0.0.1:18473 target/debug/fiber castor-consultar mision-e2e /tmp/token-castor.pHZ2Tk/error.txt
CASTOR_CUENTAS_DB=/tmp/token-castor.pHZ2Tk/cuentas.db /tmp/token-castor.pHZ2Tk/castor-cuentas crear revocado-e2e > /tmp/token-castor.pHZ2Tk/revocado.txt
CASTOR_CUENTAS_DB=/tmp/token-castor.pHZ2Tk/cuentas.db /tmp/token-castor.pHZ2Tk/castor-cuentas revocar revocado-e2e
CASTOR_TOKEN=$(sed -n 's/^Token: *//p' /tmp/token-castor.pHZ2Tk/revocado.txt) CASTOR_URL=http://127.0.0.1:18473 target/debug/fiber castor-consultar mision-e2e /tmp/token-castor.pHZ2Tk/error.txt
CASTOR_CUENTAS_DB=/tmp/token-castor.pHZ2Tk/cuentas.db /tmp/token-castor.pHZ2Tk/castor-cuentas registros --usuario prueba-e2e --formato json
```

La base se creó con cuatro casos. `/health` dio 200 y `/search` sin token dio 401. Fiber consultó `/search` con respuesta 200, aceptó `sintetico-1` (`Cannot find package axios`, puntaje 4,2) y devolvió `guia_agregada`. El reranker HTTP local de prueba asignó los puntajes; la búsqueda y la autenticación fueron del servidor Go real. Con `CASTOR_TOKEN=token-invalido`, Fiber devolvió `error: HTTP_401`, `reason: castor_pide_cuenta`. Tras crear y revocar `revocado-e2e`, su token devolvió `error: HTTP_403`, `reason: cuenta_revocada`. `registros` mostró `usuario: prueba-e2e`, `estado: 200`, `prueba: mision-e2e/ciclo-1`. El token se mantuvo fuera del informe.

## Memoria en reposo

`cargo tauri build --bundles app` generó `target/release/bundle/macos/Weir.app` (14,15 MiB). Se abrió con `open -n` y se midió tras 15 segundos de reposo mediante `ps -o pid,ppid,rss,comm -p 66170,66173,66174,66175`:

| Proceso | PID | RSS (KiB) |
|---|---:|---:|
| Weir host | 66170 | 48 212 |
| WebKit WebContent | 66173 | 40 040 |
| WebKit Networking | 66174 | 8 696 |
| WebKit GPU | 66175 | 20 584 |
| **Total** | | **117 532 KiB (114,8 MiB; 120,4 MB)** |

Meta: menos de 300 MB; cumplida. Se contaron los procesos de WebKit creados junto con esta instancia de la app, no otros procesos de WebKit ya presentes en el sistema.

## Verificaciones

- `cargo fmt --check`: pasó.
- `cargo clippy --workspace --all-targets -- -D warnings`: pasó.
- Prueba HTTP local de la cabecera: 1 pasó.
- `bun test`: 29 pasaron.
- `bun run build`: pasó (888 módulos).
- `cargo test --workspace`: 188 pasaron en 10 suites.

## No verificado

No se midió `footprint`; la medición indicada es RSS. No se probaron fallos de Ollama ni búsqueda semántica, porque el servidor se ejecutó con `--sin-semantica`.

TOKEN CASTOR: TERMINADO
