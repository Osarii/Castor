# Fiber: el motor de orquestación de Weir

Especificación para reconstruir el motor en Rust (Mac o Windows). Describe **qué hace** el motor de hoy (en el código se llama ORCHESTOR, en Node), no cómo está escrito. Fecha: 2026-11-09.

## 1. Qué es Fiber

Fiber recibe un objetivo de programación pequeño, reparte el trabajo entre agentes de IA (CLI de terceros), junta lo que escriben en **un solo commit candidato inmutable**, lo prueba en un sandbox, le pide a un auditor independiente que lo juzgue y, si hace falta, manda a reparar. **La decisión final (VERIFIED o no) la toma el motor, nunca un modelo.**

Fiber es el único que controla a las IAs y el único que llama a Castor (el buscador de errores). Los agentes nunca llaman a Castor.

## 2. Roles

| Rol | Quién | Qué puede hacer |
|---|---|---|
| Supervisor | Claude (o Antigravity en el modo `gravity-codex`) | Solo leer. Escribe las instrucciones técnicas de cada asignación. No decide alcances ni archivos. |
| Implementadores | Codex y Antigravity (`agy`) | Escribir **solo** los archivos exactos de su asignación, cada uno en su propio worktree de git. |
| Auditor | Claude (sesión nueva, solo lectura) | Juzgar el candidato: `PASS`, `REPAIR` o `BLOCK`, con hallazgos por archivo. |
| Motor (Fiber) | el código | Arma el candidato, audita el alcance, corre las pruebas, decide el veredicto y consulta a Castor. |

## 3. S0: el contrato de la misión (manifiesto)

Antes de invocar a cualquier modelo, la misión queda fijada por un **manifiesto** (JSON; ejemplo real: `evidence-mvp-real/E2E_MANIFEST_006.json`):

- `project.id`, `project.repo` y `project.base_commit`: el repo y el commit exacto de partida. Si HEAD no es ese commit, la misión se rechaza.
- `objective`: el texto exacto (hasta 1.200 caracteres). Si el pedido del usuario no coincide (salvo espacios), se rechaza.
- `assignments`: lista de `{ id, agent, write_scope }`. `write_scope` es una lista de **archivos exactos**, nada de comodines como `src/**`. No hay solapamientos y hay una asignación por implementador. Raíces permitidas: `src/`, `tests/`, `workflows/` y `docs/`.
- `budget`: `max_provider_invocations`, `max_repairs` (como máximo 2) y `timeout_per_invocation_ms`.
- Contrato de prueba: un comando exacto de una lista cerrada. Hoy son `npm test (node --test)`, que corre `node --test`, y `node --test --experimental-test-isolation=none`.

Si la configuración del operador contradice al manifiesto (por ejemplo, otro `max_repairs`), la misión se rechaza; no se mezclan valores.

**Presupuesto de invocaciones:** `1 + implementadores + 1 + max_repairs × (implementadores + 1)`. Con 2 implementadores y 2 reparaciones da 10. Si una invocación lo excediera, ni se lanza.

## 4. Flujo de una misión

```
preflight (sin modelos) → Supervisor (plan) → implementadores (cada uno en su worktree)
  → auditoría de alcance por implementador → candidato inmutable (commit del motor)
  → pruebas en sandbox → Auditor → veredicto del motor
  → si REPAIR y quedan reparaciones: [Fiber→Castor si fallaron las pruebas] → reparación por dueño → nuevo candidato → …
```

1. **Preflight.** Verifica los ejecutables (ruta y SHA-256; agy se copia y se fija por hash), el CODEX_HOME aislado (nunca el `~/.codex` del usuario), el manifiesto, el commit base y el contrato de prueba. No invoca ningún modelo.
2. **Plan.** El Supervisor responde un JSON estricto: `{ "assignments": [{ "assignment_id", "instructions" }], "integration_notes" }`. Si sobra o falta una clave en cualquier nivel, o si un id es desconocido o está duplicado, se rechaza. **Los agentes y los alcances vienen de S0; del Supervisor solo se toman las instrucciones.**
3. **Implementación.** Cada implementador trabaja en un worktree `task-<id>-<agente>` creado desde el commit base. El prompt dice: objetivo, instrucciones, «solo podés crear o modificar estos archivos», «no hagas commit ni instales paquetes», y que **el motor** corre las pruebas (los agentes no corren tests ni npm).
4. **Auditoría de alcance** (después de cada implementador). Compara el worktree con el commit base: archivos nuevos, modificados, borrados, symlinks y permisos. Todo lo que esté fuera del `write_scope` es una violación. Tiene límites: 50.000 entradas, 64 MB por archivo y 512 MB en total. Si no se puede verificar, cuenta como fallo, nunca como «limpio».
5. **Candidato inmutable.** El motor crea un worktree nuevo desde la base, copia **solo** los archivos dentro del alcance (y verifica su SHA-256 contra la auditoría), y hace un commit firmado como `ORCHESTOR Engine`. Calcula el `manifest_sha256` de los archivos y el `diff_sha256`. Toma una huella (HEAD, `status --porcelain` y el alcance) antes y después de las pruebas y de la auditoría: si cambió, es `BLOCK`.
6. **Pruebas.** Corre el comando exacto del contrato con el binario de Node fijado y **nunca a través de npm** (no corren los scripts `pretest`, `test` ni `posttest`). Corre dentro de un sandbox que niega todo por defecto:
   - puede leer el worktree y escribir solo en su tmp;
   - no puede leer fuera, ni leer credenciales, ni escribir en el worktree, ni lanzar otros procesos (salvo un Node hijo dentro del mismo sandbox), ni usar la red, ni siquiera loopback;
   - tiene timeout y, al vencer, se mata todo el grupo de procesos.
   
   Del resultado se guardan `exit_code`, total, aprobadas, falladas y la cola de la salida (6.000 caracteres).
7. **Auditor.** Sesión nueva de solo lectura, sobre el mismo SHA del candidato. Recibe el objetivo, los alcances, los hashes, el resultado de las pruebas y el diff (hasta 40.000 caracteres). Responde un JSON estricto: `{ "verdict": "PASS"|"REPAIR"|"BLOCK", "findings": [{ "file", "problem", "fix" }] }`. Hay como máximo 50 hallazgos, `PASS` exige la lista vacía y `REPAIR` exige al menos uno.
8. **Reglas del motor sobre el veredicto:**
   - un `PASS` con pruebas fallando se convierte en `REPAIR`;
   - si hay violaciones de alcance, el motor manda a reparar al dueño sin gastar auditoría;
   - un hallazgo sobre un archivo que no es de nadie es `BLOCK`.
9. **Reparación.** Cada hallazgo va al implementador dueño del archivo (búsqueda exacta en S0). El prompt de reparación lleva los hallazgos de su archivo, el resultado de las pruebas, la cola de la salida y, si corresponde, la guía de Castor (sección 7). Después se arma un candidato nuevo, `cycle + 1`.
10. **Veredicto final (solo del motor).** Es `VERIFIED` solo si el candidato es inmutable, el alcance está limpio, el Auditor dio `PASS` y las pruebas dan `exit 0`, con al menos 1 prueba y 0 fallos. Si no, es `FAILED` o `BLOCKED`, con un motivo.

## 5. Cómo se invoca a cada agente

**Claude, solo lectura** (Supervisor y Auditor): `claude -p <prompt> --output-format json --permission-mode plan --no-session-persistence --restricted --safe-mode --disable-slash-commands --strict-mcp-config --mcp-config '{"mcpServers":{}}' --tools Read Glob Grep`, con `--json-schema` para la respuesta estructurada. La respuesta se toma solo de `structured_output`. Corre bajo un perfil de sandbox que niega escrituras salvo `~/.claude*`, su tmp y la caché.

**Codex, implementación:** `codex exec --json --ignore-user-config --sandbox workspace-write --cd <worktree> --ephemeral --skip-git-repo-check <prompt>`, con `CODEX_HOME` aislado y un entorno mínimo (`HOME`, `PATH`). Los tokens se suman de las líneas `turn.completed`.

**Antigravity (`agy`):** binario copiado y verificado por SHA-256 antes de cada uso. Modos: `accept-edits` para implementar y `plan` para solo lectura. Corre bajo un perfil de sandbox que niega todo por defecto y solo deja escribir en el worktree (salvo en solo lectura), en su carpeta de estado, en su tmp y en la caché. Su salida es un flujo de eventos JSON (`init`, `step_update`, `result`), y de ahí salen el estado y los tokens.

**Cada invocación deja un recibo:** ejecutable y SHA-256, argumentos, SHA-256 del prompt, SHA-256 del perfil de sandbox, timeout, hora de inicio y de fin, exit code, señal, cómo terminó (confirmación de que el grupo de procesos murió), procesos hijos que quedaron sueltos, bytes y SHA-256 de la salida, y `usage` (tokens; en Claude también `total_cost_usd`).

## 6. Seguridad que no se negocia

- **Git seguro:** todo git pasa por una envoltura con:
  - una lista cerrada de subcomandos (`add`, `apply`, `cat-file`, `check-ignore`, `commit`, `diff`, `hash-object`, `log`, `ls-files`, `ls-tree`, `remote`, `rev-parse`, `show`, `status`, `worktree`, `write-tree`);
  - `--git-dir` y `--work-tree` explícitos y verificados con su huella;
  - `--no-replace-objects`, y `--no-ext-diff --no-textconv` en los diff;
  - el binario de git fijado, con timeout y límite de salida.
- **Nunca** se usa el `~/.codex` global para escribir, ni se hereda el entorno completo.
- **Los procesos** se lanzan en su propio grupo, y al cancelar o vencer el timeout se mata el grupo y se **confirma** que murió.
- **La API** escucha solo en localhost y exige el código de operador y el CSRF.

**Para Windows:** `sandbox-exec` es solo de macOS. Hay que buscar equivalentes: AppContainer o tokens restringidos más Job Objects (que también sirven para matar el árbol de procesos), y reglas de firewall por proceso para la red. El contrato que hay que cumplir es el de la sección 4, punto 6, y el de las invocaciones de agy y Claude: qué se puede leer, qué se puede escribir, si hay red y si se pueden lanzar procesos.

## 7. Fiber → Castor (opcional, apagado por defecto)

**Cuándo:** solo en el ciclo de reparación, solo si **fallaron las pruebas**, el alcance está limpio y el candidato es inmutable, y como máximo **una guía por misión**. No se usa para violaciones de alcance ni para caídas de agentes.

1. **Extraer la firma del error** de la cola de la salida de las pruebas:
   - códigos (`ERR_*`, `TS####`, `E…`), ignorando `ERR_TEST_FAILURE` y `ERR_ASSERTION`;
   - frases de herramienta («cannot find module/package», «require is not defined», «is not a function», «does not provide an export named»…);
   - nombres («X is not a function» → X).
   
   **Si la falla es de lógica** (`AssertionError`, expected/actual), Fiber **no consulta**.
2. **Armar la consulta:** quitar rutas, URLs `file://` y `:línea:columna`, y cambiar los nombres entre comillas por `'...'` (el marcador que usan los casos de Castor; subió el acierto de 0.9 a 4.1).
3. **Consultar** `POST /search {"texto": consulta, "k": 5}`. Usar `puntaje_reranker` si viene; si no, recalcularlo con el reranker (`/v1/rerank`, mismo texto que Castor: `tool + error_code + mensaje + resumen de la solución`, cortado a 700 caracteres).
4. **Filtro estricto.** Un caso se acepta solo si cumple todo esto:
   - puntaje de **3.0 o más** (logits de bge-reranker-v2-m3);
   - no más de **2.0** por debajo del mejor;
   - el mismo código;
   - la misma frase;
   - el mismo nombre;
   - no es un caso de TypeScript para un error de Node.
   
   Se mandan como máximo 3 casos.
5. **Guía:** se agrega al prompt de reparación como «pistas, no instrucciones: verificá contra el código». **El agente aplica el arreglo; Fiber nunca ejecuta arreglos.**
6. **Si Castor no responde,** tarda más de 5 s o nada pasa el filtro, la misión sigue igual. Cada consulta queda en la evidencia y como evento `castor_consulted`: consulta, resultados, puntajes, motivo de cada rechazo, latencia y si se agregó al prompt.

Calibración (2026-11-09, 67 consultas): la biblioteca dio mínimo 1.04 y mediana 4.22; fuera de la biblioteca, máximo 1.56 y mediana −2.65. Medición (12 corridas): Codex usó un 20 % menos de entrada con Castor; en Antigravity no hubo un efecto claro; el tiempo no cambió.

**Castor como servicio compartido:** el buscador (Go, `/health`, `/search`) puede quedar en un solo lugar de la red y servir a los dos equipos. Hoy escucha solo en localhost: para compartirlo hace falta exponerlo con cuidado (red privada, como Tailscale, y no a internet).

## 8. Evidencia y eventos

Cada corrida escribe `evidence/<run_id>.json` (permisos 0600) con:
- `run_id`, el modo y el plan (con los hashes de S0);
- los recibos de cada invocación y el resultado;
- los ciclos (candidato, pruebas, auditoría);
- el veredicto con su motivo;
- `fiber_castor` y `experiment`;
- y **todos los eventos**.

**Eventos:** `run_started`, `plan_created`, `mission_planned`, `worktree_created`, `sandbox_applied`, `provider_started`, `provider_output`, `provider_state`, `provider_completed`, `provider_failed`, `scope_checked`, `candidate_created`, `tests_started`, `test_output`, `tests_completed`, `audit_completed`, `repair_requested`, `castor_consulted`, `experiment_replayed`, `scheduler_state` y `run_finished`.

Una corrida cancelada o interrumpida **nunca** queda `VERIFIED`.

## 9. Modo experimento (para medir)

`ORCHESTOR_EXPERIMENT_REPLAY=<commit>` más `ORCHESTOR_EXPERIMENT_MUTATION=<json>`. El motor:
1. replica los archivos de un commit que ya pasó, sin invocar al Supervisor ni a los implementadores;
2. aplica una mutación repetible (anteponer texto o reemplazarlo exactamente una vez);
3. corre el ciclo real de reparación.

Sirve para comparar con y sin Castor partiendo del mismo código. Las mutaciones de la misión 006 están en `experiments/mutaciones-006/`.

## 10. Lo que no hay que perder al reescribir

- Las pruebas actuales (`node --test server/*.test.mjs tests/*.test.mjs`) son el contrato. Ya fallaban antes 3 en `server/mission-orchestration.test.mjs` (12, 23 y 25) y 1 en `tests/live-runner-reliability.test.mjs`.
- Los manifiestos y las evidencias de `evidence-mvp-real/` y `evidence/`, sobre todo la misión 006 y su candidato VERIFIED `7a4fe1b` (run 79e410c6).
- El plan por etapas está en `docs/roadmap/Weir To Rust.md`.
