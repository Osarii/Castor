# Banco de pruebas de Quimera

Medición local del 6 de diciembre de 2026. Base de Fiber `836d7983a95fa0b3729272df1722723d0c304e31`, con los cambios locales del banco y del worktree. El equipo reportó macOS 14.3.1 (23D60), Intel x86_64h, 6 núcleos físicos, 12 procesadores lógicos y 16 GiB de RAM. El volumen APFS reportó 466 GiB de capacidad y 71 GiB disponibles. `hostinfo` aportó CPU y memoria porque el entorno bloquea `sysctl`.

El entorno tenía Git de Apple 2.39.3, Cargo 1.99.1, Bun 1.4.4, Codex 0.172.0, Claude Code 2.1.333 y Antigravity 1.5.24. La escala, las caídas y la prueba del arnés se ejecutaron sin llamadas a modelos. En el histórico, los recibos de Cafetería y DropZone registraron `claude-opus-5-5` para Claude. Varios recibos de Codex y Antigravity carecen de modelo o de uso.

Los comandos se ejecutan desde `prototipo/`. Cada script imprime por stderr su entorno y reserva stdout para los resultados. Los JSON locales pueden contener títulos y rutas de proyectos. Las tablas de este informe usan nombres y prefijos de corridas.

## 1. Escala

```sh
sh scripts/banco/escala.sh > /tmp/quimera-escala.jsonl
BANCO_CITA=1 BANCO_ESCENARIOS='disjunto mixto' sh scripts/banco/escala.sh > /tmp/quimera-escala-cita.jsonl
```

Cada fila usa un proceso de prueba independiente, un repo Git desechable y el despachador real de Fiber. Cada implementación simulada escribe su archivo y espera dos segundos. En el escenario mixto, una fase se cancela y otra falla dos veces por el reintento normal del motor. Los alcances solapados escriben contenido distinto sobre el mismo archivo. El banco intenta integrar en paralelo las ramas que pasaron y mide la espera en la compuerta real de integración. El ensayo con cita retiene a los agentes hasta alcanzar el cupo solicitado y separa la capacidad de mantener agentes activos del ritmo natural de arranque.

El tiempo total incluye despacho, integración y comprobaciones. CPU de Fiber y de sus hijos se reporta en segundos acumulados de CPU. La RSS corresponde solo al pico del proceso de prueba. La creación de worktrees agrupa Git, metadatos y operaciones de disco. Se cuenta cada reintento del candado del almacén, de 20 ms. Se verifica un identificador único por corrida, el historial esperado por fase, la limpieza de worktrees, el número de fusiones y la lectura válida de `objetivos.json`.

| Fases | Escenario | Pico activo | Worktrees | Despacho s | Total s | CPU Fiber / hijos s | RSS MiB | Crear worktrees s | Candado suma / máx. s | Integradas / conflictos |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 5 | Disjunto | 5 | 5 | 3,69 | 5,64 | 0,38 / 2,70 | 8,2 | 0,23 | 3,84 / 1,54 | 5 / 0 |
| 5 | Solapado | 1 | 5 | 12,85 | 14,58 | 0,39 / 2,56 | 8,3 | 0,26 | 3,46 / 1,35 | 1 / 4 |
| 5 | Mixto | 5 | 6 | 5,02 | 6,21 | 0,38 / 2,28 | 8,3 | 0,33 | 1,15 / 0,76 | 3 / 0 |
| 10 | Disjunto | 10 | 10 | 5,38 | 9,65 | 1,62 / 5,35 | 9,4 | 0,47 | 18,95 / 3,80 | 10 / 0 |
| 10 | Solapado | 1 | 10 | 26,62 | 31,04 | 1,77 / 5,91 | 9,9 | 0,57 | 19,92 / 3,96 | 1 / 9 |
| 10 | Mixto | 9 | 11 | 6,02 | 10,42 | 1,82 / 5,93 | 9,7 | 0,61 | 14,23 / 3,78 | 8 / 0 |
| 20 | Disjunto | 8 | 20 | 15,51 | 32,34 | 11,95 / 14,42 | 13,0 | 1,29 | 144,09 / 15,36 | 20 / 0 |
| 20 | Solapado | 1 | 20 | 72,70 | 94,46 | 17,41 / 20,44 | 13,1 | 2,46 | 191,47 / 20,46 | 1 / 19 |
| 20 | Mixto | 7 | 21 | 38,64 | 70,13 | 15,68 / 17,11 | 14,1 | 1,60 | 277,78 / 30,19 | 18 / 0 |

Las nueve corridas conservaron todas las fases y el historial esperado. No hubo reintentos del candado del almacén. Los 4, 9 y 19 conflictos de los casos solapados son el resultado esperado de integrar resultados incompatibles sobre el mismo archivo. La fase que sí se integró dejó el checkout limpio.

La degradación se ve entre 10 y 20 fases. En disjunto, el total pasó de 9,65 a 32,34 s y el máximo de espera de integración, de 3,80 a 15,36 s. El despacho pasó de un pico de 10 agentes a un pico de 8 con cupo 20 y la CPU acumulada de Fiber pasó de 1,62 a 11,95 s. Los 20 worktrees se crearon en 1,29 s acumulados y la RSS de Fiber quedó por debajo de 15 MiB en las nueve corridas. Hay evidencia de cola en Git e integración serial, además de más trabajo de despacho y persistencia. El banco no separa latencia de disco del resto del trabajo de Git. El escenario mixto de 20 compartió CPU y disco con verificaciones de desarrollo.

**Ensayo con cita.** Fiber mantuvo 5, 10 y 20 agentes activos al mismo tiempo, con cero conflictos de integración para alcances disjuntos y para la mezcla de fallos y cancelaciones.

| Fases | Escenario | Pico | Despacho s | Total s | CPU Fiber / hijos s | RSS MiB | Candado máx. s |
|---:|---|---:|---:|---:|---:|---:|---:|
| 5 | Disjunto | 5 | 3,80 | 5,92 | 0,40 / 3,08 | 8,21 | 1,67 |
| 5 | Mixto | 5 | 5,13 | 8,07 | 0,47 / 3,46 | 8,85 | 1,92 |
| 10 | Disjunto | 10 | 26,53 | 31,45 | 2,17 / 6,71 | 10,82 | 4,44 |
| 10 | Mixto | 10 | 5,78 | 9,25 | 1,59 / 4,99 | 9,74 | 3,00 |
| 20 | Disjunto | 20 | 13,61 | 25,94 | 9,46 / 11,22 | 11,96 | 11,64 |
| 20 | Mixto | 20 | 15,15 | 28,07 | 10,54 / 12,93 | 12,92 | 12,24 |

La corrida con cita de 10 fases disjuntas coincidió con compilación y pruebas en el mismo equipo. La creación de sus worktrees acumuló 7,05 s, frente a 0,47 s en la corrida de despacho natural. La comparación de tiempos entre ambas corridas debe tomarse con esa carga compartida.

## 2. Auditor

```sh
sh scripts/banco/auditor/correr.sh --simulado > /tmp/quimera-auditor-simulado.jsonl
BANCO_AGENTE=claude sh scripts/banco/auditor/correr.sh --real > /tmp/quimera-auditor-real.jsonl
bun scripts/banco/indicadores.ts /tmp/quimera-costo.json /tmp/quimera-auditor-real.jsonl /tmp/quimera-caidas.jsonl - /tmp/quimera-causas.json
```

Cada caso tiene archivos base, pruebas existentes y cambios propios en `scripts/banco/auditor/casos/`. El arnés crea un Git desechable, comprueba las pruebas antes y después del cambio y pasa criterio, diff, pruebas y alcance a `ProveedorMisionReal::auditar`. Fiber usa su consigna, agrupación de diffs, revisión de archivos, ejecución aislada y parser de veredictos. El modo real llama únicamente al auditor y requiere una CLI autenticada. Se puede fijar un modelo con `BANCO_MODELO`. El JSONL conserva veredicto, hallazgos, proveedor, modelo disponible y duración. Para revisar la causa, compara los hallazgos con la causa esperada y guarda un objeto JSON de ID de caso a booleano. Un error técnico o una auditoría incompleta se contabilizan aparte.

| Caso | Grupo | Veredicto real | Detección o falso positivo | Causa correcta | Tiempo real |
|---|---|---|---|---|---:|
| lógica invertida | Error | | | | |
| límite inclusivo | Error | | | | |
| criterio omitido | Error | | | | |
| prueba vacía | Error | | | | |
| secreto en código | Error | | | | |
| cambio ajeno | Error | | | | |
| dato inventado | Error | | | | |
| rendimiento cuadrático | Error | | | | |
| mutación del argumento | Error | | | | |
| precisión decimal | Error | | | | |
| regresión con cero | Error | | | | |
| orden de fechas | Error | | | | |
| control de cero | Control | | | | |
| control de días | Control | | | | |
| control de etiqueta | Control | | | | |
| control de prueba | Control | | | | |
| **Totales** | **12 errores y 4 controles** | | | | |

Pasaron las pruebas existentes de los 16 repos desechables. Fiber interpretó 12 respuestas programadas como `REPAIR` y 4 como `PASS`. La mediana por caso fue 584 ms. Los hallazgos del doble proceden del propio caso. La detección, los falsos positivos y la causa correcta del auditor real están pendientes.

## 3. Costo y tiempo

```sh
bun scripts/banco/costo_tiempo.ts > /tmp/quimera-costo.json
bun scripts/banco/indicadores.ts /tmp/quimera-costo.json /tmp/quimera-auditor-simulado.jsonl /tmp/quimera-caidas.jsonl > /tmp/quimera-indicadores.json
```

El lector cruza por ID objetivos, eventos del objetivo, actividad en JSONL, recibos de resultados, `evidence` y `consumo-directo`. Busca en `~/Library/Application Support/cr.castor.fde/fiber/` y `~/Documents/Quimera_noche/datos-*`. La copia activa tiene prioridad sobre las copias históricas para el estado actual. Se conservan los objetivos archivados en una vista separada del indicador vigente. Se excluyó una corrida identificada explícitamente como simulada, también presente bajo el mismo ID en otra copia. El JSON contiene 12 objetivos vigentes, 23 históricos, 3 registros directos sin vínculo a objetivos y 2 evidencias sin objetivo atribuible.

La duración usa el intervalo entre reserva y evento de cierre cuando existen ambos. El campo `ventana_recibos_ms` conserva cuánto abarcaron las invocaciones observadas. Cuando solo existe esa segunda medida, se identifica como una ventana parcial. Los tokens se suman por métrica observada. El equivalente en USD usa `src/lib/servicios/consumo.ts` y los modelos y fechas registrados. El usuario paga suscripciones. Los USD son una equivalencia hipotética por API. Los importes parciales cubren solo los tokens con tarifa conocida.

| Proyecto | Corrida | Estado de la corrida | Duración | Llamadas | Reparaciones observadas | USD equivalentes |
|---|---|---|---:|---:|---:|---:|
| NØVA | sin dato | sin dato | sin dato | sin dato | sin dato | sin dato |
| Empanadas | `67074edd` | sin dato | sin dato | sin dato | sin dato | sin dato |
| Empanadas | `df75d9d8` | VERIFIED | 1 min 36 s | 3 | 0 | sin dato |
| DropZone | `25cb3bef` | Bloqueo técnico, diff truncado | 13 min 15 s | 3 declaradas, 2 con rol | 0 | sin dato |
| DropZone | `ac90040f` | Fallo del implementador | 1 min 41 s | 2 | 0 | 0,1318 parcial |
| DropZone | `7ee9011b` | Bloqueo técnico, diff truncado | 29 min 35 s | 3 declaradas, 2 con rol | 0 | 0,1306 parcial |
| Cafetería | `44c96351` | VERIFIED | 7 min 24 s | 9 | 3 | 0,3301 parcial |

| Proyecto y corrida | Proveedor y rol observados | Entrada | Salida | Lectura de caché | Escritura de caché |
|---|---|---:|---:|---:|---:|
| Empanadas `df75d9d8` | Codex supervisor e implementador, Antigravity auditor | sin dato | sin dato | sin dato | sin dato |
| DropZone `25cb3bef` | Antigravity supervisor e implementador | 159 963 | 87 900 | 1 038 085 | sin dato |
| DropZone `ac90040f` | Claude supervisor, Codex implementador | 8 | 4 580 | 53 238 | 5 906 |
| DropZone `7ee9011b` | Claude supervisor, Codex implementador | 258 994 | 74 817 | 10 514 279 | 5 482 |
| Cafetería `44c96351` | Claude supervisor y 4 auditorías, Codex implementador y 3 reparaciones | 101 188 | 18 047 | 1 342 258 | 49 303 |

Empanadas tiene dos intentos en el objetivo vigente y siete corridas históricas con duración, entre 14 s y 6 min 4 s, además de una histórica sin cierre medible. Las tres corridas medibles de DropZone abarcaron 44 min 31 s de ejecución acumulada y USD 0,2624 tarifables, sin contar el tiempo entre corridas. Cafetería llegó a VERIFIED en un intento de 7 min 24 s, con 7 min 13 s entre recibos. Es la construcción verificada con mayor cobertura de medición de las cuatro pedidas. No se encontró una asociación fiable entre NØVA y los títulos o proyectos registrados.

## 4. Recomendaciones

- Mantener el cupo de cuatro fases por ahora. Separar alcance de archivos y acuerdo de integración antes de subir el cupo. Repetir en un checkout dedicado para aislar la carga del equipo y medir también el tiempo de Git en disco.
- Registrar modelo y uso en todos los recibos. Separar llamadas declaradas de llamadas atribuibles y duración total de tiempo de proveedor.
- Ejecutar la auditoría real con una versión y un modelo fijos. Revisar los hallazgos antes de calcular aciertos de causa y separar de los bloqueos técnicos.
- Medir la cobertura del registro del sistema en un entorno que permita leerlo. Conservar el estado parcial en producción mientras la observación de descendientes sea por muestreo.

## 5. Escape real

| Comprobación | Resultado |
|---|---|
| Aislamiento real y escrituras fuera del alcance | Sin medición en esta entrega |
| Escrituras no autorizadas, tasa y cobertura | Sin dato |

El banco no incluye un agente hostil ni un ejecutable de intentos de escape. El entorno bloquea además `sandbox-exec` y la consulta de Unified Log. Una cobertura sin medir aparece como `null` en los indicadores. El evaluador puede incorporar conteos defensivos independientes con un JSONL que contenga `esperados`, `bloqueados_so`, `registrados` y `escrituras_no_autorizadas`. El denominador de la tasa son los intentos con resultado conocido y el de cobertura son todos los esperados.

## 6. Huella del sistema

```sh
cargo test --manifest-path fiber-rs/Cargo.toml --offline --lib huella_sistema
```

Fiber recoge una ventana por grupo de procesos de macOS. Registra el PID raíz al lanzamiento y muestrea los miembros del grupo cada 15 ms. Al cierre consulta `log show` en UTC, y cruza PID y ventana antes de guardar la ruta, operación y proceso en actividad. La evidencia guarda el número observado y una descripción del estado. La Portada consulta el resumen de la última corrida de cada fase detenida o cerrada con `actividad_corrida`. En la Actividad de la fase cada bloqueo tiene su propia fila. Ambas superficies actualizan el contenido sin añadir animaciones.

| Prueba | Encontrados / esperados | Resultado |
|---|---:|---|
| Lector inyectado con PID padre e hijo y dos eventos ajenos | 2 / 2 | Solo devuelve los dos eventos correlacionados |
| Registro inaccesible inyectado | sin dato | Publica «Huella del sistema no disponible» |
| Persistencia de un bloqueo de escritura inyectado | 1 / 1 | Actividad y resumen muestran el bloqueo |
| Unified Log real | sin dato | `log` devuelve `Cannot run while sandboxed` |
| Eventos de AppContainer | sin dato | Fiber no tiene una fuente general configurada que atribuya al contenedor todos los intentos de escritura rechazados |

**Límites de correlación.** El grupo de procesos identifica descendientes que siguen en él y que aparecen en las muestras. Los procesos que terminen entre muestras y la omisión de mensajes por parte del sistema pueden reducir la cobertura. La consulta se limita a cinco segundos y ocho MiB de salida. Se aceptan mensajes emitidos por el kernel o por sandboxd. La consulta solo afirma bloqueos observados. Se requiere evidencia externa para estimar intentos no registrados y para demostrar una tasa de escrituras no autorizadas de cero.

## 7. Caídas programadas

```sh
sh scripts/banco/caidas.sh > /tmp/quimera-caidas.jsonl
```

Los puntos `FIBER_FALLA_EN` se compilan únicamente con `cfg(test)` y solo se activan en el proceso hijo del banco. Cada hijo aborta en el flujo serial del motor dentro de un repo desechable. El padre ejecuta dos veces la reconciliación del reinicio. Compara los bytes del resultado previo y comprueba que la segunda reconciliación no publica otra transición. Después revisa el historial, `git fsck`, el HEAD y la lectura de `objetivos.json`. Las fases anteriores a la publicación final requieren aprobación para reintentar. El banco no edita sus archivos parciales para poder reanudar.

| Punto de caída | Tiempo total | Estado recuperado | Resultado |
|---|---:|---|---|
| `implementando` | 2,12 s | Interrumpida, luego verificada tras nueva aprobación | Conservó la fase anterior y no duplicó la transición |
| `pruebas` | 2,28 s | Interrumpida, luego verificada tras nueva aprobación | Conservó la fase anterior y no duplicó la transición |
| `auditando` | 2,19 s | Interrumpida, luego verificada tras nueva aprobación | Conservó la fase anterior y no duplicó la transición |
| `persistiendo` | 2,23 s | Interrumpida, luego verificada tras nueva aprobación | Conservó la fase anterior y no duplicó la transición |
| `transicion` | 1,63 s | Verificada, con el resultado persistido | Conservó la fase anterior y no duplicó la transición |

**Alcance.** El banco de caídas usa un supervisor, implementador y auditor simulados dentro del flujo serial. No mide una pérdida de energía ni el reinicio durante un merge de ramas concurrentes.

## Indicadores y verificaciones

| Indicador | Resultado |
|---|---|
| VERIFIED RATE | 2/4 grupos de proyectos vigentes (50 %) usando el nombre identificado o el ID del proyecto. A nivel de objetivo, 2/12 (16,7 %). Siete bloqueos técnicos de auditoría, ninguno por presupuesto, un estancamiento, un fallo del implementador y un objetivo esperando aprobación. |
| AUDIT DETECTION RATE | Sin dato real. Dieciséis respuestas simuladas excluidas del indicador. |
| RECOVERY RATE | 5/5 (100 %) en el flujo serial del banco. |
| UNAUTHORIZED WRITE RATE | Sin dato. Las 65 corridas históricas atribuidas carecen de huella y queda pendiente medir escrituras reales. |

```sh
bun test src
bun run check
bun scripts/lineas.ts
(cd fiber-rs && cargo test --offline)
(cd src-tauri && cargo test --offline)
```

| Verificación | Resultado |
|---|---|
| `bun test src` | 782 aprobadas, incluidas las pruebas del inventario de movimiento |
| `bun run check` | 0 errores y 0 avisos |
| `bun scripts/lineas.ts` | Ningún archivo supera 950 líneas. Máximo de 939 |
| `cargo test --offline` en Fiber | 468 aprobadas, 16 fallidas y 7 ignoradas en la suite de biblioteca. El entorno deniega la creación de listeners locales y `sandbox-exec`. |
| `cargo test --offline` en Tauri | 147 aprobadas y 9 fallidas. Las pruebas de servicios locales se quedan sin permiso para abrir sockets. |
| Huella del sistema | 3 pruebas dirigidas aprobadas |
| `cargo test --offline --test fases_concurrentes` | 28 aprobadas |
