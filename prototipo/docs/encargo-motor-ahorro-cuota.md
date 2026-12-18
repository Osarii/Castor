Sí: implementa la tarea descrita en este encargo, fase por fase, con un commit por fase.

# Encargo: motor que ahorra cuota (salidas de comandos, fases grandes, topes y cuentas)

**Implementa:** Gravity (Antigravity). **Orquesta y revisa:** Jared.
**Rama:** creá una rama nueva desde `integrado` (`gravity/motor-ahorro-cuota`). No toques `integrado` directo.
**Alcance:** `prototipo/fiber-rs`, `prototipo/src-tauri`, y la interfaz en `prototipo/src/lib/modulos` (Hoy y Ajustes).

## Por qué

El 2026-12-17, en «Política CR» (fase 2, datos), una fase de investigación agotó dos cuentas de Codex:

- 77 salidas de comandos de 32 KB o más: `bun test` completo (~390 mil comprobaciones) y scripts que imprimían JSON de 1 a 1,7 MB.
- Codex relee todo el historial en cada paso: el panel mostró 1,4 M tokens nuevos y **60 M reutilizados**.
- El planificador puso 25 partidos con figuras, fotos y cronologías en una sola fase.
- «predeterminada» y «cuenta-2» resultaron ser la misma cuenta de Codex, así que la rotación no ayudó.
- Para corregir el alcance hubo que tocar `docs/ENCARGO.md`, y eso bloqueó «Continuar» («Hay cambios fuera del alcance auditado»).

## Reglas para todo el encargo

- **Nada de Node.** Bun sí. Sin dependencias npm nuevas en la interfaz. Svelte sin bibliotecas nuevas.
- Animaciones solo con `src/lib/ui/movimiento` y su catálogo. Nada de bordes que brillan.
- **Un commit por fase**, con mensaje «Fase N: …». Commits como Osarii.
- **Anti-regresión en cada fase:** antes de empezar, anotá el conteo de pruebas de los cuatro conjuntos y repetilo al cerrar. El conteo **no puede bajar**, y todo sigue en verde:
  - `bun test` (desde `prototipo/`)
  - `bunx svelte-check` (0 errores)
  - `cargo test` en `prototipo/fiber-rs`
  - `cargo test` en `prototipo/src-tauri`
  Poné los números (antes → después) en el mensaje del commit.
- No cambies el comportamiento de los proveedores Claude y Antigravity salvo donde se diga.
- Cuando corras pruebas vos mismo, corré solo las afectadas y redirigí salidas grandes a un archivo. No repitas el problema que estamos arreglando.

---

## Fase 1: prueba de RTK con salidas reales (sin integrar todavía)

**Qué es RTK:** «Rust Token Killer», repositorio **`rtk-ai/rtk`** en GitHub (rama por defecto `develop`). Ojo: en crates.io hay **otro** crate llamado `rtk` que no tiene nada que ver. Para confirmar que es el correcto, `rtk gain` tiene que funcionar.

Lo que sabemos (verificalo vos):
- **Licencia:** el archivo `LICENSE` es **Apache 2.0** (no MIT). Pero el README dice que el binario `rtk` combina Apache 2.0 con **BUSL-1.1** (el motor en `engine/`), y que `rtk-proxy` también es BUSL-1.1. Existe una edición **`rtk-oss`** que es solo Apache 2.0. **Para distribuirlo con Quimera, la candidata es `rtk-oss`.** Confirmá qué filtros trae `rtk-oss` frente al binario completo. Si a `rtk-oss` le faltan los filtros que importan, documentalo y no sigas a la fase 2 sin el visto bueno de Jared.
- **Codex:** `rtk init -g --codex` instala un hook que reescribe comandos (`git status` pasa a `rtk git status`). Tiene `--dry-run`.
- **Filtros:** cubre `cargo test`, `npm test`, `pytest`, `go test`, vitest y jest. **`bun test` no aparece en la lista.** Si un filtro falla, entrega la salida cruda y conserva el código de salida. `rtk bypass <cmd>` corre sin filtrar. Las salidas recortadas dicen dónde está la versión completa (`rtk recall`).
- **Medición:** `rtk gain` (`--history`, `--daily`, `--all --format json`). Estima tokens como bytes/4.
- **Instalación:** brew, winget o script. Falta confirmar binarios precompilados para macOS arm64, macOS x86_64 y Windows.
- Telemetría apagada por defecto (confirmalo).

**Tareas:**
1. Instalá RTK (`rtk-oss` y, si hace falta comparar, el completo) en una carpeta temporal, no global. No ejecutes `rtk init -g` sobre el `~/.codex` real de Jared.
2. Tomá el registro más grande de Política CR en `~/Library/Application Support/cr.castor.fde/fiber/objetivos-actividad/` (hoy los más pesados son `c0bb8110-…jsonl`, `d7347b7f-…jsonl` y `59b45200-…jsonl`; confirmá cuál es de Política CR). Extraé las salidas de comandos de 32 KB o más (eventos `exec` / `command_execution` del JSONL) a archivos en `prototipo/docs/rtk-prueba/muestras/`, **solo las 10 más representativas** y sin datos personales.
3. Reproducí esos comandos (o pasá las salidas guardadas por el filtro equivalente, si RTK lo permite) y medí, para cada uno: bytes antes, bytes después, si se conserva lo importante (fallos, nombre de la prueba, mensaje de error, código de salida), y el resultado de `rtk gain`.
4. Probalo con: `bun test` completo, `bun test <archivo>` con un fallo forzado, un script propio que imprime JSON de más de 1 MB, `cargo test` y `git diff` grande.
5. Probá el hook con Codex en un `CODEX_HOME` temporal y confirmá si funciona **con `--ignore-user-config`** (Quimera lo usa en `construir_solicitud_codex`, `fiber-rs/src/agents.rs`). Si el hook vive en la configuración del usuario, va a quedar ignorado: anotá la alternativa (prefijo automático, `AGENTS.md`, o un `-c` específico).
6. Probalo dentro del aislamiento Seatbelt del motor (`ModoAislamiento::NativoDelAgente`): el binario necesita estar en la lista de lectura y su base de datos de `gain` en una ruta escribible (dentro de `CODEX_HOME`).

**Entrega:** `prototipo/docs/rtk-prueba/INFORME.md` con una tabla (comando, bytes antes/después, ¿perdió algo importante?), la licencia confirmada, el mecanismo con Codex y una recomendación: integrar, integrar solo para algunos comandos, o descartar. **Sin cambios de código en esta fase**, salvo un script de medición en Rust o bun dentro de `docs/rtk-prueba/` si te sirve.

**Anti-regresión:** los cuatro conteos iguales (no hay cambios de código).
**Commit:** «Fase 1: prueba de RTK con salidas reales de Política CR».

---

## Fase 2: tope propio de salida en el motor (red de seguridad, independiente de RTK)

Esta fase va **aunque RTK se descarte.**

1. **Opciones de Codex:** investigá si `codex exec` acepta, por `-c`, un límite de tamaño para la salida de herramientas (por ejemplo algo del estilo `tool_output_token_limit` o equivalente; revisá `codex exec --help` y la documentación de la versión instalada). Si existe, agregalo en `construir_solicitud_codex` (`fiber-rs/src/agents.rs`), junto al `-c skills.include_instructions=false` actual, con un valor por defecto (propuesta: ~8 KB / 2.000 tokens por salida). Agregá la prueba correspondiente en `fiber-rs/src/agents/tests.rs` (hay una de argumentos esperados con `-c model_reasoning_effort=high` que podés imitar).
2. **Si Codex no lo permite:** un envoltorio del motor. Una opción es un binario mínimo en Rust (por ejemplo dentro de `fiber-rs/src/bin/`) que ejecute el comando, guarde la salida completa en un archivo dentro del worktree ignorado por git (por ejemplo `.quimera/salidas/<n>.log`) y devuelva **los primeros ~3 KB y los últimos ~3 KB** con un aviso en medio:
   `[Quimera recortó 1.6 MB de salida. Completa en .quimera/salidas/12.log; leé solo la parte que necesites con head/tail/grep.]`
   Asegurate de que `.quimera/salidas/` no cuente como «cambio fuera del alcance» en `capturar_ignorando` (`fiber-rs/src/evidence/snapshot.rs`) ni entre en la evidencia.
3. **Aviso visible:** cuando una salida se recorte, que quede en la actividad de la fase (traza) como un paso propio, legible en la app («Se recortó la salida de `bun test`: 1,6 MB → 6 KB»).
4. **Reglas fijas en la consigna** que el motor le pasa al implementador y al auditor (buscá dónde se arma la instrucción; por ejemplo `instruccion()` en `fiber-rs/src/objetivos.rs` y la preparación en `fiber-rs/src/preparacion.rs`):
   - Correr solo las pruebas afectadas (`bun test <archivo>`, `cargo test <nombre>`), nunca la suite completa salvo al cierre.
   - No imprimir datos completos: para JSON grandes, mostrar conteos, claves o `head`.
   - Redirigir a archivo cualquier salida que pueda pasar de unos KB y leer solo lo necesario.
   Escribilas en un solo lugar (una constante) y agregá una prueba que confirme que están en la consigna de Codex.

**Anti-regresión:** los cuatro conteos no bajan; `fiber-rs` sube con las pruebas nuevas. Las pruebas existentes de argumentos de Codex siguen pasando (actualizalas solo si agregaste el `-c`).
**Commit:** «Fase 2: tope de salida de herramientas y reglas de consigna».

---

## Fase 3: integrar RTK (solo si la fase 1 lo recomienda y Jared lo aprueba)

1. **Distribución sin Node:** el binario de RTK (`rtk-oss`, si la licencia lo pide) viaja como recurso de Tauri, igual que otros binarios que ya empaqueta `src-tauri` (revisá cómo se resuelven en `src-tauri/tauri.conf.json` y su código de rutas). Un binario por plataforma (macOS arm64, macOS x86_64, Windows). Conservá su archivo de licencia junto al binario y mencionalo en los avisos de terceros.
2. **Integración con Codex** según lo que funcionó en la fase 1 (hook en el `CODEX_HOME` de cada cuenta, o prefijo). Agregá la ruta del binario a `lectura_rx` y su base de datos a `escritura_rw` en `construir_solicitud_codex`.
3. **Interruptor** en Ajustes · Agentes: «Limpiar salidas de comandos (RTK)», encendido por defecto. Apagado, el motor no lo usa.
4. **Medición:** después de cada intento, leer `rtk gain --format json` y guardar los tokens ahorrados en el recibo del intento; mostrarlo en la tarjeta de la fase («RTK ahorró ~X tokens»).
5. Si `bun test` no tiene filtro, el tope de la fase 2 lo cubre; no escribas un filtro propio dentro de RTK.

**Anti-regresión:** los cuatro conteos no bajan. Una fase real corta (por ejemplo la tarea de empanadas) sigue llegando a VERIFIED con RTK encendido y con RTK apagado.
**Commit:** «Fase 3: integra RTK con Codex».

---

## Fase 4: partición de fases por tamaño en la planificación

Hoy `objetivo_division.rs` ya tiene `proponer_division`, `particionar_rutas` y `calcular_presupuesto_adicional`, pero el planificador no divide por la **cantidad de datos** que va a producir una fase.

1. En la planificación (`fiber-rs/src/objetivo_fases.rs`, donde se validan las fases propuestas), agregá una regla: si una fase produce **más de N entidades** del mismo tipo (propuesta: 8) o un tamaño de datos esperado mayor a un umbral (propuesta: 200 KB), se parte en fases consecutivas por lotes («Partidos 1–8», «9–16», «17–25»).
2. La regla va también como texto en la consigna del planificador, para que proponga lotes desde el inicio. La validación del motor es la red: si el plan la incumple, se rechaza con un motivo claro y se pide replanificar.
3. Que cada lote tenga su propio alcance de escritura (reutilizá `particionar_rutas` si aplica) para que no choquen.
4. Pruebas: un plan con 25 entidades se parte en 4 lotes; uno con 5 queda igual; el motivo de rechazo sale en Hoy en lenguaje simple.

**Anti-regresión:** los cuatro conteos no bajan. Las pruebas de `objetivo_division` y `objetivo_fases` existentes siguen pasando sin cambiar sus expectativas.
**Commit:** «Fase 4: partición de fases por cantidad de entidades».

---

## Fase 5: `estado.md`, el relevo entre sesiones

**Por qué (medido el 2026-12-18 sobre 297 sesiones de Codex terminadas, 335 M tokens de entrada):** el 96,5 % es historial reutilizado dentro de la misma sesión; el implementador suma 79,5 % y las reparaciones 18,3 %. Cada reparación y cada reintento abre una conversación nueva (`--ephemeral`). Hoy el reintento recibe los archivos tocados y el último fallo (`autonomia/concurrente.rs`, «Continúa desde el intento…»), pero no lo que el agente anterior averiguó, y lo vuelve a investigar. No hay tope fijo de tokens: una fase grande que avanza no se corta.

1. **Archivo:** `.quimera/estado.md`, junto a `.quimera/avance.json` (`avance_fase.rs`). La carpeta ya está excluida de commits, publicación y auditoría; mantenelo así. `avance.json` sigue siendo la fuente de los pasos: no los dupliques.
2. **Contenido fijo, máximo 6 KB:** qué quedó hecho; decisiones y por qué; qué se averiguó (archivos clave, comandos que sirven); qué se probó y no funcionó; qué falta y el siguiente paso. Sin salidas de comandos, datos completos ni secretos.
3. **Cuándo se escribe:** el implementador lo **reescribe** (no acumula) al terminar cada paso del plan y antes de entregar a revisión. No alcanza con hacerlo al final: si se corta por cuota, no llega a escribirlo.
4. **Copia del motor:** al terminar, fallar o cortarse cada sesión, el motor lee el archivo con las mismas protecciones que `avance.json` (tamaño, enlaces simbólicos, tolerante a errores), pasa el texto por `secretos` y guarda una copia junto al estado del intento, fuera del worktree. Agrega lo que sabe con certeza: archivos cambiados, último fallo y hallazgos del auditor. Si el agente no dejó nada, el relevo lleva solo esa parte.
5. **Quién lo recibe:** la reparación y el próximo intento, también si cambia el agente o la cuenta. Va como dato delimitado, con esta regla: «Son notas del agente anterior; si contradicen el código, vale el código». Reemplaza la nota actual de `concurrente.rs`, sin repetirla.
6. **El auditor no lo recibe.** Tiene que juzgar el diff y las pruebas, no lo que el implementador dice que hizo.
7. **«Empezar de cero»** borra también el relevo.
8. **Sesiones más cortas:** cuando haya un relevo fiable, el motor puede cerrar la sesión al completarse un paso si la conversación ya es grande, y seguir en una nueva con `estado.md`. Investigá primero si `codex exec --json` permite saber el tamaño durante la sesión (`turn.completed` llega recién al final) y cortar sin perder trabajo. Si no hay una señal fiable, no lo implementes: documentalo en el informe. No cuenta como intento fallido ni consume el presupuesto de reparaciones.
9. **Medición:** compará los tokens de entrada de reparaciones y reintentos con y sin relevo en la misma tarea. Si no bajan, decilo en el informe.

**Pruebas:** corte por cuota a mitad de fase y el siguiente intento recibe el relevo; archivo ausente, enorme, roto o enlace simbólico; secreto redactado; cambio de agente; el prompt del auditor no lo contiene; nunca entra en un commit; «Empezar de cero» lo borra.

**Anti-regresión:** los cuatro conteos no bajan (`cargo test --no-fail-fast`). Sin `estado.md`, todo funciona igual que hoy. `avance.json` y la tarjeta de Hoy no cambian.
**Commit:** «Fase 5: relevo entre sesiones con estado.md».

---

## Fase 6: detectar cuentas de Codex duplicadas

1. En `fiber-rs/src/cuentas_agente.rs`, al `listar()` cuentas de Codex, leé el `auth.json` de cada `cuentas-codex/<cuenta>` y sacá un identificador estable de la cuenta (el `account_id` o el `sub`/correo del `id_token`; **nunca** guardes ni muestres tokens). Guardá solo un hash del identificador.
2. Si dos cuentas comparten identificador, marcarlas como duplicadas en `MetadatosCuenta` (campo nuevo, opcional, con `serde(default)`).
3. La rotación (`rotacion_cuentas`) no debe contar una duplicada como cuenta distinta: al agotarse una, la otra también se considera agotada.
4. Aviso en Ajustes · Agentes (`src/lib/modulos/ajustes/CuentasIA.svelte`): «"predeterminada" y "cuenta-2" son la misma cuenta de Codex. Iniciá sesión con otra cuenta en una de ellas.»
5. Pruebas con dos `auth.json` falsos iguales y uno distinto (en `cuentas_agente/tests.rs` y `rotacion_cuentas_tests.rs`).

**Anti-regresión:** los cuatro conteos no bajan. Cuentas sin `auth.json` o con formato viejo se listan igual que hoy, sin error.
**Commit:** «Fase 6: detecta cuentas de Codex duplicadas».

---

## Fase 7: «Ajuste para el próximo intento»

Hoy «Continuar» (`reanudar()` en `fiber-rs/src/objetivos.rs`) se bloquea si cambió la base o si hay cambios fuera del alcance auditado (`capturar_ignorando` en `fiber-rs/src/evidence/snapshot.rs`). Editar `docs/ENCARGO.md` a mano dispara ese bloqueo.

1. Campo soportado en la fase detenida: **«Ajuste para el próximo intento»** (texto libre más, opcionalmente, alcance nuevo de rutas). Se guarda en el estado del objetivo, fuera del worktree, así no cuenta como cambio.
2. Al continuar, el motor agrega ese texto a la consigna del próximo intento y, si cambió el alcance, lo valida con `scope_audit` (`patron_valido`, `coincide_alcance`) antes de aplicarlo.
3. El ajuste queda registrado en la traza («Jared ajustó el alcance: solo partidos 1–8»), y el auditor recibe el alcance nuevo.
4. En la interfaz: un cuadro en la tarjeta de la fase pausada o detenida (Hoy y Proyectos), con «Guardar y continuar». Sin dependencias nuevas; cualquier transición con `src/lib/ui/movimiento`.
5. No reemplaza «Empezar de cero»; es la vía normal para corregir sin perder el trabajo hecho.

**Anti-regresión:** los cuatro conteos no bajan. Las pruebas actuales de `reanudar` (por ejemplo en `autonomia/completo_tests.rs` y `autonomia/concurrente_tests.rs`) y `continuar_requiere_confirmacion_explicita` (`src-tauri/src/objetivos.rs`) siguen pasando. Cambios reales fuera del alcance siguen bloqueando como hoy.
**Commit:** «Fase 7: ajuste para el próximo intento sin empezar de cero».

---

## Fase 8 (opcional): evaluar Ponytail para fases de interfaz

Ponytail es un plugin de Claude Code que reduce código innecesario. Evaluá, sin integrarlo:
- licencia y qué hace exactamente;
- si sirve como skill para el implementador en fases de interfaz (Svelte) y si es compatible con Codex/Antigravity o solo con Claude;
- una medición en una fase de interfaz pequeña: líneas y tokens con y sin la skill.

Entrega: `prototipo/docs/ponytail-evaluacion.md` con una recomendación. Sin cambios de código.
**Anti-regresión:** conteos iguales.
**Commit:** «Fase 8: evaluación de Ponytail».

---

## Al terminar

Un informe corto en `prototipo/docs/informe-motor-ahorro-cuota.md`: qué se hizo por fase, conteos antes/después, medición de ahorro (RTK y tope propio) sobre las muestras de Política CR, y lo que quedó pendiente. No hagas push ni unas a `integrado`; Jared revisa.
