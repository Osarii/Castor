# Benchmark de RRF (Castor Search)

El benchmark **ya existe** en la rama `castor-engine-search` (`buscador/cmd/benchmark`, `buscador/internal/benchmark`, 30 consultas en `buscador/benchmark/consultas-v1.yaml`). Compara el ranking original con variantes de la fusión RRF.

## Configuraciones (`internal/benchmark/configs.go`)

`base` (RRF 10/2/1), `stop`, `stop_and`, `stop_and_sinsol`, `pesos_10_1_1`, `pesos_10_1_2`, `bge`, `bge_pesos_10_1_2`, `stop_and_rerank`, `bge_rerank`.

## Métricas

Latencias en ms con percentiles, aciertos como fracción, MRR@10, rango del primer resultado esperado, por idioma y por tipo. Esquema en `benchmark/resultados.schema.json`.

## Verificado (2026-11-11)

```sh
cd buscador
CGO_ENABLED=1 go test -tags sqlite_fts5 -count=1 ./internal/benchmark ./internal/search   # ok (benchmark 15,6 s; search 14,2 s)
```

Las pruebas usan servicios `httptest` y un fixture del ranking antiguo; no cuentan como medición de calidad.

## Medición real (pendiente, requiere la PC)

Necesita la base `castor-busqueda.db`, Ollama con `bge-m3` y el reranker en la PC (RTX 4060):

```sh
cd buscador && make benchmark   # solo compila bin/benchmark
./bin/benchmark -db castor-busqueda.db -salida benchmark/salida -repeticiones 3   # flags: -consultas, -configs, -k, -ollama, -reranker
```

Genera `resultados.json` y `REPORTE.md`. No se corrió aquí: no hay base ni servicios en esta máquina y no se simulan números.

## Style Pack

Se retiró del benchmark: la prueba de costo (`informes/sp-prueba.md` en `claude/castor-estilos`) ya mide que `.sp` no ahorra, y la ruta pasa a plantillas zip.
