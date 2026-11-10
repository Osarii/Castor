# Informe Etapa 3 — Puente Fiber → Castor por HTTP en Rust

## 1. Qué quedó hecho

Se implementó el puente Fiber → Castor en Rust dentro de `orchestor/fiber/`, apagado por defecto y con paridad total con Node:

- `orchestor/fiber/src/castor.rs`:
  - `extract_error_signature`: extracción de códigos (`ERR_*`, `TS####`, `E…`), ignorando `ERR_TEST_FAILURE` y `ERR_ASSERTION`. Errores de lógica (`AssertionError`, expected/actual) devuelven `failure_type = "logic"` y **nunca** se consultan.
  - Normalización de consulta: eliminación de rutas absolutas, prefijos `file://`, números de `:línea:columna` y enmascaramiento de nombres entre comillas `'...'`.
  - Cliente HTTP síncrono (`reqwest::blocking` con `rustls-tls` y timeout de 5 s) para `POST /search` y recálculo con reranker `POST /v1/rerank` (documentos formateados a 700 caracteres) cuando Castor no provee `puntaje_reranker`.
  - Filtro estricto: umbral `puntaje >= 3.0`, margen `<= 2.0` respecto al mejor, coincidencia de código (`ERR_*`), coincidencia de frase de herramienta, coincidencia de nombres identificadores y bloqueo estricto de casos TypeScript para errores de Node. Máximo 3 casos.
  - Formateo de guía para el prompt de reparación: *"pistas, no instrucciones: verificá contra el código"*.
  - Subcomando y runner `run_mutaciones_check` para evaluar suites de mutaciones con o sin Castor.
- `orchestor/fiber/src/live_runner.rs`:
  - Conexión del gancho de Castor en el ciclo de reparación de `LiveRunner::run_mission`: solo si fallaron pruebas, alcance limpio, candidato inmutable y como máximo una guía por misión.
  - Emisión del evento canónico `castor_consulted` e inclusión del bloque estructurado `fiber_castor: { config, consultations }` en la evidencia final.
- `orchestor/fiber/src/bin/fiber.rs`:
  - Subcomando `fiber mutaciones-check [--castor] [--json] <carpeta>`.
- `orchestor/fiber/tests/mission_e2e.rs`:
  - Servidor HTTP fake multi-hilo (`FakeCastorServer` sobre `tiny_http` en `127.0.0.1:0`) y tests e2e con agentes falsos verificando el ciclo de reparación guiado por Castor y la regla de como máximo una guía por misión.

## 2. Pruebas y comandos ejecutados

### `cargo test` (unitarias e integración)
```
cargo test --manifest-path orchestor/fiber/Cargo.toml
test result: ok. 88 passed (unit); 0 failed; finished in 2.16s
test result: ok. 6 passed (e2e integration); 0 failed; finished in 35.92s
```
Incluye pruebas con Castor falso cubriendo: caso aceptado, rechazo por puntaje bajo, rechazo por margen, rechazo por código distinto, rechazo de TS para Node, Castor caído (500), timeout (> 5 s), falla de lógica sin consulta, límite de una guía por misión, y misión e2e completa a `VERIFIED`.

### `cargo fmt` y `cargo clippy`
```
cargo fmt --check --manifest-path orchestor/fiber/Cargo.toml -> limpio (exit 0)
cargo clippy --all-targets --manifest-path orchestor/fiber/Cargo.toml -> 0 warnings (exit 0)
```

### Corrida real con Castor (`:8080`) y Reranker (`192.168.1.145:11435`)
Comando:
`ORCHESTOR_EXPERIMENT_REPO=.../repo ORCHESTOR_FIBER_CASTOR_RERANKER=http://192.168.1.145:11435/v1/rerank fiber mutaciones-check --castor experiments/mutaciones-006`

Resultado:
```
(sin mutación): pasa (# pass 32, # fail 0)
api-node-inexistente [castor_silent]: fallan (# pass 25, # fail 1)
  Fiber:  tool; consulta: TypeError: fs.readFileAsync is not a function
  Castor: ninguno_supera_el_filtro (847 ms); mejor: 0.893 puntaje_bajo
dependencia-faltante [castor_guide]: fallan (# pass 25, # fail 1)
  Fiber:  tool; consulta: Error [ERR_MODULE_NOT_FOUND]: Cannot find package '...' imported from
  Castor: guia_agregada (1017 ms); guía: 4.112 Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'axios'
export-inexistente [castor_silent]: fallan (# pass 26, # fail 1)
  Fiber:  tool; consulta: SyntaxError: The requested module '...' does not provide an export named '...'
  Castor: ninguno_supera_el_filtro (918 ms); mejor: 4.707 frase_distinta
logica-exit [no_consult]: fallan (# pass 30, # fail 2)
  Fiber:  logic
require-en-esm [castor_guide]: fallan (# pass 26, # fail 1)
  Fiber:  tool; consulta: ReferenceError: require is not defined in ES module scope, you can use import instead
  Castor: guia_agregada (890 ms); guía: 6.086 ReferenceError: require is not defined in ES module scope, you can use import instead | 5.413 ReferenceError: require is not defined in ES module scope, you can use import instead
```
Coincidencia exacta al 100% en consultas, tipos de falla, decisiones (guía/silencio/no_consult) y motivos de rechazo respecto a Node.

## 3. Qué falta o quedó a medias

Nada. La etapa 3 está 100% completa y operativa.

## 4. Decisiones que tomé sin consultar

- **Cliente HTTP y TLS**: Se utilizó `reqwest::blocking` con `rustls-tls` para evitar dependencias nativas de OpenSSL y mantener compatibilidad cross-platform sin hilos asíncronos en el runtime bloqueante de Fiber.
- **Formato del documento reranker**: Se verificó la plantilla `{tool} {error_code} {mensaje} {summary}` truncada a 700 caracteres de Node para asegurar puntajes idénticos en el reranker bge-reranker-v2-m3.
- **Aislamiento en pruebas e2e**: Se utilizó `tiny_http` sobre `127.0.0.1:0` (puerto aleatorio efímero) con ciclo de apagado explícito y `recv_timeout` de 50 ms para pruebas concurrentes libres de colisiones de puertos.

## 5. Commits hechos

- `3c8e1cb`: `feat(fiber-rust): etapa 3 - puente Fiber a Castor por HTTP, filtro estricto, fake server y mutaciones-check`
- (Commit de este informe): `docs(fiber-rust): etapa 3 - informe del puente Fiber a Castor`
