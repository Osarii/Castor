# B10 — búsqueda léxica medida

## Alcance y método

Se comparó la base real en modo de solo lectura (3562 casos, esquema 3) con las 398 consultas de `ORCHESTOR_F8/benchmark/consultas-v3-grande.yaml`, k=5 y tres repeticiones de latencia. El runner nuevo `-solo-lexico` evita Ollama y vectores y mide los canales exacto y léxico; no se modificó el canal semántico. La salida completa está en `/private/tmp/b10-bench/final/`.

El punto de partida de sinónimos fue `stop_and`: 144 de las 199 consultas pares no encontraron su esperado en top 10. El archivo de datos recoge términos recurrentes de esas consultas pares fallidas y traducciones mínimas; no se consultaron las impares para construirlo. Se añadieron configuraciones seleccionables `lex_norm`, `lex_pesos`, `lex_prefijos`, `lex_sinonimos` y `lex_v2`. `todas` conserva las diez configuraciones históricas; las nuevas se seleccionan por nombre.

Las métricas de cada celda son **Hit@1 / Hit@5 / MRR@10**. Las particiones pares e impares tienen 199 consultas cada una.

## Benchmark por pares

| Configuración | Hit@1 | Hit@5 | MRR@10 |
|---|---:|---:|---:|
| base | 0.0503 | 0.1960 | 0.1153 |
| stop_and | 0.0754 | 0.2462 | 0.1449 |
| lex_norm | 0.0754 | 0.2462 | 0.1449 |
| lex_pesos | 0.0804 | 0.2462 | 0.1524 |
| lex_prefijos | 0.0754 | 0.2462 | 0.1449 |
| lex_sinonimos | 0.0754 | 0.2462 | 0.1449 |
| lex_v2 | 0.0804 | 0.2462 | 0.1524 |

## Benchmark por impares

| Configuración | Hit@1 | Hit@5 | MRR@10 |
|---|---:|---:|---:|
| base | 0.3065 | 0.7538 | 0.5005 |
| stop_and | 0.3216 | 0.7688 | 0.5177 |
| lex_norm | 0.3216 | 0.7638 | 0.5157 |
| lex_pesos | 0.2965 | 0.7437 | 0.4980 |
| lex_prefijos | 0.3216 | 0.7688 | 0.5177 |
| lex_sinonimos | 0.3216 | 0.7688 | 0.5177 |
| lex_v2 | 0.3015 | 0.7387 | 0.4986 |

## Benchmark total

| Configuración | Hit@1 | Hit@5 | MRR@10 |
|---|---:|---:|---:|
| base | 0.1784 | 0.4749 | 0.3079 |
| stop_and | 0.1985 | 0.5075 | 0.3313 |
| lex_norm | 0.1985 | 0.5050 | 0.3303 |
| lex_pesos | 0.1884 | 0.4950 | 0.3252 |
| lex_prefijos | 0.1985 | 0.5075 | 0.3313 |
| lex_sinonimos | 0.1985 | 0.5075 | 0.3313 |
| lex_v2 | 0.1910 | 0.4925 | 0.3255 |

Ninguna configuración nueva supera simultáneamente Hit@1 y MRR@10 de `stop_and` en las impares. `lex_norm` pierde 0.0020 de MRR impar; prefijos y sinónimos dejan la calidad impar igual y aumentan la latencia; los pesos BM25 y `lex_v2` empeoran ambos indicadores impares. `lex_pesos` y `lex_v2` también reducen el Hit@1 de `tipo: sintoma` más de 0.01. Por eso no activé ninguna opción nueva en producción: `cmd/buscar` y `cmd/servidor` conservan stopwords + AND primero. Activar cualquiera de las candidatas incumpliría el criterio de no regresión solicitado.

## Consultas que cambiaron con `lex_v2`

Comparación de rango del esperado contra `stop_and`. Los cambios son observaciones de la combinación completa; como `lex_v2` activa varias técnicas, no atribuyo cada movimiento a una transformación individual.

| n | Rango stop_and → lex_v2 | Consulta | Explicación observada |
|---:|---:|---|---|
| 1012 | 0 → 9 | El programa se traba al intentar usar Docker para acceder a un archivo, algo no funciona. | El esperado entra al top 10, al límite. |
| 1055 | 4 → 3 | El sistema AWS S3 no permite subir archivos grandes, causando problemas. | Sube una posición entre casos de almacenamiento. |
| 1056 | 3 → 2 | No puedo subir archivos muy grandes a S3, parece que hay un límite de tamaño. | Sube una posición en la misma familia de errores. |
| 1063 | 3 → 2 | El compilador de TypeScript está dando problemas al entender el tipo de 'router'. | Sube una posición en el error de tipo. |
| 1086 | 3 → 2 | La consulta no funciona, dice que hay demasiados datos para procesar en SQLite. | Sube una posición en el caso de SQLite. |
| 1101 | 0 → 10 | El programa Kafka no puede comunicarse con el grupo de datos, fallando en el envío o recepción de mensajes. | El esperado aparece en el último lugar del top 10. |
| 1125 | 4 → 2 | El Jupyter no puede acceder a los archivos de ejecución, causando problemas al iniciar. | Sube dos posiciones en el caso de archivos de ejecución. |
| 1136 | 0 → 8 | La tarea de CircleCI falla sin dar ninguna explicación clara sobre el problema. | El esperado entra al top 10. |
| 1149 | 2 → 1 | El problema ocurre con Apache Kafka, donde los offsets no se pueden guardar correctamente. | El esperado pasa al primer lugar. |
| 1179 | 3 → 1 | Hay un problema de concurrencia en el programa Go, detectado por la herramienta race-detector. | El esperado pasa al primer lugar. |

Cinco retrocesos:

| n | Rango stop_and → lex_v2 | Consulta | Explicación observada |
|---:|---:|---|---|
| 1015 | 1 → 3 | El programa Go con Race Detector indica un problema de acceso a datos simultáneo. | Dos casos relacionados pasan antes del esperado. |
| 1025 | 1 → 2 | El código de Node.js con OpenSSL no está funcionando como debería, con problemas de encriptación. | Un caso relacionado desplaza al esperado una posición. |
| 1051 | 3 → 5 | El servicio Azure App Service no está funcionando correctamente, causando problemas con la aplicación. | El esperado cae dos posiciones. |
| 1061 | 2 → 8 | El sistema systemd no puede ejecutar el demonio 'my_daemon.service' correctamente. | Los candidatos más generales desplazan al caso específico. |
| 1069 | 2 → 6 | El Next.js con app router no está renderizando las rutas estáticamente, usando cookies. | Los candidatos más generales desplazan al caso específico. |

## Latencia

Latencia de la búsqueda completa con tres repeticiones por consulta, en milisegundos:

| Configuración | p50 | p95 |
|---|---:|---:|
| stop_and (antes) | 8.53 | 12.98 |
| lex_v2 (candidata) | 10.91 | 16.15 |

La configuración candidata aumenta p50 en 2.38 ms y p95 en 3.17 ms. Como no se habilitó en producción, la latencia predeterminada permanece en la de `stop_and`.

## Corrección 1

Se reemplazó la partición par/impar por desarrollo `n mod 4 ∈ {0,1}` y validación `{2,3}`. Cada conjunto contiene 199 consultas: desarrollo tiene 100 `sintoma` y 99 `dificil`; validación, 99 `sintoma` y 100 `dificil`. Las tablas muestran Hit@1 / Hit@5 / MRR@10. Se reconstruyó el diccionario (32 claves) con las consultas de desarrollo y los textos de sus casos esperados; cada traducción retenida aparece en al menos uno de esos casos. La salida recalculada está en `/private/tmp/b10-bench/correction1-main/`.

### Desarrollo (199 consultas)

| Configuración | Total | `sintoma` | `dificil` |
|---|---:|---:|---:|
| stop_and | 0.2563 / 0.5176 / 0.3708 | 0.4400 / 0.8200 / 0.6141 | 0.0707 / 0.2121 / 0.1249 |
| lex_norm | 0.2513 / 0.5075 / 0.3644 | 0.4300 / 0.8000 / 0.6015 | 0.0707 / 0.2121 / 0.1249 |
| lex_pesos | 0.2462 / 0.5176 / 0.3611 | 0.4200 / 0.8200 / 0.5941 | 0.0707 / 0.2121 / 0.1258 |
| lex_prefijos | 0.2312 / 0.4874 / 0.3429 | 0.3900 / 0.7700 / 0.5690 | 0.0707 / 0.2020 / 0.1145 |
| lex_sinonimos | 0.2513 / 0.4774 / 0.3555 | 0.4300 / 0.7800 / 0.5888 | 0.0707 / 0.1717 / 0.1198 |
| lex_v2 | 0.2412 / 0.4573 / 0.3400 | 0.3900 / 0.7200 / 0.5467 | 0.0909 / 0.1919 / 0.1313 |
| lex_exp_or | 0.2513 / 0.4925 / 0.3567 | 0.4000 / 0.7700 / 0.5705 | 0.1010 / 0.2121 / 0.1407 |
| lex_exp_andor | 0.2513 / 0.4925 / 0.3567 | 0.4000 / 0.7700 / 0.5705 | 0.1010 / 0.2121 / 0.1407 |

### Validación (199 consultas)

| Configuración | Total | `sintoma` | `dificil` |
|---|---:|---:|---:|
| stop_and | 0.1709 / 0.4774 / 0.3017 | 0.2626 / 0.6869 / 0.4495 | 0.0800 / 0.2700 / 0.1554 |
| lex_norm | 0.1709 / 0.4774 / 0.3017 | 0.2626 / 0.6869 / 0.4495 | 0.0800 / 0.2700 / 0.1554 |
| lex_pesos | 0.1709 / 0.4673 / 0.2999 | 0.2525 / 0.6566 / 0.4366 | 0.0900 / 0.2800 / 0.1646 |
| lex_prefijos | 0.1508 / 0.4422 / 0.2804 | 0.2323 / 0.6465 / 0.4169 | 0.0700 / 0.2400 / 0.1453 |
| lex_sinonimos | 0.1357 / 0.4221 / 0.2673 | 0.2121 / 0.6364 / 0.4084 | 0.0600 / 0.2100 / 0.1275 |
| lex_v2 | 0.1407 / 0.4171 / 0.2678 | 0.2323 / 0.6162 / 0.4124 | 0.0500 / 0.2200 / 0.1246 |
| lex_exp_or | 0.1307 / 0.4271 / 0.2667 | 0.2121 / 0.6465 / 0.4119 | 0.0500 / 0.2100 / 0.1229 |
| lex_exp_andor | 0.1307 / 0.4271 / 0.2667 | 0.2121 / 0.6465 / 0.4119 | 0.0500 / 0.2100 / 0.1229 |

### Consultas pegadas

`benchmark/consultas-pegadas.yaml` contiene 60 consultas generadas por `-generar-pegadas`, con semilla fija `20261105`, a partir de ejemplos de la base que contienen rutas, líneas o direcciones hexadecimales. Se cambiaron esas cadenas y los identificadores citados; el esperado sigue siendo el caso fuente. Las métricas son Hit@1 / Hit@5 / MRR@10.

| Configuración | n | Hit@1 | Hit@5 | MRR@10 | Rangos distintos de stop_and |
|---|---:|---:|---:|---:|---:|
| stop_and | 60 | 0.4000 | 0.9333 | 0.6302 | 0 |
| lex_norm | 60 | 0.6500 | 0.9500 | 0.7631 | 20 |

### Expansión y selección predeterminada

La expansión se ejecuta ahora también en la pasada OR de FTS. `lex_exp_or` expande prefijos y sinónimos solo en OR; `lex_exp_andor` lo hace en AND y OR. Ambas mueven 114/398 rangos frente a `stop_and`, aunque sus rangos resultan idénticos. `lex_prefijos` cambia 88/398; `lex_sinonimos`, 81/398; `lex_norm`, 2/398; `lex_pesos`, 45/398; `lex_v2`, 125/398. La integración cubre “no conecta la base”: el caso cuyo único texto coincidente es `connection` aparece entre los candidatos con sinónimos y no aparece sin ellos.

No se activa una opción nueva por defecto. En validación `lex_norm` empata Hit@1 y MRR@10 con `stop_and`; su mejora en las consultas pegadas no satisface por sí sola el requisito de mejorar una métrica de validación. Las otras opciones empeoran Hit@1 o MRR@10 en validación, por lo que tampoco cumplen el criterio.

### Verificación de la corrección

- Antes de esta corrección había 253 eventos de prueba; después, `CGO_ENABLED=1 go test -tags sqlite_fts5 ./...` pasó 255 eventos en 14 paquetes, sin fallos. Las dos nuevas pruebas cubren la expansión en OR y la generación determinista de consultas pegadas.
- `CGO_ENABLED=1 go vet -tags sqlite_fts5 ./...` terminó sin errores.
- `go vet ./...` también terminó sin errores.
- No se añadieron dependencias. La base se abrió en solo lectura; el generador escribe únicamente el YAML de benchmark.

## Pruebas y limitaciones

- Antes: 242 eventos de prueba existentes, calculados como 253 finales menos 11 eventos agregados (8 subpruebas de normalización, sus contenedores y las dos pruebas nuevas restantes). La primera ejecución previa al cambio solo alcanzó 61 pases y 13 fallos porque el sandbox bloqueó los sockets locales de `httptest`; no fue una línea base completa.
- Después: `CGO_ENABLED=1 go test -tags sqlite_fts5 ./...` pasó **253 pruebas en 21 paquetes**. `go test ./...` sin tag no sirve para este proyecto: falla al crear el esquema porque el SQLite de Go no registra el módulo FTS5 sin `sqlite_fts5`.
- `go vet ./...` y `CGO_ENABLED=1 go vet -tags sqlite_fts5 ./...`: ambos pasan.
- No se agregaron dependencias. No se contactaron servicios externos y la base real se abrió en solo lectura.
