# B11 — Ajuste por votos en el orden de los resultados

**Rama:** `orch/b11-votos-ranking` (desde `84168ec`, sin commit).
**Cambios:** `buscador/` únicamente. Diff completo en `/Users/osariii/Documents/ORCHESTOR_B11/b11.diff`.

## 1. La fórmula

Por caso (fingerprint), con los votos de todas las soluciones de ese caso:

```
puntaje = (positivos + 1) / (positivos + negativos + 2)   // suavizado; 0.5 sin votos
factor  = 1 + α·(puntaje − 0.5)                            // acotado
score(RRF) *= factor
```

- **Suavizado:** con 0 votos el puntaje es 0.5 → factor 1.0; un único voto solo mueve `α/4` del rango posible, no un caso entero.
- **Acotado:** con `α` en `[0, 0.5]` el factor queda en `[0.75, 1.25]`. Los votos reordenan casos con puntaje RRF parecido (vecinos en el ranking), pero no pueden llevar un caso muy lejos del fondo hasta arriba. Ejemplo medido: con `α=0.2`, 99 votos positivos dan factor 1.096; un caso en el rank 15 (score `10/75`) sube a la posición ~12, nunca al primer lugar.
- **Multiplicativo:** conserva proporcionalmente el orden base entre casos afectados y no afectados (los que quedan con factor 1.0 no pierden su posición relativa entre sí).
- **Constante de mínimo:** `search.MinVotosAjuste = 3`. Con menos de 3 votos el caso no se ajusta y las 2.ª y 3.er voto no mueven nada.
- **α:** `search.AlfaPorDefecto = 0.2`, `search.AlfaMaximo = 0.5`. Se lee de `CASTOR_VOTOS_ALFA`; fuera de rango (o inválida) cae al valor por defecto y queda en el log (`WARN CASTOR_VOTOS_ALFA fuera de rango…`), tanto en `VotosRankingEntorno` (nivel servidor) como en `search.Nuevo` (defensa en profundidad, silencio).
- Otra fórmula no se propuso; la sugerida cumplía las dos propiedades exigidas (suavizado y cota) y los cálculos de cota en `TestVotosCotaAlfa` la validan.
### Por qué primero RRF, después votos y al final el reranker

> **Nota (Corrección 1:** este orden cambió; ver §8.1. Ahora el ajuste se aplica después del reranker: sobre el puntaje del reranker si este corrió, o sobre el RRF si no.

1. **RRF primero:** los votos solo deben actuar sobre un grupo de candidatos ya fusionado ("que ya están entre los candidatos"); el puntaje base debe ser independiente de votos para compararse de forma estable con el abuso de votar.
2. **Votos en medio, antes del reranker:** el reranker recalcula el orden completo con otro criterio (documento completo vs. consulta). Si se aplicara después, anularía el ajuste por votos. Si se aplicara antes de RRF, no habría grupo sobre el cual ajustar.
3. **Reranker al final:** es el último criterio de relevancia (con `RerankTopN=30`, el grupo ajustable lo cubre de sobra). El ajuste por votos y el reranker se combinan dentro de un grupo compartido, pero la voz final del reranker es la última.

### Apagado por defecto

Sin `CASTOR_VOTOS_RANKING` (o `!= 1/true`) el motor ignora el proveedor (`search.Nuevo` limpia `Opciones.Votos`), el canal `votos` no aparece en la salida y el orden es **idéntico byte a byte** al resultado de RRF (verificado con dos servidores lado a lado que comparten una `votos.db`: ver «Verificación manual»).

## 2. Fallas y estado en `/health`

- Al abrir el servidor si `feedback.Abrir` falla, el ajuste de ranking **ni arranca** (log `WARN El ajuste de ranking por votes queda desactivado…`) y `/health` regresa `feedback.ranking=false`.
- Si el proveedor (votos.db) falla por búsqueda (bloqueo, corrupción, `busy_timeout`), `ajustarPorVotos` hace `return` sin cambiar el orden y la salida incluye `canales.votos: {usado:false, motivo:"votos no disponibles"}`. Ningún voto puede tumbar una búsqueda: es un solo `SELECT` agrupado sobre la conexión existente.
- `/health` bloque `feedback` ahora tiene `{"disponible", "ranking"}`: `ranking = RankingVotos (config.) && Disponible (escritura verificable en votos.db)`. Cambió el esquema OpenAPI (`api/openapi.yaml`) para aceptar la propiedad; test de contrato de `/health` actualizado.

## 3. Rendimiento

- **Una sola consulta a `votos.db` por búsqueda:** `feedback.Almacen.TotalesPorFingerprint(context, fingerprints)` hace `SELECT fingerprint, sum(funciono), sum(1-funciono) FROM votos WHERE fingerprint IN (?,…,?) GROUP BY fingerprint` — con `k≤20` eso son ≤20 parámetros y una lectura por búsqueda (índice implic: `fingerprint` en el `WHERE`, agrupado en memoria).
- No se consulta por caso ni por solución; no se toca ningún otro archivo que no sea la propia base de votos.
- Se usa para sumar contadores de votos por búsqueda, ya existía en B7 con una consulta; este cambio no la duplica.

## 4. Cambios (resumen)

| Archivo | Cambio |
|---|---|
| `internal/search/votos.go` | Nuevo: interfaz `VotosRanking`, constantes `MinVotosAjuste/AlfaPorDefecto/AlfaMaximo`, `ajustarPorVotos` (aplica la fórmula y reordena determinísticamente), `VotosRankingEntorno` (parseo de env con log de caídas). |
| `internal/search/search.go` | `Opciones.Votos/VotosActivar/VotosAlfa`; clamp de alfa en `Nuevo`; llamada `ajustarPorVotos` entre RRF y reranker (documentado en el código). |
| `internal/feedback/store.go` | `TotalesPorFingerprint`: consulta agrupada por fingerprint (una por búsqueda), devuelve `map[string]search.VotosCaso`; satisface `search.VotosRanking` (feedback→search, un solo sentido). |
| `internal/api/health.go` | `FeedbackSalud.Ranking` (bool, JSON campo nuevo). |
| `internal/api/handler.go` | `Opciones.RankingVotos`; `/health` pone `ranking = RankingVotos && votos.Disponible(ctx)`. |
| `cmd/servidor/main.go` | `VotosRankingEntorno`; la base de votos se abre **antes** de crear el motor (antes de este orden el ajuste quedaría cableado a un motor ya creado, que ignora los votos; registro del warn «ajuste desactivado» si `Abrir` falla); log de «configuración efectiva» con `votos_ranking`. |
| `internal/api/openapi.yaml` | propiedad `ranking` en `FeedbackSalud`. |
| `internal/api/feedback_test.go` | expectativas actualizadas a `"ranking":false`. |
| `internal/search/votos_test.go` |Nuevo: 6 pruebas nuevas (ver §5). |
| `internal/feedback/store_test.go` |TestTotalesPorFingerprint. |

## 5. Pruebas

Cada prueba cubre el caso que pide el encargo y **fallaría sin el cambio correspondiente** (dependen de `ajustarPorVotos` y del cable del servidor):

| Prueba (internal/search/votos_test.go) | Caso que cubre |
|---|---|
| `TestVotosApagadoMismoOrden` | Sin la variable: orden idéntico byte a byte (fixture de 5 casos; se comparan los JSON de casos, no de «canales» y «duración», que son marcas de tiempo). |
| `TestVotosEmpate` | Mismo puntaje RRF: con 10 votos positivos el votado pasa primero; como contraste, con 1 voto no reordena y con empate sin ajuste queda por ID ascendente. |
| `TestVotosCotaAlfa` | Caso rank 15 con 99 votos positivos: factor 1.096 no llega al primer lugar; sí sube algunas posiciones (máx rank ~12), pero nunca al top 1. |
| `TestVotosMinimo` | Con 1 o 2 votos (positivos o negativos) no reordena; con 5 positivos y α=0.5 sí lo hace, para descontar la fixture. |
| `TestVotosFallan` | Proveedor falla (base corrupta): la búsqueda responde igual (los casos en orden RRF) y `canales.votos.motivo = "votos no disponibles"`. |
| `TestAlfaFueraDeRango` | `-1`/`0.9` caen a 0.2 con log `fuera de rango`; `banana` a 0.2 con log `inválido`; `0.1` se respeta. y `Nuevo` clampa `Opciones.VotosAlfa=7` → 0.2. |
| (feedback) `TestTotalesPorFingerprint` | Consulta agrupada: suma por fingerprint, 0 filas no rompen nada y la interfaz `search.VotosRanking` de inmediato. |

### Salida completa

- **Antes (HEAD):** `116` top-level `func Test*`
- **Después:** `123` (116 + 6 en `search/votos_test.go` + 1 en `feedback/store_test.go`)
- `go test -tags sqlite_fts5 ./...` recogido:

```
ok  orchestor/buscador/cmd/buscar
ok  orchestor/buscador/cmd/servidor
ok  orchestor/buscador/cmd/votos
ok  orchestor/buscador/internal/api
ok  orchestor/buscador/internal/benchmark
ok  orchestor/buscador/internal/db
ok  orchestor/buscador/internal/embeddings
ok  orchestor/buscador/internal/enrich
ok  orchestor/buscador/internal/exporter
ok  orchestor/buscador/internal/feedback
ok  orchestor/buscador/internal/ollama
ok  orchestor/buscador/internal/rerank
ok  orchestor/buscador/internal/search
ok  orchestor/buscador/internal/vision
FAIL (ninguna)
```

- Con `-race` sobre los paquetes afectados: `ok` en `search`, `feedback`, `api`, `servidor`.
- `go vet -tags sqlite_fts5 ./...` limpio (sin salida).

## 6. Verificación manual (curl, servidor de prueba)

No se tocó `votos.db` real: se copió `castor-busqueda.db` (41 MB) a `/tmp/estorbo-fix/castor.db` y la base de votos `votos-temp.db` se creó vacía por el servidor mismo.

```
# servidor sin semántica (sin Ollama), otro puerto
CASTOR_VOTOS_DB=/tmp/estorbo-fix/votos-temp.db CASTOR_VOTOS_RANKING=1 \
  servidor -db castor.db -escuchar 127.0.0.1:8181 -sin-semantica

# 1) orden ANTES (sin votos aún; canal votos marcado "ajuste por votos" pero sin votos)
curl -s -X POST :8181/search -d '{"texto":"no se puede leer la base de datos","k":5}'
→ [3173, 2270, 1392, 1415, 1726]   nivel  /  health: {'disponible': True, 'ranking': True}

# 2) 5 votos positivos (votantes distintos por cookie) para la solución
#    'aa674d4d-…' del caso en el TERCER lugar (id 1392, migration Prisma P3006)
5× curl :8181/feedback … {"solucion_id":"aa674d4d…","fingerprint":"62bb…","funciono":true} → 200

# 3) orden DESPUÉS
→ [1392, 3173, 2270, 1415, 1726]    canal votos: {'usado': True, 'motivo':'ajuste por votos', 'resultados': 5}
# score del caso 1392: 0.03175 → 0.03401 = 0.03175 × (1 + 0.2·((5+1)/(5+2) − 0.5)) ¡exacto!
```

Control contra el apagado (dos servidores sobre la misma `votos.db`, uno con la variable, otro sin ella, consultando ambas):

```
CASTOR_VOTOS_RANKING=1 → [3173, 2270, 1392, 1415, 1726]
sin variable          → [3173, 2270, 1392, 1415, 1726]
ORDEN idéntico sin la variable ✓ ; /health sin variable: {"disponible":true,"ranking":false}
```

(Con la variable: el caso votado sube del 3.er lugar al 1.º. Sin la variable: RRF no se ve alterado por los votos; el único cambio en la respuesta es los contadores `confirmations`, responsabilidad preexistente de B7.)

## 7. Detalles a notar

- **Determinismo:** tras el ajuste se reordena con el mismo criterio determinista de RRF (score desc; empate → ID asc).
- **Canales:** el estado del ajuste se expone como `canales.votos` (con `usado`, `motivo`, `resultados` y duración), coherente con los 4 canales existentes; el encargo no pedía valor de campo; se alimenta del canal ya existente «internal feedback».
- **No mando en `buscar` CLI ni cambios de comportamiento fuera de `buscador/`.**
- No se hizo commit ni push. La base REAL `votos.db` nunca se abrió ni se copió (solo una base temporal, que registra votos con cookies ficticias de prueba).

## 8. Corrección 1

Dos problemas de la auditoría (y una mejora de tiempo) corregidos. Diff actualizado en `/Users/osariii/Documents/ORCHESTOR_B11/b11.diff`; pruebas 123 → 129, todas en verde (`-tags sqlite_fts5`, `-race` en los paquetes afectados, `go vet` limpio).

### 8.1 Con el reranker activo, los votos no hacían nada

`rerank.go` reordena todo el grupo con su propio puntaje, así que el ajuste aplicado antes del reranker sobrevivía solo como desempate (en producción el reranker está siempre encendido). Corrección:

- `rerank` ahora guarda los puntajes que asignó (en el orden de salida) en un campo no serializado de `Resultado` (`puntajesReranker`).
- El ajuste se llama **después** del reranker y decide su base con `canales.reranker.usado`:
  - **Reranker corrió:** se aplica el mismo factor acotado sobre el puntaje del reranker, solo dentro del bloque que reordenó (`RerankTopN`); el bloque se reordena por el puntaje ajustado (empate → ID ascendente, estable).
  - **Reranker no corrió** (apagado, falla, timeout): se aplica sobre el puntaje RRF de toda la lista, como antes.
- Se aplica **una sola vez** en cada búsqueda por caso: los casos del bloque del reranker quedan con factor sobre el puntaje del reranker; los de la cola (más allá de `RerankTopN`) conservan su score RRF sin tocar.

**Puntajes negativos:** algunos rerankers devuelven logits. Multiplicar un puntaje negativo invierte el sentido del ajuste (un factor > 1 lo empeora). Elección: se normaliza con la sigmoidal — `p = sig(score)` → `p' = clamp(p·factor)` → `score' = logit(p')`. El sentido se conserva siempre (más votos positivos → más arriba) y el efecto sigue acotado: con `|logit|` grande la sigmoidal satura y el ajuste no mueve nada, como en RRF los casos muy separados no se cruzan. Verificado con un reranker falso que devuelve logits `2 / −2`: el líder sin votos se mantiene primero aunque el votado tenga 99 positivos (`TestVotosRerankerLiderSinVotos`).

Pruebas nuevas (`internal/search/votos_test.go`):
| Prueba | Qué comprueba |
|---|---|
| `TestVotosRerankerEmpate` | Reranker con puntajes iguales: con 10 positivos el votado primero; sin votos, queda como lo deja RRF. |
| `TestVotosRerankerLiderSinVotos` | Reranker da puntaje mucho mayor a un caso sin votos (logits `2/−2`): ese caso sigue primero. |
| `TestVotosRerankerNoDobleAjuste` | Puntaje final = `logit(sig(0)·factor)` exacto tras **una** aplicación; el caso sin votos conserva su RRF intacto. |

### 8.2 Mutaciones que sobrevivían

- **Quitar el suavizado** (`positivos/total`): `TestVotosFactorExactoSuavizado` fija el factor exacto con 3 positivos y 0 negativos — el puntaje final debe ser `RRF·(1 + α·(4/5 − 0.5))` y quedar a ≥ 5·10⁻⁴ del valor de la mutación (`RRF·1.1`).
- **`/health` con `Ranking = h.rankingVotos` sin `&& Disponible`**: `TestHealthRankingRequiereBaseDisponible` (en `internal/api/feedback_test.go`) con la base de votos cerrada y el ajuste activo exige `"feedback":{"disponible":false,"ranking":false}`, y con la base operativa exige `ranking: true`.
- (Tercera mutación, quitar `opt.Votos = nil` en `Nuevo`, queda sin prueba dedicada: es redundante con el chequeo de `VotosActivar && Votos != nil` en `Buscar`.)

### 8.3 Espera acotada de votos.db

La conexión de la base de votos usa `busy_timeout=3000`; con `votos.db` bloqueada, cada búsqueda podía esperar hasta 3 s. La lectura del ranking ahora va con un contexto propio de `search.TiempoEsperaVotos = 150 ms` (constante con nombre); si vence, `ajustarPorVotos` marca `canales.votos: {usado:false, motivo:"votos no disponibles"}` y la búsqueda sigue.

Prueba de ruta completa con base bloqueada (`internal/feedback/votos_ranking_test.go`, `TestBusquedaConVotosBloqueados`): la única conexión del pool se retiene (equivalente a la base ocupada), se busca contra un fixture y se comprueba que la búsqueda responde sin ajuste en menos de `150 ms + 750 ms` (muy por debajo de los 3 s) y que, al liberar la conexión, la misma consulta aplica el ajuste. Impide al mismo tiempo el retroceso del límite (`150 ms` → `0`) por la cota inferior.

### Verificación manual (con reranker falso)

Reranker de prueba local en `127.0.0.1:8199` (responde siempre `relevance_score: 0.0`, empate total), servidor con `-sin-semantica -reranker http://127.0.0.1:8199/v1/rerank`, bases temporales; sin tocar la PC ni la base real de votos:

```
ANTES de votos (reranker con empate): canal votos {usado, motivo "ajuste por votos (sin efecto)"}
→ [3173, 2270, 1392, 1415, 1726]  (scores RRF intactos)

5 votos "funcionó" a la solución del caso 1392 (3.º lugar del reranker) → 5×200

DESPUÉS: canal votos {usado, motivo "ajuste por votos (reranker)"}
→ [1392, 3173, 2270, 1415, 1726]
score de 1392: 0.0 → 0.143101 = logit(sig(0)·(1 + 0.2·((5+1)/(5+2) − 0.5)))  ¡exacto, una sola aplicación!
```

Control con `CASTOR_VOTOS_RANKING` sin definir (mismo reranker falso activo): orden `[3173, 2270, 1392, 1415, 1726]` — idéntico al orden del reranker sin votos — y `/health` muestra `{"disponible":true,"ranking":false}`.

### Resumen de archivos de la corrección

| Archivo | Cambio |
|---|---|
| `internal/search/votos.go` | `TiempoEsperaVotos` (150 ms); contexto corto para la consulta; el ajuste elige base según `canales.reranker.usado`; `ajustarRRF` / `ajustarReranker` (sigmoidal+logit con límites); `factores`; motivo «ajuste por votos (reranker)». |
| `internal/search/search.go` | `Resultado.puntajesReranker` (no serializado); la llamada al ajuste pasa después del reranker (se aplica una vez). |
| `internal/search/rerank.go` | Guarda los puntajes ordenados del reranker en `Resultado`. |
| `internal/search/votos_test.go` | 4 pruebas nuevas (8.1 y 8.2). |
| `internal/api/feedback_test.go` | `TestHealthRankingRequiereBaseDisponible`. |
| `internal/feedback/votos_ranking_test.go` | `TestBusquedaConVotosBloqueados` (150 ms con base bloqueada). |

Salida de `go test -tags sqlite_fts5 ./...`: 14 paquetes `ok`, ninguno `FAIL`. Pruebas: 123 → 129.
