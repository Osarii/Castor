# Fase 1 — Informe de prueba de RTK con salidas reales de Política CR

**Fecha:** 2026-12-17  
**Versión probada:** `rtk 1.4.0` (`rtk-oss` Apache-2.0 y `rtk` completo, desde `rtk-ai/rtk` en GitHub; binarios precompilados instalados en `/tmp/rtk-eval/`, nunca globales y sin tocar `~/.codex`).  
**Codex probado:** `codex-cli 0.177.4` en `CODEX_HOME` temporal.  
**Script reproducible (solo Bun):** [medir.ts](./medir.ts) · **Muestras sanitizadas (10):** [muestras/](./muestras/)

---

## 1. Resumen ejecutivo y recomendación

**Recomendación:** **Integrar solo de forma selectiva (para pruebas, compilación y git) — y únicamente después de implementar la Fase 2 (tope propio del motor).**

- **Dónde RTK brilla:** en `cargo test --lib` (**-99.9%**, 72 KB → 53 B), `bun test` completo (**-83.4% a -98.9%**, 140.6 KB → 1.54 KB conservando fallos, archivo:línea y `rtk recall`), y `git diff` (**-85.0% a -97.3%**). A diferencia de un recorte ciego de cabecera/cola, RTK conserva semánticamente el fallo exacto.
- **Dónde RTK NO ayuda en el caso real de Política CR:** al analizar los **449 comandos** ejecutados por Codex en Política CR Fase 2, el hook de RTK solo reescribe **137 (30.5%)** — y entre los **272 comandos pesados** que saturaron el registro de actividad, solo reescribe **85 (31.3%)**. El **68.7% restante** (scripts `bun -e '...'` que vuelcan JSON, heredocs `bun - <<'BUN'`, `sed`, `swift -e`) pasa **0% filtrado**. Además, `cat` → `rtk read` ahorró **0%** sobre los archivos grandes de documentación/datos, y un `git diff` de 11 MB aún quedó en **302 KB** tras RTK.
- **Licencia limpia confirmada:** `rtk-oss` es **100% Apache-2.0**, incluye **todos los filtros de comandos** (idéntico byte a byte al binario completo en las 15 pruebas) y tiene binarios oficiales precompilados para macOS arm64, macOS x86_64 y Windows x86_64.
- **Trampa encontrada con Codex + Seatbelt:** `--ignore-user-config` **no** desactiva `$CODEX_HOME/hooks.json`, pero `codex exec` ignora silenciosamente el hook por falta de confianza salvo que se pase `--dangerously-bypass-hook-trust` (lo cual obliga a bloquear `<worktree>/.codex` en Seatbelt para no ejecutar hooks de un repositorio no confiable). Dentro de Seatbelt, RTK funciona al 100% siempre que el binario esté en `lectura_rx` y se pasen `RTK_DB_PATH` y `RTK_RECALL_DB` dentro de `CODEX_HOME`.
- **Hallazgo colateral (sin instalar nada):** `fiber-rs/src/isolation/macos.rs` llama a `.env_clear()`, ocultando variables como `AI_AGENT=1`. Sin `AI_AGENT=1`, Bun 1.4.5 imprime todas las líneas `(pass)` (140.6 KB en `prototipo/`); con solo pasar `AI_AGENT=1` al entorno de Codex, `bun test` baja a 12.6 KB (**-91%**) sin binarios externos ni hooks.

> **Decisión pendiente para Jared antes de Fase 3:** aprobar si se integra `rtk-oss` en Fase 3 (acotado a pruebas/build/git, con `exclude_commands = ["cat", "head", "tail"]` y bloqueo de `<worktree>/.codex`) o si se priorizan primero Fase 2 (`tool_output_token_limit` / envoltorio + `AI_AGENT=1`) y Fases 4–7 antes de cargar ~17 MB de binarios multiplataforma en los instaladores de Tauri.

---

## 2. Licencia, ediciones, binarios y telemetría (verificado en v1.4.0)

| Aspecto | Verificación en `rtk-ai/rtk` (`v1.4.0`) |
|---|---|
| **Identidad del proyecto** | `rtk-ai/rtk` (rama `develop`, release `v1.4.0`). `rtk gain` funciona y muestra el tablero de ahorro (confirmado: no es el crate homónimo de crates.io). |
| **Edición `rtk` completa** | **Apache-2.0 + BUSL-1.1** (`LICENSE` + `LICENSE-ENGINE`). Vincula `rtk-engine` (`engine/`, BUSL-1.1, Change Date `2030-09-09` → Apache-2.0). Su *Additional Use Grant* **prohíbe** redistribuir o ofrecer `rtk-engine` dentro de un producto o servicio comercial a terceros sin licencia de RTK AI Labs. **No apta para empaquetar en Quimera.** |
| **Edición `rtk-oss`** | **Apache-2.0 únicamente** (solo trae `LICENSE`; compilada con `--no-default-features`, sin `rtk-engine` en `Cargo.toml`). **Apta para distribuir con Quimera.** |
| **¿Qué omite `rtk-oss`?** | Solo `rtk pipeline`, `rtk methods`, `rtk tasks`, compresión `PostToolUse` (Read/MCP del agente) y el asistente del daemon `rtk-proxy` (BUSL-1.1). Verificado en fuente (`grep 'feature = "engine"' src/cmds/` → **0 coincidencias**) y en las 15 pruebas: **100% de los filtros CLI, `rtk hook codex`, `rtk gain`, `rtk recall`, `rtk bypass` y `rtk rewrite` son idénticos byte a byte a la edición completa.** |
| **Soporte de `bun test`** | **SÍ existe en v1.4.0** (`src/cmds/js/bun_cmd.rs`, `TestEcosystem::Bun`), aunque la documentación web (`what-rtk-covers.md`) aún no lo lista. `rtk rewrite -- "bun test"` reescribe a `rtk bun test`. `bun -e` y heredocs **no** se reescriben. |
| **Binarios precompilados `v1.4.0`** | Confirmados en GitHub Releases para las 3 plataformas objetivo: `rtk-oss-aarch64-apple-darwin.tar.gz` (5.39 MB / 11 MB descomprimido), `rtk-oss-x86_64-apple-darwin.tar.gz` (5.85 MB), `rtk-oss-x86_64-pc-windows-msvc.zip` (6.15 MB). Todos incluyen `LICENSE` junto al ejecutable. |
| **Telemetría** | **Apagada por defecto.** Verificado con `rtk telemetry status` en `HOME` limpio: `consent: never asked`, `enabled: no`. Además respeta `RTK_TELEMETRY_DISABLED=1`. |
| **Cálculo de `rtk gain`** | Estima tokens como `ceil(bytes / 4.0)` (`text/src/lib.rs:84`). **Nota:** el `summary` de `rtk gain --all --format json` excluye salidas gigantes que superan el tope de ~30k caracteres (`oversized_excluded`), aunque sí se listan en la tabla `By Command (unfiltered)`. |

---

## 3. Auditoría de registros reales de Política CR

### 3.1 Identificación de los JSONL en `objetivos-actividad/`

Se verificó a qué objetivo pertenece cada JSONL pesado en `~/Library/Application Support/cr.castor.fde/fiber/objetivos-actividad/`:

- `c0bb8110-f497-475c-a0b0-1c0b11800d8e.jsonl` (9.87 MB) → **Quimera Play** (no Política CR).
- `d7347b7f-2c40-42ae-9eba-b91880393620.jsonl` (9.60 MB) → **Quimera Play** (no Política CR).
- `59b45200-156d-4917-95e8-e190ec2257e6.jsonl` (5.69 MB) → **erp-crm** (no Política CR).
- **Política CR** (`objetivo f392b12b-c31b-4cbd-9daa-4084d9c77d8a`, fase 2 «Archivo electoral, partidos, figuras e historia de Costa Rica»):
  - **`a6c0202b-2e40-4bba-a2c1-0aba3ff6cc60.jsonl` (4.14 MB — registro más grande de Política CR)**
  - `2745312b-905d-426e-b332-9ee2b9df7ccf.jsonl` (3.03 MB)
  - `a83d89a7-f0f8-427c-9457-560e1e11703d.jsonl` (2.96 MB)
  - `42707f0d-1606-42cb-b45d-9915c7ec02c3.jsonl` (2.58 MB)

**Detalle técnico del formato de `objetivos-actividad/`:** `fiber-rs/src/actividad_corrida.rs` trunca cada evento `salida` (donde viene el JSON `command_execution` de Codex) a `LIMITE = 4096` bytes, y `proveedor_real/invocacion.rs` trunca cada evento `archivo` (diff) a 32 KiB (`Diff truncado a 32 KiB`: 96 en `a6c0202b`, 242 en toda la fase 2). Para medir los tamaños reales sin truncar, se reconstruyó el snapshot exacto de fase 2 en `/tmp/rtk-eval/politica-cr-f2/` aplicando los 18 parches de `objetivos-resultados/a6c0202b-…json` (11.4 MB) sobre una copia de solo lectura del repositorio, y se ejecutaron los comandos en un entorno limpio equivalente al `.env_clear()` de `fiber-rs/src/isolation/macos.rs`.

### 3.2 Distribución de comandos en Política CR Fase 2 (449 comandos reales)

Pasando los **449 eventos `command_execution`** de los cuatro intentos principales de fase 2 por `rtk rewrite --`:

| Categoría de comando | Total | Pesados (`≥4 KB` en log) | ¿Reescrito por hook RTK? |
|---|---:|---:|---|
| `bun -e` (scripts inline leyendo/volcando JSON) | 201 (44.8%) | 106 | **No (0%)** |
| Heredoc / compuesto (`bun - <<'BUN'`, etc.) | 68 (15.1%) | 49 | **No (0%)** |
| `cat` / `sed` / `head` / `tail` | 65 (14.5%) | 58 | Parcial (`cat` → `rtk read`, 0% ahorro; `sed` no) |
| `bun test` | 43 (9.6%) | 29 | **Sí** (`rtk bun test`) |
| Otros scripts/shell (`swift -e`, `setopt`, `python3`) | 35 (7.8%) | 22 | **No (0%)** |
| `ls` / `pwd` / `wc` (en cadenas con `cat`) | 18 (4.0%) | 3 | Parcial (`ls`, `wc`) |
| `rg` / `grep` | 9 (2.0%) | 4 | **Sí** (`rtk rg`) |
| `git` | 7 (1.6%) | 1 | **Sí** (`rtk git …`) |
| `curl` | 3 (0.7%) | 0 | Parcial |
| **Total interceptado por `rtk rewrite`** | **137 / 449 (30.5%)** | **85 / 272 (31.3%)** | **68.7% de los comandos pesados queda sin tocar** |

---

## 4. Resultados de medición: 10 muestras de Política CR + 5 pruebas del encargo

Todas las pruebas se ejecutaron con `rtk-oss v1.4.0` y se repitieron con `rtk v1.4.0` completo (`oss == full` fue **`true` en 15 de 15 casos**). Las 10 muestras sanitizadas de Política CR están en [muestras/](./muestras/).

### 4.1 Las 10 muestras más representativas de Política CR (`a6c0202b`)

| ID | Muestra / Comando (origen) | Hook | Bytes antes | Bytes después | Ahorro | Código salida | ¿Perdió algo importante? |
|---|---|---:|---:|---:|---:|---:|---|
| M01 | `bun test` completo Política CR F2, 483 612 `expect()` (`a6c0202b` L36/L83) · [01-bun-test-completo.txt](./muestras/01-bun-test-completo.txt) | Sí | 5 319 | 881 | **83.4%** | `1 → 1` | **No.** Conserva test fallido, diff Expected/Received completo, archivo:línea, resumen `39 pass / 1 fail` y `rtk recall`. (Duplica 1 línea de título `(fail)`). |
| M02 | `bun test tests/cobertura-electoral.test.js` (`a6c0202b` L151) · [02-bun-test-cobertura-fallo.txt](./muestras/02-bun-test-cobertura-fallo.txt) | Sí | 2 568 | 786 | **69.4%** | `1 → 1` | **No.** Conserva fallo exacto, diff de los 10 partidos faltantes, línea y `rtk recall`. |
| M03 | `cat docs/cobertura-electoral.md docs/verificacion-historica.md && wc -c datos/*.json && cat tests/cobertura-electoral.test.js` (`a6c0202b` L73) · [03-cat-docs-y-tests-encadenado.txt](./muestras/03-cat-docs-y-tests-encadenado.txt) | Sí (`rtk read`/`wc`) | 78 292 | 78 093 | **0.3%** | `0 → 0` | No perdió nada, pero **tampoco ahorró nada** (solo ~200 B del `wc`). |
| M04 | `cat docs/cobertura-electoral.md` (`a6c0202b` L32/L73) · [04-cat-cobertura-electoral.txt](./muestras/04-cat-cobertura-electoral.txt) | Sí (`rtk read`) | 42 714 | 42 714 | **0.0%** | `0 → 0` | No perdió nada; **0% de compresión** en Markdown. |
| M05 | `rg -n 'principal\|aceptación\|...' tests/cobertura-electoral.test.js; sed -n '1,120p' tests/partidos.test.js; sed -n '1,100p' tests/figuras.test.js` (`a6c0202b` L34) · [05-rg-y-sed-encadenado.txt](./muestras/05-rg-y-sed-encadenado.txt) | Parcial (`rg` sí, `sed` no) | 13 479 | 13 100 | **2.8%** | `0 → 0` | Solo `rg` bajó (`2 269 → 1 890 B`, -16.7%); **`rtk rg` trunca líneas largas a ~80 caracteres (`...`)**, lo que puede cortar el final de una expresión buscada. `sed` quedó intacto. |
| M06 | `bun -e` volcado JSON de 5 figuras (`a6c0202b` L98) · [06-bun-e-figuras-json.txt](./muestras/06-bun-e-figuras-json.txt) | **No** | 14 123 | 14 123 | **0.0%** | `0 → 0` | No interceptado por el hook. |
| M07 | `bun -e` volcado JSON de cronologías (`a6c0202b` L149) · [07-bun-e-cronologias-json.txt](./muestras/07-bun-e-cronologias-json.txt) | **No** | 48 133 | 48 133 | **0.0%** | `0 → 0` | No interceptado por el hook. |
| M08 | `bun -e` volcado JSON de elecciones 1942/1948 (`a6c0202b` L176) · [08-bun-e-elecciones-json.txt](./muestras/08-bun-e-elecciones-json.txt) | **No** | 67 270 | 67 270 | **0.0%** | `0 → 0` | No interceptado por el hook. |
| M09 | `bun -e` volcado JSON completo `datos/censo-electoral.json` (patrón 1–1.7 MB F2) · [09-bun-e-censo-json-cabecera.txt](./muestras/09-bun-e-censo-json-cabecera.txt) | **No** | 1 390 899 | 1 390 899 | **0.0%** | `0 → 0` | No interceptado por el hook. *(Nota: invocando manualmente `rtk json datos/censo-electoral.json`, baja a **7 273 B / -99.5%**, devolviendo solo el esquema/muestra del JSON, no los registros).* |
| M10 | `git diff` de 4 archivos de datos/docs/tests (`a6c0202b` diffs F2) · [10-git-diff-datos-grande.txt](./muestras/10-git-diff-datos-grande.txt) | Sí | 325 866 | 48 959 | **85.0%** | `0 → 0` | **Aceptable.** Conserva `--stat` de todos los archivos, primeros bloques de cambios, conteo `... (N additions truncated)` y pista `rtk git diff --no-compact`. |

### 4.2 Las 5 pruebas adicionales exigidas en la Tarea 4

| ID | Prueba | Hook | Bytes antes | Bytes después | Ahorro | Código salida | ¿Perdió algo importante? |
|---|---|---:|---:|---:|---:|---:|---|
| E01 | `bun test` completo en `prototipo/` (1 241 pruebas, 12 fallos, entorno limpio) | Sí | 140 622 | 1 540 | **98.9%** | `1 → 1` | **Matiz:** conserva código `1`, resumen `1229 pass / 12 fail`, los primeros 10 nombres de fallo y primeros diffs + `rtk recall`, pero **recorta a partir del fallo #11 (`... +2 more failures`) y el cuerpo de los demás (`... +82 more`)**. Recuperable con `rtk recall <hash>`. |
| E02 | `bun test <archivo>` con fallo forzado (25 pass + 1 fail) | Sí | 2 108 | 530 | **74.9%** | `1 → 1` | **No.** Conserva nombre exacto del fallo, diff `completos: 25 vs 14`, línea, resumen y `rtk recall`. |
| E03 | Script propio JSON > 1 MB (`bun emitir-json-1mb.ts`, 3 500 registros) | **No** | 1 151 016 | 1 151 016 | **0.0%** | `0 → 0` | **No interceptado.** Confirma que cualquier script propio sigue inundando el historial sin Fase 2. |
| E04 | `cargo test --lib` en `prototipo/fiber-rs` (763 pruebas, 16 ignoradas) | Sí | 71 977 | 53 | **99.9%** | `0 → 0` | **No.** Emite `cargo test: 763 passed, 16 ignored (1 suite, 39.75s)`. |
| E05 | `git diff` grande completo de Política CR F2 (18 archivos) | Sí | 11 016 114 | 301 796 | **97.3%** | `0 → 0` | Conserva `--stat` y muestras + pista `--no-compact`, pero **301.8 KB sigue siendo excesivo** (~75k tokens) para un turno de Codex sin tope propio. |

### 4.3 Salida de `rtk gain` tras el lote de pruebas

```text
Total commands:    6   (7 salidas >30k chars marcadas como oversized_excluded en el summary)
By Command (unfiltered):
 1. rtk git diff              1   2.7M   97.3%    69ms
 2. rtk json                  1 345.9K   99.5%     2ms
 3. rtk git diff datos/pa...  1  69.3K   85.0%    12ms
 4. rtk bun test              2  35.9K   98.3%    3.9s
 5. rtk cargo test --lib      1  18.0K   99.9%   39.8s
 6. rtk bun test tests/co...  1    445   69.3%    47ms
 7. rtk bun test /tmp/rtk...  1    394   74.8%     4ms
 8. rtk wc -c datos/afirm...  1     49   25.4%     0ms
 9. rtk read                  4      0    0.0%     0ms
```

**Observación importante para Fase 3 (lectura de ahorro en recibo):** el campo `summary.total_saved` de `rtk gain --all --format json` excluye cualquier ejecución con entrada `>30k` chars (`oversized_excluded: 7`, reportando solo `1,997` tokens en `summary` pese a que `git diff` y `bun test` ahorraron >2.8 M tokens en `by_command`). Si se muestra «RTK ahorró ~X tokens» en la tarjeta de fase, habría que sumar también los comandos grandes o tener en cuenta `oversized_excluded`.

---

## 5. Prueba del hook con Codex (`--ignore-user-config`)

Se ejecutó `rtk init -g --codex` sobre un `CODEX_HOME` temporal (sin tocar `~/.codex`). Esto creó:
- `$CODEX_HOME/hooks.json` (`PreToolUse`, matcher `"Bash"`, comando `"rtk hook codex"`)
- `$CODEX_HOME/RTK.md` (instrucción corta de lectura de salidas condensadas y `rtk bypass`)
- `$CODEX_HOME/AGENTS.md` (referencia `@$CODEX_HOME/RTK.md`)

Luego se lanzó el binario real **`codex-cli 0.177.4`** contra un servidor HTTP local simulado de Responses API (sin gastar cuota real) que pidió ejecutar `git status`:

| Escenario | `--ignore-user-config` | `--dangerously-bypass-hook-trust` | ¿Se disparó `$CODEX_HOME/hooks.json`? | Comando ejecutado | Tokens vistos por el modelo |
|---|---:|---:|---:|---|---:|
| A (banderas actuales de Quimera) | Sí | No | **NO** | `git status` | 47 |
| B (Quimera + bypass hook trust) | Sí | **Sí** | **SÍ** | `rtk git status` | **5 (-89.4%)** |
| C (sin `--ignore-user-config`) | No | No | **NO** | `git status` | 47 |
| D (sin ignore + bypass hook trust) | No | **Sí** | **SÍ** | `rtk git status` | **5 (-89.4%)** |

**Conclusiones clave sobre Codex:**
1. **`--ignore-user-config` NO desactiva `$CODEX_HOME/hooks.json`** (solo omite `$CODEX_HOME/config.toml`).
2. **Lo que bloquea el hook en `codex exec` es la confianza de hooks (*hook trust*):** en modo no interactivo, Codex 0.177.4 ignora silenciosamente `$CODEX_HOME/hooks.json` a menos que se pase **`--dangerously-bypass-hook-trust`**.
3. **Advertencia de seguridad:** activar `--dangerously-bypass-hook-trust` también permitiría ejecutar un `.codex/hooks.json` presente dentro del repositorio del proyecto. Si se habilita en Fase 3, Quimera **debe denegar `<worktree>/.codex`** en `SolicitudAislada.denegadas` (igual que ya deniega `<worktree>/.gemini` en `fiber-rs/src/agents.rs:311`) y fijar la ruta absoluta del binario `rtk` empaquetado en `$CODEX_HOME/hooks.json`.
4. **Alternativa si no se quiere `--dangerously-bypass-hook-trust`:** prefijo explícito en `AGENTS.md` / consigna (p. ej. pedir `rtk bun test` / `rtk cargo test`), aunque es menos fiable que el hook automático porque depende de que el modelo lo recuerde.
5. **Dato útil para Fase 2:** inspeccionando `codex-cli 0.177.4` se confirmó que ya existe la clave de configuración **`tool_output_token_limit`** (a evaluar e integrar en Fase 2).

---

## 6. Prueba dentro del aislamiento Seatbelt (`ModoAislamiento::NativoDelAgente`)

Se probó `rtk-oss` (ubicado en una carpeta de recursos simulada `Quimera.app/Contents/Resources/bin/rtk`, fuera de `/usr` y `/opt/homebrew`) dentro del perfil Seatbelt real generado por `fiber-rs/src/isolation/macos.rs` + `privado.rs`:

| Caso en `sandbox-exec` | Resultado | Detalle |
|---|---|---|
| Sin redirigir la base de datos (ruta por defecto `~/Library/Application Support/rtk`) | Filtrado fail-open, **`rtk gain` falla (`exit=1`)** | `Failed to create the tracking DB directory: .../Library/Application Support/rtk: Operation not permitted`. |
| Con carpeta del binario `rtk` en `lectura_rx` + `RTK_DB_PATH="$CODEX_HOME/rtk-history.db"` + `RTK_RECALL_DB="$CODEX_HOME/rtk-recall.db"` | **OK (`exit=0`)** | `rtk git status`, `rtk bun test` (crea `rtk-recall.db` en `CODEX_HOME`), `rtk recall <hash>` y `rtk gain --all --format json` funcionan dentro de Seatbelt sin abrir escritura fuera de `CODEX_HOME`. |
| **Prueba punta a punta:** `sandbox-exec` → `codex exec --ignore-user-config --dangerously-bypass-hook-trust` → `PreToolUse` → `rtk hook codex` → `rtk git status` | **OK (`exit=0`, 2 turnos)** | El hook reescribió `git status` → `rtk git status`, el modelo vio `* main\n?? nuevo.txt` (5 tokens, -89.4%) y `rtk-history.db` se escribió limpiamente dentro de `CODEX_HOME`. |

**Requisitos exactos para Fase 3 en `construir_solicitud_codex`:**
- Añadir el directorio del binario `rtk-oss` a `lectura_rx` y al inicio de `PATH`.
- Añadir `<worktree>/.codex` a `denegadas` (para aislar `--dangerously-bypass-hook-trust`).
- Pasar en `env`:
  - `RTK_DB_PATH=<codex_home>/rtk-history.db` (o por intento para aislar la medición)
  - `RTK_RECALL_DB=<codex_home>/rtk-recall.db`
  - `RTK_TELEMETRY_DISABLED=1`
  - `RTK_SUPPRESS_HOOK_WARNING=1`
- No hace falta ampliar `escritura_rw`: `CODEX_HOME` ya está en `escritura_rw` y exento del bloqueo de `cr.castor.fde` en `privado.rs`.

---

## 7. Conclusión final para la revisión de Jared

1. **Fase 2 (tope propio + reglas de consigna + `AI_AGENT=1`) es indispensable e irremplazable:** resuelve el **68.7%** de los comandos pesados de Política CR (`bun -e`, heredocs, JSON >1 MB) y los `git diff` gigantes que RTK no acota lo suficiente.
2. **`rtk-oss` (Apache-2.0) sí aporta valor real y comprobado como segunda capa selectiva** para `bun test`, `cargo test`, compiladores y `git diff/status/log`, donde su compresión semántica (-69% a -99.9% con `rtk recall`) supera ampliamente a un recorte ciego.
3. Si Jared aprueba continuar con RTK en Fase 3, se recomienda:
   - Empaquetar **`rtk-oss`** (Apache-2.0, sin `rtk-engine`), excluyendo `cat`/`head`/`tail` (`exclude_commands`) porque no ahorran nada.
   - Integrarlo mediante `$CODEX_HOME/hooks.json` + `--dangerously-bypass-hook-trust` **solo junto con `<worktree>/.codex` en `denegadas`**.
   - Mantener `RTK_DB_PATH` y `RTK_RECALL_DB` dentro de `CODEX_HOME` y `RTK_TELEMETRY_DISABLED=1`.
