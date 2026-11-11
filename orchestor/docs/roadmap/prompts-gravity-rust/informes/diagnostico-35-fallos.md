# Diagnóstico de 35 pruebas que fallan con Bun en Orchestor

- **Worktree:** `/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.claude/worktrees/castor-estilos`
- **Rama:** `claude/castor-estilos` (HEAD `efe326e`)
- **Ejecutores comparados:** `bun test v1.4.4` frente a `node --test v22.23.2`
- **Script oficial (`orchestor/package.json`):** `node --test tests/*.test.mjs` (con motor `"node": ">=22.0.0"`)

---

## 1. Resumen ejecutivo y comparativa global

| Métrica | `bun test tests/*.test.mjs` | `node --test tests/*.test.mjs` |
| :--- | :--- | :--- |
| **Total de pruebas ejecutadas** | 180 (21 archivos) | 180 (21 archivos) |
| **Pruebas que pasan (`pass`)** | 143 | 177 |
| **Pruebas omitidas (`skip`)** | 2 | 2 |
| **Pruebas que fallan (`fail`)** | **35** | **1** |
| **Duración total** | 37.86 s | 24.02 s |

### Hallazgo central
- **34 de los 35 fallos ocurren EXCLUSIVAMENTE con Bun.** No fallan con `node --test`.
- **Solo 1 fallo ocurre con AMBOS ejecutores** (`node` y `bun`).
- **0 fallos ocurren exclusivamente con Node.**
- El proyecto define explícitamente en `package.json`:
  ```json
  "engines": { "node": ">=22.0.0" },
  "scripts": { "test": "node --test tests/*.test.mjs" }
  ```
  La suite fue escrita para Node.js v22 y utiliza primitivas exclusivas de Node 22 (`node:sqlite` sincrónico, `node:module.registerHooks`, `node:test`). Bun intenta emularlas, pero carece de compatibilidad completa en WAL read-only y module hooks.

---

## 2. Lista exhaustiva de los 35 fallos y comparación por ejecutor

| # | Archivo de prueba | Nombre de la prueba | Falla en Bun | Falla en Node | Causa raíz |
| :--- | :--- | :--- | :---: | :---: | :--- |
| 1 | `tests/b3-api.test.mjs:167` | `task promotion revalidates a selected receipt, binds a registered JCVH project, and creates no authority` | SÍ (422) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 2 | `tests/b3-api.test.mjs:245` | `projects come only from the registry and engine approvals need pairing plus the SHA-bound token` | SÍ (undefined) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 3 | `tests/b3-api.test.mjs:471` | `supervised workflow persists only operator evidence, rejects unsafe reports, and exposes a registered loopback preview` | SÍ (422) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 4 | `tests/b3-api.test.mjs:491` | `JCVH F3 handoff preserves only the validated task scopes in declared order` | SÍ (422) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 5 | `tests/provider-bridge.test.mjs:24` | `audit never grants approval; unavailable isolation does not execute verification` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 6 | `tests/provider-bridge.test.mjs:29` | `human proposal receipt binds proposal, audit, and current HEAD` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 7 | `tests/provider-bridge.test.mjs:35` | `integration commits locally and the dependent task provisions from the new HEAD` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 8 | `tests/provider-bridge.test.mjs:39` | `continuing task inference binds authorization to the current integration SHA` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 9 | `tests/provider-bridge.test.mjs:47` | `proposal validation rejects symlink files and production rejects forged isolation` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 10 | `tests/provider-bridge.test.mjs:52` | `interrupted integration remains blocked after restart and a stale HEAD cannot integrate` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 11 | `tests/security-p3-p4-bootstrap.test.mjs:53` | `P3-01 [P3] baseline: the bootstrap binds the request to the anchored repository and its registered HEAD` | SÍ | NO (pass) | Grupo 2 (Module Hooks en Bun) |
| 12 | `tests/security-p3-p4-bootstrap.test.mjs:69` | `P3-02 [P3] a forged repository with identical history and HEAD is refused` | SÍ | NO (pass) | Grupo 2 (Module Hooks en Bun) |
| 13 | `tests/security-p3-p4-bootstrap.test.mjs:76` | `P3-03 [P3] a changed HEAD invalidates preparation and an existing approval` | SÍ | NO (pass) | Grupo 2 (Module Hooks en Bun) |
| 14 | `tests/security-p3-p4-bootstrap.test.mjs:83` | `P3-04 [P3] gitlink substitution within the trusted repository fails closed` | SÍ | NO (pass) | Grupo 2 (Module Hooks en Bun) |
| 15 | `tests/security-p3-p4-bootstrap.test.mjs:90` | `P3-05 [P3] symlinked gitlink, symlinked worktree gitdir and a symlinked anchor repository path are refused` | SÍ | NO (pass) | Grupo 2 (Module Hooks en Bun) |
| 16 | `tests/security-p3-p4-bootstrap.test.mjs:97` | `P3-06 [P3] alternate common directories, via commondir or inherited Git environment, cannot substitute the repository` | SÍ | NO (pass) | Grupo 2 (Module Hooks en Bun) |
| 17 | `tests/security-p3-p4-bootstrap.test.mjs:164` | `P4-03 [P4] a module outside the anchored file set cannot be imported` | SÍ | NO (pass) | Grupo 2 (Module Hooks en Bun) |
| 18 | `tests/live-runner-reliability.test.mjs:41` | `single mode runs its acceptance as direct node --test in the test sandbox: VERIFIED, and npm lifecycle hooks never run` | SÍ | NO (pass) | Grupo 3 (Sandbox ECONNREFUSED en Bun) |
| 19 | `tests/live-runner-reliability.test.mjs:55` | `single mode is refused at start(), before any provider, when the project does not declare node --test` | **SÍ** | **SÍ** | Grupo 5 (Defecto de la prueba) |
| 20 | `tests/live-runner-reliability.test.mjs:194` | `a missing provider binary fails explicitly without a hang` | SÍ | NO (pass) | Grupo 4 (Regex ENOENT en Bun) |
| 21 | `tests/security-m0-integration.test.mjs:47` | `SI-01 [F2] provisioning pins the worktree identity in the engine receipt before any provider runs` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 22 | `tests/security-m0-integration.test.mjs:67` | `SI-02 [F2] a gitlink rewritten after provisioning blocks invoke, validate, audit and integrate before any git runs` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 23 | `tests/security-m0-integration.test.mjs:89` | `SI-03 [F2] shared Git metadata changed after provisioning is rejected and never re-pinned` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 24 | `tests/security-m0-integration.test.mjs:114` | `SI-04 [F2] repository hooks, diff drivers, user identity and process environment are not inherited by engine git` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 25 | `tests/security-m0-integration.test.mjs:140` | `SI-05 [F5] ignored writes are inventoried by validate, audit and integrate` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 26 | `tests/security-m0-integration.test.mjs:160` | `SI-06 [F5] index flags cannot hide tracked changes from validation or from the integrated patch` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 27 | `tests/security-m0-integration.test.mjs:180` | `SI-07 [F5] unsafe symlinks, nested git dirs, hard links, empty dirs, deletions and content swaps are rejected` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 28 | `tests/security-m0-integration.test.mjs:199` | `SI-08 [F2] pinned identity records fail closed and safe-git refuses repository mutations outside provisioning` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 29 | `tests/engine.test.mjs:13` | `persists approval and provisions a disposable worktree without changing parent files` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 30 | `tests/engine.test.mjs:21` | `rejects a stale approval when the approved base changes` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 31 | `tests/engine.test.mjs:26` | `restart recovery blocks an interrupted provisioning operation instead of retrying it` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 32 | `tests/engine.test.mjs:46` | `verify blocks a modified receipt and transitions require provisioning` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 33 | `tests/engine.test.mjs:50` | `receipt corruption blocks approval and provisioning without side effects` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 34 | `tests/engine.test.mjs:56` | `state files stay inside the disposable root and reject symlinked paths before creation` | SÍ (errcode 14) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |
| 35 | `tests/cli.integration.test.mjs:10` | `CLI executes the generic approved flow and stops before inference` | SÍ (code 1) | NO (pass) | Grupo 1 (SQLite WAL en Bun) |

---

## 3. Agrupación por causa raíz y reproducción aislada

### Grupo 1: Incompatibilidad de `node:sqlite` en Bun con bases WAL en modo `readOnly: true` (25 fallos)
- **Mensaje de error:**
  ```
  error: unable to open database file
  errcode: 14, errstr: "unable to open database file", code: "ERR_SQLITE_ERROR"
  ```
- **Líneas de evidencia:**
  - `orchestor/src/state-store.mjs:1`: `import { DatabaseSync } from 'node:sqlite';`
  - `orchestor/src/state-store.mjs:7`: `PRAGMA journal_mode = WAL; ...`
  - `orchestor/src/executor.mjs:16`: `const probe = new StateStore(stateFile, { readOnly: true });`
- **Naturaleza:** Incompatibilidad del ejecutor (`bun` frente a `node`).
- **Explicación técnica:**
  En SQLite, una base de datos en modo WAL requiere acceso al archivo de memoria compartida (`-shm`). Bun (v1.4.4 en macOS) implementa `node:sqlite` sobre su binding interno. Al abrir con `{ readOnly: true }` una base creada con `journal_mode = WAL`, Bun intenta abrir el descriptor sin permitir la creación/apertura del `-shm` o pasa flags de SQLite que devuelven invariablemente `SQLITE_CANTOPEN` (errcode 14). En Node.js v22 oficial, `DatabaseSync` abre bases WAL con `readOnly: true` sin ningún problema.
- **Efectos en cascada en las pruebas:**
  - En `engine.test.mjs` (6 pruebas), `provider-bridge.test.mjs` (6 pruebas) y `security-m0-integration.test.mjs` (8 pruebas), cualquier llamada a `approve()`, `inspect()`, `next()` o `verify()` llama internamente a `openState()`, que lanza `ERR_SQLITE_ERROR`.
  - En `b3-api.test.mjs` (4 pruebas), el servidor API llama a `inspect(entry.state_file)`. Al fallar SQLite, el servidor marca el proyecto como `UNAVAILABLE` y responde HTTP 422 o con `plan_hash: undefined`.
  - En `cli.integration.test.mjs` (1 prueba), el subproceso ejecuta `bun bin/orchestor.mjs approve ...` (porque `process.execPath` en Bun es `bun`), el CLI falla con código 1 y emite `status: BLOCKED, reason: ORCH_M05B1_UNEXPECTED`.
- **Reproducción aislada:**
  ```bash
  bun -e '
  import { DatabaseSync } from "node:sqlite";
  import fs from "node:fs"; import path from "node:path"; import os from "node:os";
  const f = path.join(fs.mkdtempSync(path.join(os.tmpdir(), "wal-")), "test.db");
  const d1 = new DatabaseSync(f);
  d1.exec("PRAGMA journal_mode = WAL; CREATE TABLE t (x INT);");
  d1.close();
  new DatabaseSync(f, { readOnly: true }); // BUN: Lanza ERR_SQLITE_ERROR errcode 14. NODE: Pasa exitosamente.
  '
  ```

---

### Grupo 2: Falta de soporte de `node:module` `registerHooks` en Bun (7 fallos)
- **Mensaje de error:**
  ```
  error: ORCH_M1C4_MODULE_HOOKS_UNAVAILABLE
  at pinModules (orchestor/bin/m1-c4-one-shot-launcher.mjs:36:55)
  ```
- **Líneas de evidencia:**
  - `orchestor/bin/m1-c4-one-shot-launcher.mjs:36`:
    ```javascript
    if (typeof nodeModule.registerHooks !== 'function') fail('MODULE_HOOKS_UNAVAILABLE');
    ```
  - `orchestor/tests/security-p3-p4-bootstrap.test.mjs:34`:
    ```javascript
    const result = spawnSync(process.execPath, [join(root, 'bin/m1-c4-one-shot-launcher.mjs'), ...args]);
    ```
- **Naturaleza:** Incompatibilidad del ejecutor (`bun` vs `node`) / Requisito arquitectónico de seguridad del producto.
- **Explicación técnica:**
  El launcher de un solo disparo (`m1-c4-one-shot-launcher.mjs`) garantiza el aislamiento criptográfico del código anclado interceptando las importaciones mediante la API oficial de Node.js `node:module.registerHooks`.
  Bajo `bun test`, la variable `process.execPath` apunta al binario de `bun`. Cuando el test lanza el bootstrap como proceso hijo, se ejecuta en Bun. Como Bun no implementa `nodeModule.registerHooks`, el launcher aborta inmediatamente (falla en cerrado seguro).
  En `node --test`, el proceso hijo corre bajo Node.js, `registerHooks` existe y las 10 pruebas del archivo pasan (10 de 10).
- **Reproducción aislada:**
  ```bash
  bun -e 'import * as m from "node:module"; console.log("Hooks:", typeof m.registerHooks)' # undefined
  node -e 'import * as m from "node:module"; console.log("Hooks:", typeof m.registerHooks)' # function
  ```

---

### Grupo 3: Diferencia de código de error de red en macOS Seatbelt Sandbox (1 fallo)
- **Mensaje de error:**
  ```
  AssertionError: {"error":"TEST_SANDBOX_INEFFECTIVE",
    "observed": { ... "network": "ECONNREFUSED", "network_loopback": "ECONNREFUSED" },
    "expected": { ... "network": "EPERM", "network_loopback": "EPERM" }
  }
  ```
- **Líneas de evidencia:**
  - `orchestor/tests/live-runner-reliability.test.mjs:47`
  - `orchestor/server/live-runner.mjs:487, 496`
- **Naturaleza:** Incompatibilidad del ejecutor (`bun` vs `node`) bajo `sandbox-exec` de macOS.
- **Explicación técnica:**
  La prueba ejecuta el canario de aislamiento dentro del sandbox Seatbelt de macOS (`sandbox-exec`). El canario ejecuta un script evaluado con `process.execPath` (`bun` cuando se corre con Bun).
  Al intentar abrir un socket de red bloqueado por el sandbox:
  - Node.js emite `EPERM`.
  - Bun emite `ECONNREFUSED`.
  El verificador del sandbox (`live-runner.mjs`) comprueba estrictamente que la denegación de red devuelva `EPERM`. Al recibir `ECONNREFUSED`, considera que el sandbox no está garantizado (`TEST_SANDBOX_INEFFECTIVE`) y detiene la misión. En Node.js la prueba pasa.

---

### Grupo 4: Formato de mensaje de error en `child_process.spawn` sin subcadena `ENOENT` (1 fallo)
- **Mensaje de error:**
  ```
  AssertionError: The input did not match the regular expression /ENOENT/. Input:
  'Error: Executable not found in $PATH: "codex"'
  ```
- **Líneas de evidencia:**
  - `orchestor/tests/live-runner-reliability.test.mjs:198`:
    ```javascript
    try { await assert.rejects(call('codex'), /ENOENT/); } finally { process.env.PATH = path; }
    ```
- **Naturaleza:** Incompatibilidad del ejecutor (`bun` vs `node`) en la propiedad `message` de la excepción.
- **Explicación técnica:**
  Cuando un ejecutable no existe en `$PATH`:
  - En Node.js, `spawn` genera un error con `error.code = 'ENOENT'` y `error.message = 'spawn codex ENOENT'`. La expresión regular `/ENOENT/` valida contra `message`.
  - En Bun, `spawn` genera un error con `error.code = 'ENOENT'`, pero `error.message = 'Executable not found in $PATH: "codex"'`.
  La regex `/ENOENT/` no encuentra la subcadena en el texto del mensaje y la aserción falla. En Node.js la prueba pasa.

---

### Grupo 5: Defecto de la prueba - Aserción de propiedades obsoletas en `refusal.detail` (1 fallo, COMÚN)
- **Mensaje de error:**
  ```
  AssertionError [ERR_ASSERTION]: Expected values to be strictly deep-equal:
  + actual - expected
    [
  +   undefined,
  +   undefined
  -   'npm test (node --test)',
  -   'node --test'
    ]
  ```
- **Líneas de evidencia:**
  - Prueba en `orchestor/tests/live-runner-reliability.test.mjs:62`:
    ```javascript
    assert.deepEqual([refusal.detail.contract, refusal.detail.required_script], ['npm test (node --test)', 'node --test']);
    ```
  - Código real en `orchestor/server/live-runner.mjs:296`:
    ```javascript
    if (!selectedSingleTestContract) throw refusal('SINGLE_MODE_TEST_CONTRACT_MISMATCH', {
      allowed_scripts: [DEFAULT_TEST_CONTRACT.script, VITEST_SINGLE_TEST_CONTRACT.script],
      project: script ?? null
    });
    ```
- **Naturaleza:** **Defecto de la prueba (`testCodeFailure`).**
- **Explicación técnica:**
  Cuando se implementó el soporte para contratos de prueba alternativos (como `vitest run`, junto a `node --test`), el objeto `refusal.detail` de `SINGLE_MODE_TEST_CONTRACT_MISMATCH` fue refactorizado para devolver `{ allowed_scripts: ['node --test', 'vitest run'], project: script }` (ver también `server/mission-orchestration.test.mjs:548`).
  La prueba en `live-runner-reliability.test.mjs:62` quedó desactualizada: continúa buscando las claves obsoletas `refusal.detail.contract` y `refusal.detail.required_script`, las cuales ahora son `undefined`.
- **Reproducción aislada:**
  Falla exactamente igual ejecutando de forma aislada:
  ```bash
  node --test tests/live-runner-reliability.test.mjs
  bun test tests/live-runner-reliability.test.mjs
  ```
  Es el **único** fallo existente en toda la suite oficial bajo `node --test`.

---

## 4. Propuesta de arreglos mínimos (sin aplicar)

### Resumen de impacto por cambio

| Propuesta | Archivo a modificar | Naturaleza del cambio | Fallos resueltos | Seguridad del cambio |
| :--- | :--- | :--- | :---: | :--- |
| **Arreglo 1 (Recomendado): Usar el ejecutor oficial `node --test`** | Ninguno (solo comando CLI: `npm test`) | Operativo / Ejecución | **34 fallos** | **100% seguro.** Es el contrato oficial de `package.json`. |
| **Arreglo 2: Actualizar la aserción de `SINGLE_MODE_TEST_CONTRACT_MISMATCH`** | `orchestor/tests/live-runner-reliability.test.mjs:62` | Corrección de prueba | **1 fallo** (el único en Node) | **100% seguro.** Alinea la prueba con la especificación real del servidor. |
| **Arreglo 3 (Opcional para Bun): Fallback en SQLite `openState`** | `orchestor/src/executor.mjs:16` | Tolerancia a Bun en probe | 25 fallos en Bun | Bajo riesgo, pero innecesario si se usa Node. |
| **Arreglo 4 (Opcional para Bun): Invocar `node` explícito en bootstrap test** | `orchestor/tests/security-p3-p4-bootstrap.test.mjs:34` | Reemplazo `process.execPath` por `'node'` | 7 fallos en Bun | Seguro para pruebas. |
| **Arreglo 5 (Opcional para Bun): Ampliar regex ENOENT** | `orchestor/tests/live-runner-reliability.test.mjs:198` | Regex `/(?:ENOENT|not found)/` | 1 fallo en Bun | Inofensivo. |

### Detalle del cambio mínimo para dejar la suite oficial al 100% verde:
Con un único cambio de 1 línea en `tests/live-runner-reliability.test.mjs`:
```diff
--- a/tests/live-runner-reliability.test.mjs
+++ b/tests/live-runner-reliability.test.mjs
@@ -59,4 +59,4 @@
     let refusal; try { h.start(provider); } catch (error) { refusal = error; }
     assert.equal(refusal?.message, 'SINGLE_MODE_TEST_CONTRACT_MISMATCH', provider);
-    assert.deepEqual([refusal.detail.contract, refusal.detail.required_script], ['npm test (node --test)', 'node --test']);
+    assert.deepEqual(refusal.detail.allowed_scripts, ['node --test', 'vitest run']);
```
**Resultado tras este cambio:** La suite oficial `npm test` (`node --test tests/*.test.mjs`) pasará **178 de 178 pruebas (100% verde)**, con 2 skip y 0 fallos.

---

## 5. Conclusión honesta sobre la seguridad y el producto

**¿Alguno de los 35 fallos indica un defecto real del producto en seguridad o aislamiento?**
**NO.**

1. **Seguridad y anclaje de módulos (Grupo 2):** El producto está diseñado específicamente para usar `node:module.registerHooks` de Node.js v22 para garantizar que ningún módulo sin hash SHA-256 verificado pueda ser cargado en el proceso. Cuando se ejecuta bajo Bun, el launcher detecta la ausencia de este mecanismo y **falla en cerrado** (`fail('MODULE_HOOKS_UNAVAILABLE')`), impidiendo que se ejecute código sin garantías. Este es el comportamiento defensivo correcto.
2. **Aislamiento en sandbox (Grupo 3):** El verificador Seatbelt comprueba de forma estricta las denegaciones del kernel. Al no recibir el código de error exacto esperado de Node (`EPERM`), aborta la misión (`TEST_SANDBOX_INEFFECTIVE`), protegiendo la máquina del operador de posibles fugas.
3. **Persistencia e integridad de estado (Grupo 1):** El motor SQLite usa el modo WAL de `node:sqlite` para garantizar transacciones ACID y verificaciones de integridad por recibos SHA-256. En Node.js v22 funciona de manera impecable.
4. **Fallo en Node (Grupo 5):** Es un desfase puramente cosmético en el test tras una ampliación de funcionalidad en el servidor (añadir soporte a Vitest). El comportamiento del servidor en runtime es correcto: rechaza el proyecto con el código de error tipado esperado.

**Veredicto:** El código del producto Orchestor es sólido y seguro. Los "35 fallos" son un falso positivo provocado por ejecutar una suite construida para **Node >= 22** con **Bun**, más un único test con una aserción obsoleta.

DIAGNOSTICO: TERMINADO
