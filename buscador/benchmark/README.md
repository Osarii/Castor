# Benchmark B5

Las 30 consultas de `consultas-v1.yaml` son una copia byte por byte del YAML de referencia.
El benchmark abre SQLite con `AbrirLectura`, ejecuta las configuraciones una por una y
escribe `resultados.json` y `REPORTE.md` en la carpeta indicada por `-salida`.

## Contrato para Gravity

`resultados.schema.json` formaliza el formato de `resultados-schema.md` entregado por el usuario:
latencias en ms, aciertos como fracción, rango del primer esperado/alternativo en top 10
y detalle de los primeros cinco. Las configuraciones omitidas tienen `metricas: null`,
`por_idioma: {}`, `por_tipo: {}` y `consultas: []`.

Las repeticiones aportan todas sus latencias; el ranking y las métricas de calidad usan
la primera repetición de cada consulta. Se recuperan `max(k, 10)` resultados para poder
calcular MRR@10; el detalle JSON sigue mostrando como máximo cinco. Los percentiles
usan rango más cercano (`ceil(p*n)`). Los sondeos de disponibilidad no entran en la latencia.
Si falla un servicio durante una configuración, se omite la configuración completa,
sin publicar métricas de una corrida parcial.

## Opciones del motor

- Los valores por defecto mantienen el ranking 10/2/1 y el perfil nomic.
- `StopWords` usa 174 palabras ES/EN; sin palabras útiles vuelve al texto original.
- `LexicoAndPrimero` pone primero los resultados AND, después completa con OR.
- `LexicoSoluciones` es `*bool`: `nil` conserva el valor por defecto (true),
  y un puntero a false lo desactiva. Un bool de Go no distingue ausencia de false.
- Los perfiles admitidos son `nomic-embed-text` y `bge-m3`; los nombres de tablas
  SQL y las dimensiones vienen exclusivamente de `internal/modelos`.
- El reranker ordena por logits, incluidos los negativos. `Caso.Score` conserva
  el valor RRF; `Rangos["reranker"]` indica su nueva posición (0 si no aplica).
- `RerankTopN` vale 30, `RerankMaxRunas` 700 y `RerankTimeout` 3 s. Ante un error o timeout se conserva
  el orden RRF, se informa el motivo y todos los rangos del reranker son cero.
- El endpoint del reranker acepta la URL completa `/v1/rerank` o su base sin ruta.
  No sigue redirecciones. Sólo ante HTTP 500 cuyo cuerpo contiene `too large`,
  el motor reintenta una vez con todos los documentos limitados a la mitad de
  `RerankMaxRunas`, conservando el mismo timeout. Otros errores no se reintentan.

El esquema es v3, sin migraciones. Los metadatos se guardan por `(caso_id, modelo)`;
generar un perfil conserva los vectores del otro. La salud del servidor informa sobre el perfil elegido. `cmd/servidor` y
`cmd/buscar` usan `bge-m3`, stopwords y AND primero por defecto. El motor
`search.Nuevo` conserva sus valores compatibles (nomic, sin estos filtros).

## Verificación local

Desde `buscador/`:

```sh
make test
CGO_ENABLED=1 go vet -tags sqlite_fts5 ./...
```

La prueba `TestDefaultRankingLegacy` compara IDs, scores y rangos contra
`internal/search/testdata/ranking-66d4e97.json`, capturado antes de modificar el motor.
El fixture incluye 30 casos. Las pruebas no abren bases reales ni contactan servicios reales.

Para regenerar el ejemplo con servicios `httptest`, exclusivamente durante la prueba:

```sh
CGO_ENABLED=1 CASTOR_GUARDAR_EJEMPLO=1 go test -race -tags sqlite_fts5 -count=1 -run '^TestFixtureReportAndJSONContract$' ./internal/benchmark
```

`ejemplo/` contiene el resultado de esa prueba: 30 casos, cinco consultas y dos repeticiones.
El reranker falso invierte el ranking deliberadamente y falla en su segundo sondeo,
para mostrar tanto rangos del reranker como una configuración omitida. Sus métricas y
latencias no estiman la calidad ni la velocidad con los datos y modelos reales.

## Corrida real (la ejecuta el auditor)

Desde `/Users/osariii/Documents/ORCHESTOR_B5/buscador`, en este orden:

```sh
CGO_ENABLED=1 go run -tags sqlite_fts5 ./cmd/exportar -salida castor-busqueda.db -forzar
CGO_ENABLED=1 go run -tags sqlite_fts5 ./cmd/embeddings -db castor-busqueda.db -ollama http://192.168.1.145:11434 -modelo nomic-embed-text
CGO_ENABLED=1 go run -tags sqlite_fts5 ./cmd/embeddings -db castor-busqueda.db -ollama http://192.168.1.145:11434 -modelo bge-m3
CGO_ENABLED=1 go run -tags sqlite_fts5 ./cmd/benchmark -db castor-busqueda.db -consultas benchmark/consultas-v1.yaml -ollama http://192.168.1.145:11434 -reranker http://192.168.1.145:11435/v1/rerank -salida benchmark/real -k 5 -repeticiones 3 -configs todas
```

## Consultas v2 y revisión

`consultas-v2.yaml` conserva `origen`, `revisar` y `nota` en el lector de consultas.
Se acepta cualquier `tipo` no vacío, incluido `log`; `por_tipo` conserva esos nombres.
Las consultas con `revisar: true` se excluyen del benchmark por defecto. Usa
`-incluir-revisar` para incluirlas. `consultas_total` cuenta las evaluadas. Para la
nueva colección agrega `-consultas benchmark/consultas-v2.yaml` al benchmark.
El formato de `resultados.json` conserva sus claves; los metadatos de revisión
permanecen en el YAML y en la estructura `Consulta` del lector.

## Enriquecimiento en español

`datos/descripciones-es.jsonl` es una copia íntegra del archivo de 3562 descripciones
entregado por el auditor (modelo de origen `qwen3:8b`). No se generan textos nuevos.
`cmd/enriquecer` procesa el JSONL y actualiza `embedding_text` en una transacción:
conserva el texto anterior al primer ` | ES: ` y reemplaza la descripción posterior.
Si el resultado ya es idéntico, no ejecuta UPDATE. Los triggers mantienen el FTS.
Las líneas inválidas se cuentan y se saltan; los fingerprints desconocidos se informan.
Si un fingerprint está repetido en el JSONL, prevalece la última descripción válida.
El conteo `enriquecidos` indica casos con descripción, incluso en una segunda corrida
idempotente; `sin_descripcion` cuenta los casos de la base sin descripción válida.
Después, genera los embeddings de ambos perfiles: el hash hace que sólo cambien
los casos cuyo texto se enriqueció o cuya descripción se actualizó.

## Reranker y lote de llama-server

Para habilitarlo usa `-reranker URL` o `CASTOR_RERANKER=URL` en las dos CLI.
Vacío lo desactiva; el flag gana a la variable, incluso con `-reranker ''`.
`/health` incluye `reranker: {url, disponible, latencia_ms}` cuando está configurado.
Sus sondeos comparten la caché de 30 s con Ollama. Si está caído, la salud es
`degradado` y las búsquedas mantienen el orden de fusión.

Los documentos se limitan a 700 runas porque el lote de 512 tokens de llama.cpp
puede rechazar documentos más largos. Para aumentar la capacidad del servidor:

```sh
llama-server -m /ruta/al/bge-reranker-v2-m3.gguf --reranking --host 0.0.0.0 --port 11435 -b 2048 -ub 2048
```

Usa la ruta real del GGUF ya instalado. Un lote mayor permite probar un
`RerankMaxRunas` mayor desde las opciones del motor; no cambia automáticamente
el límite de 700 runas de las CLI. Los límites de tokens dependen también de la consulta.

## Operación después de esta corrección

Desde `/Users/osariii/Documents/ORCHESTOR_B5/buscador`, en este orden:

```sh
CGO_ENABLED=1 go run -tags sqlite_fts5 ./cmd/exportar -salida castor-busqueda.db -forzar
CGO_ENABLED=1 go run -tags sqlite_fts5 ./cmd/enriquecer -db castor-busqueda.db -descripciones datos/descripciones-es.jsonl
CGO_ENABLED=1 go run -tags sqlite_fts5 ./cmd/embeddings -db castor-busqueda.db -ollama http://192.168.1.145:11434 -modelo nomic-embed-text
CGO_ENABLED=1 go run -tags sqlite_fts5 ./cmd/embeddings -db castor-busqueda.db -ollama http://192.168.1.145:11434 -modelo bge-m3
CASTOR_RERANKER=http://192.168.1.145:11435/v1/rerank CGO_ENABLED=1 go run -tags sqlite_fts5 ./cmd/servidor -db castor-busqueda.db -ollama http://192.168.1.145:11434
```
