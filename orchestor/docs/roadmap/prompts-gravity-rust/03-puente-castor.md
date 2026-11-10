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
4. Las mutaciones de `experiments/mutaciones-006/`: leé `bin/mutaciones-check.mjs` y creá su equivalente como prueba de Rust o subcomando `fiber mutaciones-check`, que compruebe la firma y la consulta que sale de cada mutación (sin Castor real).
5. Si `curl -s -m 2 http://127.0.0.1:8080/health` responde, hacé **una sola** consulta real de humo con una firma de ejemplo y anotá el resultado en el informe (no es requisito; si no responde, anotalo y seguí).
6. `cargo fmt`, `cargo clippy --all-targets`, `cargo test` en `orchestor/fiber/`, todo en verde. Commits locales (`git add orchestor/fiber` y el informe; nada más).
7. Informe `docs/roadmap/prompts-gravity-rust/informes/etapa-3.md` con el formato de las reglas comunes.

Terminado = puente Fiber → Castor en Rust, apagado por defecto, con todas las pruebas de Node traducidas y las del Castor falso en verde, commits y el informe.
