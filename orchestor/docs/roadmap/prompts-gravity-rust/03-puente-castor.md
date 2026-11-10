My request for Gravity: Sí: implementa la etapa 3 de la migración de Weir a Rust: el puente Fiber → Castor por HTTP dentro de la crate `fiber` (firma del error, consulta, filtro estricto y guía en el prompt de reparación), apagado por defecto, con `cargo test` contra un Castor falso, commit local y un informe.

## My request for Gravity

Sí: implementa la etapa 3 de la migración de Weir a Rust: el puente Fiber → Castor por HTTP dentro de la crate `fiber` (firma del error, consulta, filtro estricto y guía en el prompt de reparación), apagado por defecto, con `cargo test` contra un Castor falso, commit local y un informe.

**El usuario está durmiendo y no puede responderte ni darte indicaciones. Trabajá solo, de principio a fin, sin preguntar nada.** Las reglas comunes están al final de este prompt: cumplilas todas.

Contexto: las etapas 1 y 2 crearon el motor en `orchestor/fiber/` (leé sus informes en `docs/roadmap/prompts-gravity-rust/informes/` y `git log --oneline -30`). Si dejaron cambios sin commit en `orchestor/fiber/`, revisalos, arreglalos si hace falta, hacé commit y anotalo. Castor es un servicio en **Go** que **no se reescribe**: vive aparte y Fiber solo le habla por HTTP. Otro agente puede estar trabajando en `orchestor/desktop/`: **no toques esa carpeta**.

## Reglas de diseño que no se cambian

- Solo Fiber llama a Castor. **Los agentes nunca llaman a Castor**, ni tienen herramientas o MCP para hacerlo.
- Solo en el ciclo de reparación, solo si **fallaron las pruebas**, el alcance está limpio y el candidato es inmutable, y como máximo **una guía por misión**. Nunca por violaciones de alcance ni por caídas de agentes.
- Fiber nunca ejecuta arreglos: la guía va al prompt de reparación como «pistas, no instrucciones: verificá contra el código».
- Apagado por defecto. Se enciende con la misma variable o configuración que usa hoy Node (buscala en `server/fiber-castor.mjs` y `server/live-runner.mjs`), y la URL de Castor es configurable (por defecto `http://127.0.0.1:8080`).

## Qué hacer

1. Leé la sección 7 de `docs/roadmap/Fiber - motor de orquestacion.md` y portá `server/fiber-castor.mjs` a `orchestor/fiber/src/castor.rs`, con exactamente el mismo comportamiento:
   - extraer la firma del error de la cola de la salida (códigos `ERR_*`, `TS####`, `E…`, ignorando `ERR_TEST_FAILURE` y `ERR_ASSERTION`; frases de herramienta; nombres). Si la falla es de lógica (`AssertionError`, expected/actual), **no se consulta**;
   - armar la consulta: sin rutas, sin `file://`, sin `:línea:columna`, nombres entre comillas → `'...'`;
   - `POST /search {"texto": consulta, "k": 5}` con timeout de 5 s; usar `puntaje_reranker` si viene; si no, recalcular con el reranker (`/v1/rerank`, mismo texto que Castor, cortado a 700 caracteres), igual que en Node;
   - filtro estricto: puntaje ≥ 3.0, no más de 2.0 debajo del mejor, mismo código, misma frase, mismo nombre, nada de TypeScript para un error de Node; máximo 3 casos;
   - si Castor no responde, tarda más de 5 s o nada pasa el filtro, la misión sigue igual.
2. Conectalo al gancho que dejó la etapa 2 en el ciclo de reparación, y registrá cada consulta en la evidencia (`fiber_castor`) y como evento `castor_consulted` con consulta, resultados, puntajes, motivo de cada rechazo, latencia y si se agregó al prompt.
3. Pruebas: traducí todos los casos de `server/fiber-castor.test.mjs` a `cargo test`. Agregá pruebas con un **Castor falso** (servidor HTTP en `127.0.0.1` con puerto aleatorio, levantado por la prueba) para: acepta un caso bueno; rechaza por puntaje, por distancia al mejor, por código distinto y por TypeScript; Castor caído; Castor lento (más de 5 s, con un timeout reducido en la prueba); falla de lógica sin consulta; como máximo una guía por misión; y una misión de punta a punta con agentes falsos donde la prueba falla, Castor da la guía, el implementador falso la recibe en su prompt y la misión termina `VERIFIED`.
4. Las mutaciones de `experiments/mutaciones-006/`: leé `bin/mutaciones-check.mjs` y creá su equivalente en Rust como subcomando `fiber mutaciones-check [--castor] <carpeta>`, con las mismas variables (`ORCHESTOR_EXPERIMENT_REPO`, `ORCHESTOR_EXPERIMENT_REPLAY`, `ORCHESTOR_FIBER_CASTOR_URL`, `ORCHESTOR_FIBER_CASTOR_RERANKER`). Sin `--castor` comprueba la firma y la consulta de cada mutación; con `--castor` consulta el Castor real. Las pruebas de `cargo test` cubren la parte sin red (firma y consulta de cada mutación, con las consultas esperadas de abajo).
5. **Corrida real con Castor y el reranker (obligatoria esta noche; todo está encendido y verificado).** Datos comprobados el 2026-11-10 a las 00:10:
   - Castor `http://127.0.0.1:8080`, versión `32e3c33`, `/health` en `"estado":"ok"`, con semántico y reranker disponibles. **Castor NO devuelve `puntaje_reranker` en `/search`** (los casos traen `score` y `rangos`, que no sirven para el filtro), así que Fiber **tiene que** recalcular con el reranker, como hace Node.
   - Reranker en la PC de la red local: `http://192.168.1.145:11435/v1/rerank` (bge-reranker-v2-m3). Pedido `{"query": "...", "documents": ["...", ...]}`; respuesta `{"results": [{"index": 0, "relevance_score": 4.91}, ...]}`. Llamar a esa IP de la red local está permitido (la regla de solo `127.0.0.1` es para los puertos que vos abrís).
   - **Arranque en frío:** la primera búsqueda después de un rato sin uso tardó 5,0 s (el reranker de Castor se venció); las siguientes, ~0,4 s. Antes de la corrida, hacé dos llamadas de calentamiento con `curl` a `/search` y al reranker.
   - El repo de la misión 006 está **fuera del worktree**, en `/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo`, con el commit `7a4fe1b3bdc968f9ee61c372677f1b4026081483`. Podés **leerlo** (`git archive`/`git show` hacia una carpeta temporal), nunca escribir en él. Las pruebas del proyecto corren con `node --test` porque el proyecto es de JavaScript (es del proyecto, no de Weir).
   - Corré: `ORCHESTOR_EXPERIMENT_REPO=<ese repo> ORCHESTOR_FIBER_CASTOR_RERANKER=http://192.168.1.145:11435/v1/rerank fiber mutaciones-check --castor experiments/mutaciones-006`. El resultado tiene que coincidir con el de Node, que dio esto esa misma noche (`node bin/mutaciones-check.mjs --castor`):
     - sin mutación: pasan 32, fallan 0;
     - `api-node-inexistente` → falla de herramienta, consulta `TypeError: fs.readFileAsync is not a function`, **sin guía** (mejor 0.907, `puntaje_bajo`);
     - `dependencia-faltante` → consulta `Error [ERR_MODULE_NOT_FOUND]: Cannot find package '...' imported from`, **guía** con 4.112 (axios);
     - `export-inexistente` → consulta `SyntaxError: The requested module '...' does not provide an export named '...'`, **sin guía** (mejor 4.707, `frase_distinta`);
     - `logica-exit` → falla de lógica, **no consulta**;
     - `require-en-esm` → consulta `ReferenceError: require is not defined in ES module scope, you can use import instead`, **guía** con 6.086 y 5.413.
   - Pegá la salida en el informe. Si algún puntaje difiere en más de 0.01 o cambia la decisión (guía o no, motivo), investigá la diferencia (el texto del documento para el reranker, el corte a 700 caracteres, la consulta) y corregí el Rust hasta que coincida. Si Castor o la PC dejan de responder a mitad de la noche, anotalo, dejá el resto de la etapa terminado y seguí (no es motivo para dejar la etapa incompleta).
6. `cargo fmt`, `cargo clippy --all-targets`, `cargo test` en `orchestor/fiber/`, todo en verde. Commits locales (`git add orchestor/fiber` y el informe; nada más).
7. Informe `docs/roadmap/prompts-gravity-rust/informes/etapa-3.md` con el formato de las reglas comunes.

Terminado = puente Fiber → Castor en Rust, apagado por defecto, con todas las pruebas de Node traducidas y las del Castor falso en verde, commits y el informe.
