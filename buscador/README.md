# Buscador de Castor

Motor local de búsqueda de errores: SQLite con FTS5 y sqlite-vec, embeddings de Ollama
y reranker opcional en la LAN. Incluye servidor HTTP e interfaz estática embebida.
La biblioteca exportada es una copia: las búsquedas y el benchmark no escriben en Supabase.
La exportación usa exclusivamente SELECT mediante el MCP configurado.

## Canales y capturas

```mermaid
flowchart LR
    Captura --> Vision[Ollama: extraer texto]
    Vision --> Revision[Usuario revisa el texto]
    Revision --> Consulta
    Consulta --> Exacto[Códigos y fingerprint]
    Consulta --> Lexico[FTS5: stopwords y AND primero]
    Consulta --> Semantico[Ollama bge-m3 y sqlite-vec]
    Exacto --> Fusion[RRF: pesos 10/2/1]
    Lexico --> Fusion
    Semantico --> Fusion
    Fusion --> Reranker[Reranker opcional: primeros 30]
    Reranker --> Resultados
```

Las capturas no disparan búsquedas automáticamente: el texto se puede corregir primero.
Si un canal o el reranker falla, se conservan los resultados de los otros canales.
La biblioteca `search.Nuevo` mantiene sus valores compatibles; las CLI de búsqueda y
servidor activan BGE, stopwords y AND primero.

## Requisitos

- macOS con Go 1.22+ (el módulo declara 1.22.5), CGO y compilador C/Clang.
  En esta Mac, Go se administra con MacPorts, no con Homebrew.
- Ollama accesible en la misma máquina o la LAN, con `bge-m3` descargado.
  `nomic-embed-text` es necesario para generar o buscar con ese perfil.
- Opcional: `llama-server` con un GGUF de `bge-reranker-v2-m3`, en `/v1/rerank`.
  Usa `-b 2048 -ub 2048` en su arranque para admitir documentos más largos.
- Para capturas: `qwen2.5vl:7b` en el mismo Ollama. Si falta, el buscador de texto
  sigue funcionando; la lectura de capturas devuelve 503.
- Para exportar: configuración MCP `castor-supabase` en
  `~/.gemini/config/mcp_config.json`, con `serverUrl` y `Authorization`.

El operador prepara los modelos en la máquina de Ollama:

```sh
ollama pull bge-m3
ollama pull nomic-embed-text
ollama pull qwen2.5vl:7b
```

Por ejemplo, conserva los argumentos habituales de tu reranker y aumenta ambos lotes:

```sh
llama-server -m /ruta/bge-reranker-v2-m3.gguf --reranking --host 0.0.0.0 --port 11435 -b 2048 -ub 2048
```

Ollama y llama-server deben estar accesibles desde esta Mac por la LAN. El servidor
de Castor escucha sólo en loopback; no se publica en la red.

## Preparar la biblioteca y arrancar

Desde `buscador/`:

```sh
make build
bin/exportar -salida castor-busqueda.db -forzar
bin/enriquecer -db castor-busqueda.db -descripciones datos/descripciones-es.jsonl
bin/embeddings -db castor-busqueda.db -ollama http://192.168.1.145:11434 -modelo nomic-embed-text
bin/embeddings -db castor-busqueda.db -ollama http://192.168.1.145:11434 -modelo bge-m3
CASTOR_OLLAMA=http://192.168.1.145:11434 CASTOR_RERANKER=http://192.168.1.145:11435/v1/rerank bin/servidor
```

Abre `http://127.0.0.1:8080/`. La exportación con `-forzar` reemplaza la base completa:
repite el enriquecimiento y la generación de embeddings después de volver a exportar.
El enriquecimiento es idempotente; al repetirse, reemplaza la descripción ES anterior.
Los embeddings se reanudan por modelo y hash del texto, con transacciones por lote.

Para mantener los modelos cargados sin límite de inactividad:

```sh
CASTOR_OLLAMA_KEEP_ALIVE=-1 CASTOR_OLLAMA=http://192.168.1.145:11434 bin/servidor
```

El valor predeterminado es `30m`, enviado en cada `/api/embed` y `/api/chat`.
El servidor calienta el modelo de búsqueda y un documento del reranker en segundo
plano, sin bloquear el arranque. Si falla, registra el resultado y sigue atendiendo.
No calienta la visión. `-sin-semantica` omite el calentamiento de embeddings.

Para apagar la función de capturas explícitamente:

```sh
CASTOR_VISION_MODELO= bin/servidor
```

En ese caso `/health` no incluye `vision` y la interfaz oculta esa función.

## Flags y variables de entorno

`/search` incluye `similitud` por caso (coseno del canal semántico, `null` si provino sólo de exacto o léxico), `puntaje_reranker` por caso (`null` si no se usó), `orden`
(`reranker`, `rrf` o `votos`), `confianza` (`nivel`, `motivo`, `margen`),
`similitud_top1` (coseno del mejor caso del canal semántico, `null` si no se ejecutó
o no devolvió candidatos) y `hay_caso` (`true` cuando `similitud_top1 >= CASTOR_SIMILITUD_MIN`, por defecto `0.62`, haya o no reranker; `false` si es menor o no hay embeddings). La confianza usa los logits del reranker bge-reranker-v2-m3
cuando está activo: alta desde 4.22 y con margen mínimo 1.0; media sobre 1.56 y margen
mínimo 0.1; en otro caso, baja. Sin reranker (modo degradado), la confianza se evalúa
a partir de `similitud_top1` con el umbral `CASTOR_SIMILITUD_MIN` (0.62 por defecto):
por debajo se informa nivel `ninguna` con motivo `sin caso parecido`; alcanzando el umbral,
nivel `baja` con motivo `sin puntaje de reranker calibrado`. Sin resultados, ninguna.
Son umbrales iniciales de la medición del 2026-11-09, no una garantía:
la biblioteca tuvo mínimo 1.04 y mediana 4.22, mientras que consultas fuera de
biblioteca tuvieron máximo 1.56 y mediana -2.65. `CASTOR_CONFIANZA_ALTA`,
`CASTOR_CONFIANZA_MEDIA`, `CASTOR_CONFIANZA_MARGEN_ALTA`,
`CASTOR_CONFIANZA_MARGEN_MEDIA` y `CASTOR_SIMILITUD_MIN` permiten configurarlos.

La normalización de consulta está apagada por defecto. `CASTOR_NORMALIZAR_CONSULTA=1`
quita rutas de archivos, URL `file://` y ubicaciones `:línea:columna` antes de
buscar (incluidos embeddings y reranker). Debe mantenerse apagada hasta comparar
el acierto del benchmark con la biblioteca y el conjunto de consultas de producción.

El flag gana a la variable de entorno. Una variable `CASTOR_VISION_MODELO` definida
como vacía apaga la visión; `-vision-modelo ''` hace lo mismo. El reranker vacío está apagado.
`--version` funciona en los seis comandos y termina antes de abrir bases o servicios.

| Comando | Flag | Variable de entorno | Predeterminado / función |
|---|---|---|---|
| exportar, enriquecer, embeddings, buscar, servidor, castor-cuentas | `--version` | — | Versión inyectada al compilar; `dev` con `go run` |
| exportar | `-salida` | — | `castor-busqueda.db` |
| exportar | `-forzar` | — | false; reemplaza el destino existente |
| exportar | `-mcp-config` | — | `~/.gemini/config/mcp_config.json` |
| enriquecer | `-db` | — | `castor-busqueda.db` |
| enriquecer | `-descripciones` | — | `datos/descripciones-es.jsonl` |
| embeddings | `-db` | — | `castor-busqueda.db` |
| embeddings | `-ollama` | — | `http://127.0.0.1:11434` |
| embeddings | `-modelo` | — | `nomic-embed-text`; también admite `bge-m3` |
| embeddings | `-lote` | — | 32; entre 1 y 256 |
| embeddings | `-timeout` | — | `60s` por solicitud |
| embeddings | `-limite` | — | 0; sin límite de casos |
| buscar | `-db` | — | `castor-busqueda.db` |
| buscar | `-q` | — | Texto de consulta, obligatorio para buscar |
| buscar | `-k` | — | 5; se ajusta al intervalo 1–20 |
| buscar | `-ollama` | — | `http://127.0.0.1:11434` |
| buscar | `-modelo` | — | `bge-m3` |
| buscar | `-reranker` | `CASTOR_RERANKER` | Vacío; URL del endpoint `/v1/rerank` |
| buscar | `-sin-semantica` | — | false |
| buscar | `-timeout` | — | `5s`, límite total de búsqueda |
| servidor | `-db` | `CASTOR_DB` | `castor-busqueda.db` |
| servidor | `-ollama` | `CASTOR_OLLAMA` | `http://127.0.0.1:11434` |
| servidor | `-escuchar` | `CASTOR_ESCUCHAR` | `127.0.0.1:8080`; localhost, IP local o IP de Tailscale |
| servidor, castor-cuentas | `-cuentas-db` | `CASTOR_CUENTAS_DB` | `castor-cuentas.db`; base SQLite de usuarios y registros |
| servidor | `-auth` | `CASTOR_AUTH` | `on`; si es `off` en loopback sin usuarios activa modo compatibilidad |
| servidor | `-modelo` | — | `bge-m3` |
| servidor | `-reranker` | `CASTOR_RERANKER` | Vacío; URL del endpoint `/v1/rerank` |
| servidor, votos | — | `CASTOR_VOTOS_DB` | Sin valor deshabilita votos; ruta a una SQLite aparte, por ejemplo `votos.db` |
| servidor | `-sin-semantica` | — | false |
| servidor | `-max-concurrentes` | — | 16 búsquedas o votos; capturas usan su propio límite fijo de 2 |
| servidor | `-vision-modelo` | `CASTOR_VISION_MODELO` | `qwen2.5vl:7b`; vacío apaga capturas |
| servidor | — | `CASTOR_VISION_TIMEOUT` | `75s`; duración positiva para la solicitud de visión a Ollama, incluida la carga |
| servidor | — | `CASTOR_VISION_NUM_CTX` | `3072`; entero positivo, se envía como `options.num_ctx` |
| embeddings, buscar, servidor, benchmark | `-ollama-keep-alive` | `CASTOR_OLLAMA_KEEP_ALIVE` | `30m`; duración de Go o `-1` |
| benchmark, desde fuentes | `-db` | — | `castor-busqueda.db`, sólo lectura |
| buscar, servidor | `-umbral-reranker` | `CASTOR_UMBRAL_RERANKER` | `-2.5`; si el mejor puntaje del reranker queda debajo, la respuesta trae `sin_coincidencia: true` (los casos se devuelven igual); `off` lo desactiva. Calibrado el 2026-11-11 con 30 consultas con respuesta (30/30 conservadas) y 24 sin respuesta (21/24 rechazadas) |
| benchmark | `-consultas` | — | `benchmark/consultas-v1.yaml`; puede usarse v2 |
| benchmark | `-ollama` | — | `http://127.0.0.1:11434` |
| benchmark | `-reranker` | — | `http://127.0.0.1:11435/v1/rerank` |
| benchmark | `-salida` | — | `benchmark/salida` |
| benchmark | `-k` | — | 5; recupera al menos 10 para MRR@10 |
| benchmark | `-repeticiones` | — | 3 |
| benchmark | `-configs` | — | `todas`, o nombres separados por comas |
| benchmark | `-incluir-revisar` | — | false; omite las consultas marcadas para revisar |
| make | — | `VERSION` | `git describe --tags --always --dirty`; se puede pasar `make VERSION=...` |

Los perfiles admitidos son `nomic-embed-text` (768 dimensiones y prefijos de búsqueda)
y `bge-m3` (1024 dimensiones, sin prefijos). Sus vectores y metadatos se mantienen separados.
Desde las fuentes, los detalles del benchmark están en `benchmark/README.md`.

## API

Contrato completo: [api/openapi.yaml](api/openapi.yaml).

| Ruta | Uso |
|---|---|
| `GET /` | Interfaz web embebida al compilar |
| `POST /search` | JSON `{texto, k?}`; máximo 16 KiB y 2000 caracteres; timeout de 5 s; incluye `similitud` por caso y `hay_caso` |
| `POST /imagen/texto` | Un solo campo multipart `imagen`; PNG/JPEG/WebP por bytes, hasta 5 MiB y 4096×4096; timeout de 75 s por defecto |
| `POST /feedback` | JSON `{solucion_id, fingerprint, funciono}`; voto anónimo con cookie, hasta 16 KiB |
| `GET /health` | Estado de la base, versión, Ollama, reranker y visión opcionales; siempre `feedback.disponible` |
| `POST /sesiones` | Registra una sesión `castor.sesion/v1` (Bearer obligatorio); 201 si es nueva, 200 si ya existía (idempotente), 400 si no es válida |
| `GET /sesiones` | Lista las sesiones de la cuenta (`?estado=pendiente` para la bandeja de entrada); devuelve `{"sesiones": [...]}` |
| `GET /sesiones/{id}` | Detalle de la sesión: `{sesion, estado, recibida, proyecto_id}` |
| `POST /sesiones/{id}/aceptar` | Crea el proyecto vinculado y marca la sesión como `aceptada` |
| `POST /sesiones/{id}/descartar` | Marca la sesión como `descartada` |
| `GET /proyectos` | Lista los proyectos de la cuenta; devuelve `{"proyectos": [...]}` |
| `GET /proyectos/{id}` | Obtiene el proyecto por identificador (`sesion_id`, `nombre`, `cliente`, `dispositivo_id`, `creado`, `etapas`, `tareas`) |
| `POST /dispositivos/latido` | Registra el equipo `{id, nombre, sistema}` o actualiza su `ultimo_latido` |
| `GET /dispositivos` | Lista los dispositivos de la cuenta con `en_linea: true` si el último latido tiene menos de 120 s |

```sh
curl -sS -H 'Content-Type: application/json' -d '{"texto":"La base de datos no conecta","k":5}' http://127.0.0.1:8080/search
curl -sS -F 'imagen=@captura.png' http://127.0.0.1:8080/imagen/texto
curl -sS http://127.0.0.1:8080/health
```

La captura devuelve `{texto, sin_error, modelo, duracion_ms}`. Si no hay error visible,
`texto` es vacío y `sin_error` es true. El texto se limpia de vallas de código y se
recorta a 2000 caracteres. Errores: 400 (formulario/imagen/dimensiones), 413 (tamaño),
415 (tipo), 503 (modelo apagado/caído o capacidad llena) y 504 (timeout).
Un semáforo lleno devuelve `Retry-After: 5` para capturas y `1` para búsquedas y votos.

Los sondeos de servicios se cachean 30 s. La caída de visión no degrada el estado
general; la del reranker configurado sí lo degrada. La base inaccesible devuelve 503.
El apagado con SIGINT o SIGTERM deja terminar solicitudes durante un máximo de 10 s.
La solicitud de visión tiene un timeout propio de 75 s (`CASTOR_VISION_TIMEOUT`).
El contexto HTTP cancela Ollama cuando el cliente se desconecta. El 504 explica
que el modelo pudo estar cargándose y sugiere reintentar en unos segundos.
`CASTOR_VISION_NUM_CTX=3072` cubre aproximadamente 1100 tokens de entrada y
1500 de salida, con menor KV cache. No se precalienta visión al arrancar, para
conservar `bge-m3` en VRAM. Ambas variables se validan al iniciar el servidor.
La escritura HTTP permite el mayor de 45 s o el timeout de visión más 15 s
(90 s por defecto) para cubrir la carga y lectura de una captura;
ReadHeaderTimeout es 5 s, ReadTimeout 10 s e IdleTimeout 60 s.

### `sin_coincidencia` y `hay_caso`: cuándo usar cada señal

Ambas conviven en la respuesta de `/search`; son señales distintas y no se reemplazan entre sí (decisión conservadora, sin cambiar contratos):

| Señal | Origen | Qué responde | Quién la usa |
|---|---|---|---|
| `sin_coincidencia` | Mejor puntaje del reranker `< -umbral-reranker` (`-2.5`). Solo existe con reranker activo | «¿El reranker cree que ningún resultado responde la pregunta?» Es un juicio de relevancia sobre el texto | La web (`web/`): muestra el aviso de «sin coincidencia» |
| `hay_caso` | `similitud_top1 >= CASTOR_SIMILITUD_MIN` (`0.62`), coseno del canal semántico. Con o sin reranker | «¿Hay al menos un caso suficientemente parecido por significado?» | La app Castor: decide si propone un caso similar |

Regla práctica: con reranker disponible, `sin_coincidencia` es la más fiable para decir «no hay respuesta»; `hay_caso` es la única que funciona sin reranker, pero puede dar `false` si no hay embeddings aunque el canal léxico haya encontrado algo. Pendiente de producto (a confirmar por el usuario): si la web debe migrar a `hay_caso` o mantener ambas.

## Votos «¿Te sirvió?»

El feedback está deshabilitado sin `CASTOR_VOTOS_DB`. Para activarlo:

```sh
CASTOR_VOTOS_DB="$PWD/votos.db" bin/servidor -db castor-busqueda.db
```

`votos.db` es una SQLite independiente con WAL y versión en `PRAGMA user_version`.
No debe apuntar a la base de búsqueda: ésta se mantiene en sólo lectura y puede
reemplazarse durante la actualización nocturna sin perder los votos.
Si los votos no se pueden escribir, `/feedback` responde 503 y `/health` informa
`feedback.disponible: false`. Su fallo de lectura no impide buscar: se conservan
los contadores exportados y se registra sólo un aviso genérico.

```sh
curl -sS -b cookies.txt -c cookies.txt -H 'Content-Type: application/json' \
  -d '{"solucion_id":"s123","fingerprint":"<fingerprint del caso>","funciono":true}' \
  http://127.0.0.1:8080/feedback
CASTOR_VOTOS_DB="$PWD/votos.db" bin/votos exportar --salida votos.jsonl
```

Usa el `id` de la solución devuelto por `/search`, no su `rid`. Un voto positivo
suma a `confirmations` y uno negativo a `failures`; la respuesta devuelve los
totales exportados más locales. `/search` suma con una consulta agrupada y ordena
las soluciones por `confirmations - failures`, con desempate por `rid`.
El ranking de los casos permanece igual.

La cookie `castor_votante` contiene 128 bits aleatorios, dura un año y usa
`HttpOnly`, `SameSite=Strict` y `Path=/` (también `Secure` sobre TLS). En la base
sólo se guarda SHA-256 de la sal local más la cookie; la sal se genera una vez y
se conserva en `votos.db`. No se guarda ni se registra la cookie en claro, la IP,
el user agent o la consulta. La IP sólo se usa en el limitador en memoria;
reiniciar el servidor reinicia esos límites. No se acepta `X-Forwarded-For`.
Borrar la cookie crea otro votante anónimo; no es una identidad autenticada.

Errores: 400 (JSON/campos/tipos), 403 (Origin ajeno), 404 (solución o fingerprint),
409 (ya votó esa cookie por esa solución), 413 (cuerpo), 415 (requiere JSON),
429 (más de 10 votos/minuto por votante o por IP, con `Retry-After`) y
503 (apagado, base inaccesible o semáforo lleno). El exportador abre sólo para
lectura, no sobrescribe una salida existente y emite únicamente `solucion_id`,
`fingerprint`, `funciono` y `creado_utc`, sin el identificador del votante.

## Cuentas de usuario y registro de pruebas

Para registrar pruebas por colaborador o amigo y autenticar peticiones en red (por ejemplo sobre Tailscale), Castor incluye gestión de cuentas en SQLite (`castor-cuentas.db`), tokens aleatorios de 256 bits (guardados exclusivamente como hash SHA-256) y registro automático en búfer asíncrono.

Para detalles de CLI, configuración en Tailscale y contrato cliente, consulte [LEEME.md](LEEME.md).

## Calidad medida

El benchmark del auditor con 83 consultas pasó de **0.64 a 0.95 en Hit@3** y de
**0.39 a 0.95 en español**, combinando `bge-m3`, reranker y descripciones ES.
Con esa configuración se midió aproximadamente p50 291 ms y p95 375 ms.
Son mediciones de la Fase 5 en la PC de la LAN, no resultados de los fixtures de pruebas.

## Seguridad y privacidad

- Castor escucha sólo en loopback. CORS admite exclusivamente orígenes HTTP exactos
  localhost, 127.0.0.1 y ::1, con o sin puerto; sin comodines ni credenciales.
- La CSP es `default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'; connect-src 'self'; frame-ancestors 'none'`.
  También se envían `nosniff` y `Referrer-Policy: no-referrer`.
- Las búsquedas registran longitud y hash SHA-256 truncado, nunca su texto.
  Las capturas registran sólo metadatos de tamaño, tipo, dimensiones, duración y estado,
  además de método, ruta e identificador; no se registra el texto extraído ni la imagen.
- Las imágenes se procesan sólo en memoria, con validación del archivo completo tras
  comprobar dimensiones, y viajan únicamente al Ollama configurado. No hay redirecciones.
- Las URL de servicios rechazan credenciales, query y rutas inesperadas.
  La LAN de Ollama es una conexión entre Castor y el modelo, no una conexión directa del navegador.
- La base local y la configuración MCP quedan fuera del paquete de release.

## Compilar, verificar y distribuir

```sh
make test
make vet
make build
make release
```

`make build` coloca exportar, enriquecer, embeddings, buscar, servidor y votos en `bin/`.
`make release` compila los mismos seis para **darwin-amd64**, con CGO,
`-trimpath` y `-ldflags "-s -w -X main.version=$(VERSION)"`.
El destino es `dist/castor-buscador-<VERSION>-darwin-amd64/`, más su `.tar.gz`.
Incluye binarios, este README, `api/openapi.yaml`, `datos/descripciones-es.jsonl`
y `SHA256SUMS`. Desde ese directorio ejecuta `./servidor`, etc., sin el prefijo `bin/`.

```sh
./servidor --version
shasum -a 256 -c SHA256SUMS
```

La versión de `/health` coincide con la del binario. Las fuentes con `go run` reportan `dev`.
La release se construye en macOS con compilador C para amd64. `make clean` elimina
sólo `bin/` y `dist/`; no borra bases. `make benchmark` compila el comando adicional a
`bin/benchmark`, que no forma parte de la distribución de los seis comandos.

## Problemas comunes

- **Ollama caído o modelo ausente:** revisa URL, `/api/tags` y los modelos descargados.
  Las búsquedas conservan exacto y léxico. Las capturas responden 503; la visión apagada
  no aparece en `/health`.
- **Reranker: `too large`:** usa `-b 2048 -ub 2048` en llama-server. Castor limita los
  documentos a 700 runas y reintenta una sola vez a 350 ante HTTP 500 con `too large`,
  dentro del mismo timeout de 3 s. Si falla, conserva el orden RRF.
- **Primera búsqueda lenta tras una pausa:** revisa `keep_alive` (`30m` por defecto,
  `-1` sin descarga por inactividad) y los logs de calentamiento. Reiniciar Ollama
  requiere volver a cargar los modelos; la visión sólo se carga cuando se utiliza.
- **Esquema v2 contra v3:** no hay migraciones. Vuelve a exportar con `-forzar`,
  enriquece y genera ambos perfiles. La v3 tiene dos tablas vectoriales y metadatos
  por `(caso_id, modelo)`.
