# Registro de fallos · Encargo 75

Cada incidente se agrega a `registro-fallos/AAAA-MM.jsonl`, junto a `objetivos-actividad/`, en el directorio de datos local. No requiere red ni una base de datos. `version: 1`; fecha Unix en segundos y mes UTC. La versión procede de Cargo; `quimera_commit` es `null` porque Fiber no tiene un mecanismo existente para embeberlo. Nunca se ejecuta Git para obtener esa versión.

El registro contiene proyecto (id/nombre), misión, fase (id/título), intento, proveedor/modelo y rol, evento, motivo original saneado (2000 caracteres), culpa, subcausa y regla. Se permiten valores nulos cuando aún no existe misión, modelo o evidencia. No se inventa un modelo. La evidencia tiene cinco campos: comando, código de salida, archivo, criterio y últimas líneas (20 como máximo, 300 caracteres por línea). No se guardan diffs. Todo el documento pasa por `secretos::redactar_json` antes de truncarse. Los archivos nuevos usan los permisos privados de `datos_locales`.

Las escrituras se serializan dentro del proceso y usan un candado de archivo sin espera entre procesos. La guardia libera explícitamente el candado incluso si un hijo heredó el descriptor durante un `fork`, siguiendo el patrón del almacén de objetivos. Un candado ocupado produce un aviso y la fase continúa.

## Puntos de enganche y unicidad

* `JsonObjetivosStore::cambiar_con_detalle`: compara la fase anterior y la ya persistida. `cambiar` y `StorePorOperacion` delegan aquí; no registran por su cuenta. Una conciliación que conserva estado, motivo e intento no genera otro incidente. La escritura del registro ocurre después de confirmar la transacción y sus errores solo producen un aviso. No cambia el resultado ni el estado.
* `ProveedorMision::registrar_reparacion`: se invoca cuando la orquestación va a enviar una reparación, con el diagnóstico existente de pruebas/auditoría. El proveedor real agrega el incidente usando el mismo directorio y misión de la actividad. El ciclo de reparación conserva el número del intento de la fase. Cada asignación que recibe reparación es un incidente distinto.
* Se observan fallo, auditoría fallida/incompleta, parcial, bloqueo, espera por cuota, fallo reencolado, interrupción/cancelación y descarte. Una actualización normal de metadatos o un cambio a verificada no añade incidentes.

La evidencia de la corrida aporta los códigos existentes sin cambiar el motivo original guardado. Para atribuir una exigencia imposible se verifica la intersección entre `authorized_files`, los `write_scope` y los archivos de aceptación protegidos, usando `scope_audit`. Una ruta que el agente modificó por su cuenta no se convierte en una exigencia del criterio.

## Tabla ordenada de reglas

La función pura `clasificar` no consulta archivos, variables de entorno, red, reloj ni agentes. El punto de enganche resuelve primero los permisos efectivos con `scope_audit` y le entrega las rutas exigidas que están bloqueadas. Las reglas de contexto preceden a las de texto. Entre las coincidencias textuales se toma la primera en orden, salvo que existan señales de distintas culpas con la misma fuerza: D03 devuelve indeterminado. Una mención genérica al auditor no prueba que el criterio sea cumplible. Las reglas desconocidas no culpan a la IA.

| Regla | Clasificación | Subcausa | Ejemplo de diagnóstico |
| --- | --- | --- | --- |
| D01 | indeterminado | cancelada_por_operador | `Misión cancelada por el operador`; `SILENCIO: Reinicio solicitado por el operador` |
| D02 | indeterminado | motivo_vacio | Texto vacío o espacios |
| E01 | entorno | cuota | `CEREBRO_CUPOS_ESPERA: codex sin cuota`, `429`, `usage limit` (detector existente del proveedor) |
| M00 | motor | criterio_imposible_por_alcance | Criterio `bun.lock versionado`, alcance `src/**` |
| M11 | motor | reparacion_sin_salida | Misma causa tres veces consecutivas y misma huella del contenido |
| M01 | motor | perdida_estado | `El worktree de la fase se perdió; revise y vuelva a ejecutarla` |
| M02 | motor | alcance | `MANIFEST_SCOPE_EMPTY: asignación 'a' sin write_scope` |
| M03 | motor | snapshot | `El árbol preparado para guardar difiere del árbol auditado` |
| M04 | motor | instalacion_dependencias | `BLOQUEO: PREPARACION_SIN_APROBAR`; `NECESITA_DEPENDENCIA:` |
| M05 | motor | git_worktree | Fallo al crear el worktree; base Git inválida |
| M06 | motor | integracion | `CONFLICTO_INTEGRACION: la rama ... no se integra limpiamente` |
| M07 | motor | manifiesto | `BLOQUEO: el manifiesto no es válido contra la nueva base` |
| M08 | motor | checkpoint | `CHECKPOINT_INVALIDO` |
| M09 | motor | sandbox | `TEST_SANDBOX_CANARY_FAILED` |
| M10 | motor | presupuesto_invocaciones | `BLOQUEO: presupuesto de invocaciones agotado`; `BUDGET_EXHAUSTED` |
| I01 | ia | no_compila | Salida del compilador `could not compile` |
| I02 | ia | pruebas_fallan | `TESTS_REQUIRED_FOR_PASS: Las pruebas del candidato fallaron.` |
| I03 | ia | se_rindio | `IMPLEMENTER_NO_CHANGES` o declaración explícita de que no puede completar |
| I04 | ia | silencio_agente | `SILENCIO: El agente dejó de responder…` sin reinicio del operador |
| I05 | ia | fuera_de_alcance | `SCOPE_VIOLATION: OUT_OF_SCOPE ...` sin exigencia imposible |
| E02 | entorno | red | `could not resolve host`, `ENETUNREACH` |
| E03 | entorno | disco | `ENOSPC`, `No space left on device` |
| E04 | entorno | permiso_sistema | `Permission denied`, `EPERM` |
| I06 | ia | criterio_incumplido | `AUDITOR_REPAIR` con rutas exigidas conocidas y permitidas |
| D03 | indeterminado | sin_regla | Señales textuales de distinta culpa: `SILENCIO: permission denied` |
| D04 | indeterminado | sin_regla | Cualquier motivo desconocido |

M11 usa SHA-256 del contenido de los archivos cambiados (incluidos nuevos, eliminados y destinos de enlaces), por corrida. Una causa distinta, un contenido distinto o una lectura fallida reinician la secuencia. Ni los nombres de archivo iguales ni `Tarea.repetidos` bastan para inferir que no hubo cambios. El historial se reinicia con el proveedor de la corrida.

El caso de los encargos 61–67 y Mini Tickets 2, fase 2, queda fijado en una prueba: exigir `bun.lock versionado` mientras el motor bloquea `bun.lock` es **motor / criterio_imposible_por_alcance**. No se importa ni modifica el historial real.

## Consultas de solo lectura

MCP `fallos_resumen`: `desde` (`AAAA-MM-DD`, inclusive, UTC), `proyecto` (id o nombre), `agente` (proveedor o modelo), `clasificacion`, `limite` (predeterminado 10; máximo 1000). Devuelve total filtrado, conteo/porcentaje sobre ese total por clasificación y subcausa, las tres subcausas de motor más frecuentes y los incidentes más recientes. El límite solo afecta a recientes. Sus motivos tienen como máximo 200 caracteres, sin evidencia completa. Las líneas inválidas se cuentan y omiten; no se reparan ni se escriben archivos al consultar. Un directorio inexistente devuelve cero sin crearlo.

```zsh
zsh scripts/resumen-fallos.zsh /ruta/datos --desde 2026-12-01
CASTOR_DATA_DIR=/ruta/datos zsh scripts/resumen-fallos.zsh
zsh scripts/resumen-fallos.zsh scripts/muestras/fallos
```

El script usa zsh y awk, sin Node ni jq. Solo lee los campos escalares del formato v1 que genera Rust; no interpreta texto libre ni reclasifica motivos. El orden de las subcausas en awk no está garantizado. Se puede pasar la carpeta o usar `CASTOR_DATA_DIR` / `ORCHESTOR_DATA_DIR`.

## Presentación y compatibilidad

No se agrega UI. `clasificadorFalloModelo.ts` y `causaNoCompletada` permanecen intactos: presentan diagnósticos humanos, no atribuyen culpa. La culpa se calcula una sola vez en Rust y las consultas leen los enums guardados; no existe un clasificador de culpa en TypeScript. El detector textual de cuota reutiliza el del proveedor Rust. No se alteran formatos existentes ni se añaden dependencias.

## Archivos del cambio

| Archivos | Función |
| --- | --- |
| `fiber-rs/src/registro_fallos.rs` | Tipos v1, saneamiento y append mensual |
| `fiber-rs/src/registro_fallos/clasificacion.rs` | Función pura, reglas ordenadas y subcausas cerradas |
| `fiber-rs/src/registro_fallos/transiciones.rs` | Diferencia entre estados, identidad y evidencia de la corrida |
| `fiber-rs/src/registro_fallos/consulta.rs` | Filtros, conteos, porcentajes y recientes |
| `fiber-rs/src/registro_fallos/tests.rs` | Reglas, persistencia, unicidad, fallos de escritura y script |
| `fiber-rs/src/actividad_corrida.rs`, `fiber-rs/src/lib.rs` | Reutilizar `nombre_seguro` y exportar el módulo |
| `fiber-rs/src/objetivos_store.rs` | Enganche único después de guardar la transición |
| `fiber-rs/src/mission_orchestration.rs` | Aviso al comenzar una reparación con motivos ya existentes |
| `fiber-rs/src/proveedor_real.rs`, `fiber-rs/src/proveedor_real/registro_fallos.rs` | Contexto real e historial de contenido de las reparaciones |
| `fiber-rs/src/mcp/herramientas.rs`, `fiber-rs/src/mcp/mod.rs`, `fiber-rs/src/mcp/tests.rs` | Registro, despacho y prueba de solo lectura de MCP |
| `scripts/resumen-fallos.zsh`, `scripts/muestras/fallos/registro-fallos/2025-01.jsonl` | Consulta sin Node y muestra reproducible |
| `docs/registro-fallos.md` | Contrato, tabla de reglas y verificación |

## Verificación contra el último commit de la rama

Base medida antes de editar: `19802e5e` (encargo 74). No se eliminó ni se ignoró ninguna prueba. Las pruebas nuevas son de Rust: 41 del módulo (incluida la herencia del candado), 2 del historial y 1 del despacho MCP: 44 en total.

| Comprobación | Antes | Después |
| --- | --- | --- |
| Fiber `cargo test --lib --tests --no-fail-fast` | 703 aprobadas: 619 biblioteca + 84 integración; 20 fallos, 11 ignoradas | 747 aprobadas: 663 biblioteca + 84 integración; mismos 20 fallos, 11 ignoradas |
| Tauri `cargo test` | 241 aprobadas, 11 fallos, 2 ignoradas | 241 aprobadas; mismos 11 fallos, 2 ignoradas |
| `bun test` | 1196 aprobadas, 0 fallos; 260 archivos | 1196 aprobadas, 0 fallos; 260 archivos |
| `bun run check` | Base 74: 0 errores, 0 avisos | 0 errores, 0 avisos |
| `bun scripts/lineas.ts` | Base 74: 1298 archivos, máximo 939 | 1304 archivos, máximo 945; ninguno supera 950 |
| Script sobre muestra versionada | No existía | Total 2; motor 1 (50 %), IA 1 (50 %); filtro desde fecha y total cero comprobados |

Los fallos anteriores y posteriores se compararon por nombre, sin nuevos casos fallidos. Los fallos existentes corresponden principalmente al sandbox y a listeners que este entorno no permite, además de los dos casos de fases ya indicados en `_comun-apps-e2e.md`. El `cargo test` general de Fiber sigue sin compilar el ejemplo preexistente `examples/medir_actividad.rs` por el campo `uso_en_curso` faltante; se conserva tal como exige el documento común y se usa la misma suite `--lib --tests --no-fail-fast` para comparar conteos. No se atribuye una ejecución completamente verde a estas suites.

Resumen del cambio:
1. Se agrega un incidente local por transición o reparación, sin cambiar la ejecución si falla el registro.
2. Se clasifica con reglas deterministas y contexto efectivo del motor, preservando la incertidumbre.
3. Se fija el caso `bun.lock versionado` como culpa del motor y se sanea toda la evidencia persistida.
4. MCP y zsh consultan los incidentes sin escribir, con filtros, conteos y porcentajes.
5. Se conserva la UI y `causaNoCompletada`; no se crean commits ni se hace push.
