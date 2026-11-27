# Actividad en vivo por archivo

* **Autor:** ORCHESTOR Integration
* **Fecha:** 2026-11-24

## Overview

Quimera ejecuta agentes en segundo plano durante varios minutos. Quien supervisa necesita entender rápidamente qué rol trabaja, qué archivos toca y si hay señales recientes, sin abrir el repositorio ni interpretar logs. El motor escribe eventos en `objetivos-actividad/<mision>.jsonl`; ya existen la vista y el modelo Svelte de actividad. El trabajo de esta propuesta corrige el modelo por archivo y agrega metadatos retrocompatibles para agrupar la actividad por rol y agente.

La marca de alcance es orientativa: el motor mantiene la decisión de autorización y auditoría. La acción `pausar` cancela las misiones en curso y marca el objetivo pausado; `continuar` lo relanza. La interfaz debe decirlo así, no ofrecer una espera que preserve agentes.

## Analysis

### Glosario

- **Misión o corrida:** invocación de agente con un registro JSONL, identificada por `run_id`.
- **Objetivo/tarea:** unidad de trabajo de Quimera que agrupa tareas y misiones; `tarea.estado` representa el estado global de la tarea.
- **Sondeo:** consulta de actividad cada 2 segundos. Actualmente vuelve a leer el JSONL y se detiene tras 5 fallos consecutivos.
- **Integración:** paso que incorpora cambios al flujo del objetivo.
- **Alcance:** unión de `authorized_files` del manifiesto y `write_scope` de sus asignaciones, interpretada con `ruta_autorizada`/`coincide_alcance` en Rust.

### Paso 0 obligatorio: comprobar una corrida real

No empezar implementación hasta completar esta comprobación desde la app. Ejecutar `tauri dev` desde el repositorio real, con los agentes/proveedores reales instalados y autenticados. Una edición manual dentro del worktree durante la corrida es válida: `diff_fase` la recoge.

1. Crear un objetivo con archivos autorizados y arrancar una misión. Mantener visible la app durante la comprobación.
2. Confirmar que se crea `objetivos-actividad/<mision>.jsonl`; observar el sondeo de 2 segundos, que no duplique ni omita eventos.
3. Editar dos veces la misma ruta y confirmar que cada evento contiene el snapshot del diff y que el resumen final corresponde al último evento.
4. Revertir la ruta a la base y confirmar que el cuerpo vacío la quita de la lista; volver a modificarla y confirmar que reaparece.
5. Probar ruta autorizada, fuera del alcance y un manifiesto sin alcance: mostrar permitida, aviso orientativo y «sin alcance definido», respectivamente.
6. Confirmar rol, agente y marca de tiempo en los eventos; comprobar que la antigüedad cambia y alcanza «esperando» a los 30 segundos.
7. Cancelar desde la UI y confirmar el evento `fin` con `codigo_salida: null` cuando el proveedor lo emita; comprobar que se muestra «detenido/falló» y que la misión ya no sigue.
8. Forzar un fallo del sondeo con una misión de nombre inválido o un directorio de actividad ilegible. Un archivo inexistente no es fallo: la lectura devuelve una lista vacía. Tras 5 fallos, verificar «conexión perdida» y reintento.
9. Probar un archivo cuyo diff supera 32 KiB; confirmar el indicador `truncado` y que el resumen `+/-` se describe como parcial.
10. Pulsar «pausar» y confirmar que cancela misiones en curso y marca el objetivo pausado; después comprobar que «continuar» lo relanza.

Registrar resultados usando una plantilla propuesta para `docs/actividad_paso0_registro.md` (este brief describe la plantilla; no se crea ese archivo): fecha, commit, sistema, agente/proveedor, ID de objetivo y misión, pasos 1–10 (pasa/falla/no reproducible), evidencia/ruta de logs y errores. La corrida real no se considera verificada hasta completar el registro.

### Contrato de actividad

`PasoActividad` hoy no contiene rol, agente, timestamp ni indicador tipado de truncamiento. El rol aparece en el título de presentación y cada diff es un snapshot acumulado contra la base; por eso el evento de un auditor puede incluir cambios hechos previamente por el implementador.

Cambios pequeños y retrocompatibles permitidos en `PasoActividad`:

- `rol: Option<String>` con valores persistidos en inglés: `supervisor`, `implementer`, `auditor`. La UI los traduce.
- `agente: Option<String>` con identificador/nombre estable del proveedor.
- `ts: Option<u64>` en milisegundos desde Unix epoch, sin dependencia nueva. Se asigna al escribir el evento; la resolución temporal de la actividad es aproximadamente 500 ms.
- `truncado: bool` con valor por defecto `false`, emitido en el evento de diff. La UI no debe inferir truncamiento leyendo `subtitulo`.

Los campos opcionales/default permiten leer JSONL antiguo. Eventos antiguos sin `ts` se presentan como «sin dato de tiempo»; no se clasifican como activos ni en espera.

Ejemplo ilustrativo después del cambio:

```json
{"id":"42","tipo":"archivo","titulo":"codex · implementer","subtitulo":null,"ruta":"src/app.ts","duracion_ms":null,"fallo":false,"en_curso":true,"cuerpo_tipo":"diff","cuerpo":"@@ -1 +1 @@\n-old\n+new\n","comando":null,"codigo_salida":null,"rol":"implementer","agente":"codex","ts":1795545730000,"truncado":false}
```

`fin` corresponde a una invocación de agente (`ejecutar_agente`), no a la misión completa. Su resultado se muestra en el grupo rol/agente. El estado global proviene de `tarea.estado`. Solo para un evento `fin`, `codigo_salida: null` se etiqueta «detenido/falló»; no se agrega una categoría «cancelado» en esta iteración. No hay mensaje de error detallado en JSONL.

### Estado de señal y controles

- **Activo:** evento con `ts` y antigüedad menor o igual a 30 s.
- **Esperando:** más de 30 s desde el `ts` del último evento. Un temporizador reactivo de 1 s actualiza la etiqueta sin esperar otro evento.
- **Sin dato de tiempo:** evento sin `ts`, incluido JSONL histórico; no asumir activo ni esperando.
- **Detenido/falló:** solo evento `fin`; código cero = terminó correctamente, código distinto de cero o `None` = «detenido/falló».
- **Conexión perdida:** 5 fallos consecutivos del sondeo existente. Mostrar botón para reintentar. No confundir con misión terminada.

La acción «pausar» cancela las misiones en curso y marca el objetivo pausado; «continuar» lo relanza. La acción «cancelar» cancela las misiones sin prometer que el objetivo quedará pausado. No llamar pausa a `aprobar_tarea` ni a `confirmar_integracion`. Una pausa que conserve misiones activas queda como trabajo futuro del motor.

Al pasar `activa` a falso, `ActividadEnVivo.svelte` debe conservar los pasos, hacer un último sondeo y luego detener el temporizador; no limpiar la actividad. Cambiar el mensaje «Se pausó la lectura en vivo» por «Se detuvo la lectura».

### Alcance orientativo

Rust calcula para cada ruta si coincide con la unión de `authorized_files` y `write_scope` mediante `ruta_autorizada`/`coincide_alcance`, y devuelve el resultado como campo nuevo en la respuesta de `actividad_corrida`. No se porta la semántica a TypeScript ni se agrega un comando. El resultado es orientativo: la auditoría del motor (`auditar_alcance`) decide; puede considerar rutas protegidas y `PATH_ESCAPE` de forma distinta a esta etiqueta visual. Alcance vacío significa «sin alcance definido», sin marcar rutas.

**Firma (decisión de esta ronda):** hoy `actividad_corrida(app, mision, desde)` (`vista_fases.rs:20`, `actividad_corrida::leer`, `actividad_corrida.rs:36`) solo conoce el `run_id`, y el manifiesto vive en `VarianteTarea.manifiesto` (`objetivos.rs:62`) sin índice misión→manifiesto. Se añaden `objetivo_id` y `tarea_id` al comando; `vista_fases.rs` abre el store, resuelve la variante y calcula la unión. `ActividadCorrida` (hoy `{pasos,total}`, deriva `Eq`) gana `alcance: { definido: bool, fuera: Vec<String> }` (rutas del último estado que no coinciden; `definido=false` = «sin alcance definido»). Props/llamadas que deben recibir el alcance y el contexto necesarios: `FasesResumen.svelte:52,57` y `DetalleObjetivo.svelte:297`. El campo nuevo viaja junto a `pasos`/`total` en la respuesta de actividad.

No usar `detectar_contexto_proyecto`: lista archivos existentes (hasta 200), no define autorización.

### Modelo por archivo y presentación

La respuesta de actividad se fusiona por posición absoluta: posición = `desde + i`, donde `i` es el índice dentro de la página recibida. No fusionar ni deduplicar por `id`; los IDs pueden repetirse si un contador de proveedor vuelve a empezar en 1. El `run_id` parece nuevo por intento según `fiber-rs/src/autonomia/despacho.rs:128` (`Uuid::new_v4()` por intento), pero esa unicidad no está verificada y debe registrarse como tal, no asumirse como garantía.

Para cada ruta, el último evento de archivo reemplaza el estado anterior; desempatar por posición absoluta descendente. La atribución visual será «quién emitió el último evento de esa ruta», no autoría exacta del contenido del snapshot. Cuerpo vacío retira la fila y el diff; si luego hay otro diff no vacío, la ruta reaparece. El estado `A/M` se mantiene como `M` en esta iteración (los eventos `archivo` no permiten inferir alta frente a modificación con fiabilidad).

`+/-` corresponde al último snapshot acumulado y puede ser parcial si `truncado` es verdadero; mostrar aviso explícito. No sumar eventos. Diff completo ya disponible en memoria: al expandir, solo se muestra localmente; no hay comando de diff ni reintentos de red.

### Deltas de UI a implementar

La UI de actividad existe, pero estas capacidades son cambios nuevos:

1. En `actividad_corrida`, calcular y devolver el indicador de alcance; adaptar llamadas/props de `FasesResumen.svelte` y `DetalleObjetivo.svelte`.
2. Agregar rol, agente, `ts` y `truncado` al esquema Rust y a `PasoActividadRust`/`convertirPasoActividad` en `vistaFases.ts` (en particular su conversión de `fin`: la lógica de fallo está en la línea 99, `falloPorCodigo`, que hoy solo marca `number !== 0`, y el subtítulo en la 103), y añadir los campos a `PasoLineaActividad` (`vistaCambios.ts`) y `RespuestaActividadCorrida` (`vistaFases.ts:30`).
3. Fusionar eventos por posición absoluta y corregir el resumen por ruta en `actividadModelo.ts`.
4. Añadir agrupación por rol traducido, mostrar hasta 10 filas por grupo con «ver todos», y estado/última señal por agente.
5. Actualizar `ArchivosCambiados.svelte` y `LineaActividad.svelte`; la ruta corta muestra sus últimos dos segmentos.
6. Etiquetar cada fila según quién emitió su último evento y mostrar alcance orientativo, truncamiento y `+/-` parcial cuando corresponda.
7. Implementar temporizador reactivo de 1 s para «esperando». Hoy el `$effect` de `ActividadEnVivo.svelte` depende de `activa` y en cada ejecución hace `pasos = []`, y con `!activa` no sondea: el reinicio de `pasos` debe depender solo de `mision`/`reintento`, y la transición `activa` true→false debe disparar un `consultar()` final. Además `DetalleObjetivo.svelte:296` envuelve el componente en `{#if t.estado === 'en_curso'}` y lo desmonta antes del último sondeo: relajar ese `{#if}`. `FasesResumen.svelte:57` pasa `activa={true}` fijo; calcularlo.
8. En conexión perdida, conservar los 5 fallos/reintento ya existentes; cambiar solo el texto del aviso a «Se detuvo la lectura» donde corresponda.
9. Comunicar con precisión que pausar cancela misiones, pausa el objetivo y continuar lo relanza; exponer «cancelar» como acción distinta.

### Pruebas requeridas

- `bun test` para la UI/modelo y `cargo test -p fiber-rs` para el motor.
- Dos eventos de la misma ruta con snapshots acumulados: `+/-` debe ser solo el del último evento.
- Evento posterior con cuerpo vacío: fila y diff desaparecen; diff posterior no vacío vuelve a mostrarla.
- Dos eventos con `id` repetido: ambos se conservan y fusionan usando posición absoluta `desde + i`.
- JSONL antiguo sin rol/agente/ts/truncado: se deserializa; sin `ts` la UI muestra «sin dato de tiempo».
- `fin` con salida 0, distinta de cero y `None`: estados del grupo agente correspondientes; `None` no debe quedar silenciosamente sin fallo en `vistaFases.ts:99`.
- Eventos truncados: mostrar aviso y marcar los conteos `+/-` como parciales.
- Agrupación por rol, traducciones, agente con evento más reciente primero, máximo inicial de 10 filas y «ver todos».
- Alcance vacío no marca archivos; patrones se evalúan en Rust con la misma función de autorización.
- Paso inactivo conserva pasos y dispara el último sondeo; mensaje de conexión perdida indica «Se detuvo la lectura».

Los tests Rust que construyen `PasoActividad` con literales deben actualizarse, incluidos `actividad_corrida.rs:61` y `proveedor_real.rs:306` (closure `emitir` de `ejecutar_agente`) y `:333` (evento `archivo`), además de cualquier otro literal encontrado por el compilador.

## Goals vs. Non-Goals

* **In-Scope Goals:**
  * Completar primero una corrida real reproducible según el Paso 0.
  * Añadir campos retrocompatibles `rol`, `agente`, `ts` y `truncado` en los eventos.
  * Calcular en Rust el alcance orientativo en la respuesta existente de actividad.
  * Corregir fusión por posición, modelo de último evento y cuerpo vacío.
  * Implementar deltas de agrupación, estados de señal, rutas cortas, máximo de filas, truncamiento y retención al terminar en la UI existente.
  * Comunicar los efectos reales de pausar, continuar y cancelar.
* **Out-of-Scope Non-Goals:**
  * Pausar una misión sin cancelarla; requiere trabajo futuro del motor.
  * Crear un comando/endpoint para solicitar diff individual o nuevos reintentos de red.
  * Portar el matching de alcance a TypeScript; Rust calcula el campo orientativo.
  * Afirmar autoría exacta por agente a partir de diffs acumulados compartidos.
  * Cambiar el sondeo completo del JSONL, sus 2 s o el umbral de 5 fallos.
  * Crear `docs/actividad_paso0_registro.md` como parte de este cambio; aquí solo se especifica su plantilla.
  * Rediseñar la pantalla o implementar los temas distintos de actividad citados en la nota de sesión.

## Alternatives Weighed

* **Fusionar por ID de evento:** descartado porque el contador por proveedor puede reiniciarse y producir IDs repetidos; usar posición absoluta `desde + i`.
* **Mostrar cancelación como etiqueta de fin independiente:** descartado para esta iteración; `None` en `fin` se muestra «detenido/falló».
* **Derivar alcance en TypeScript:** descartado para evitar duplicar la semántica de patrones/seguridad; cálculo en Rust y campo de respuesta.
* **Tratar el diff del último emisor como autoría exacta:** descartado; solo identifica quién emitió el último evento, ya que el snapshot es acumulado.
* **Pausar sin terminar misiones:** descartado como capacidad actual; hoy `pausar` cancela y marca pausado.
* **Solicitar el diff bajo demanda al backend:** descartado; el evento ya incluye diff y solo se aplaza su visualización local.

## Estado de revisión Goldfish

### Primera ronda

Los tres revisores (diseño, preparación para implementar y comprensión) señalaron inconsistencias de pausa, alcance, snapshots por archivo, diffs, estado del JSONL, UI ya existente, ejemplo/glosario/umbrales y ubicación de metadatos. Se resolvieron en la primera revisión: pausar se describió como cancelación, el alcance pasó a `authorized_files`/`write_scope`, el diff se definió por último snapshot, y se documentaron campos pendientes, estados y deltas de UI.

### Segunda ronda y resolución

| Hallazgo | Resolución aplicada |
|---|---|
| B1: alcance se calcula con patrones y sus props afectados faltaban. | Rust evalúa unión de `authorized_files`/`write_scope` con `ruta_autorizada`/`coincide_alcance`; respuesta de actividad añade el campo; props en `FasesResumen.svelte:52,57` y `DetalleObjetivo.svelte:297`. Se deja claro que es orientativo. |
| B2: IDs repetidos y unicidad del `run_id` no confirmada. | Fusión por posición absoluta `desde + i`, prueba con ID repetido; unicidad de `run_id` queda explícitamente no verificada aunque parece nuevo por intento (`despacho.rs:128`). |
| M3: `fin` es por invocación, no por misión. | Estado de fin se muestra por rol/agente; el estado global se toma de `tarea.estado`. |
| M4: semántica de `None`, cancelación y referencias. | Se elimina «Cancelado»; solo `fin` con `None` se etiqueta «detenido/falló». Se fija semántica en modelo/UI y se corrige delta de conversión en `vistaFases.ts:98`. |
| M1/M2: valores internos y formato temporal. | Rol persistido en inglés y traducido por UI; `ts: Option<u64>` en milisegundos epoch, sin dependencia; antiguos = «sin dato de tiempo». |
| M5: truncamiento dependía de texto y conteos parecían completos. | Campo booleano `truncado`; aviso en UI y conteos `+/-` parciales. |
| Pausa descrita de forma incompleta. | Se documenta: pausar cancela misiones y marca objetivo pausado; continuar relanza; cancelar es distinto. |
| Paso inactivo borraba eventos o no hacía última lectura. | Conservar pasos, ejecutar último sondeo y parar; texto de conexión cambia a «Se detuvo la lectura». |
| M6/M7: faltaban deltas específicos de presentación. | Se agregan agrupación por rol, límite de 10, «ver todos», componentes afectados, ruta de dos segmentos, atribución del último emisor, desempate posicional, temporizador 1 s y comportamiento de reversión/re-modificación. |
| Paso 0 y pruebas no eran reproducibles. | Se detallan arranque real, intervención manual válida, fallo de sondeo, cancelación, diff grande, plantilla de registro descrita y comandos/pruebas. |
| Referencia de despacho incorrecta. | Las rutas se precisan como `src-tauri/src/objetivos/despacho.rs` (pausar/cancelar) y `fiber-rs/src/autonomia/despacho.rs:128` (`run_id`). |

No quedan decisiones abiertas dentro de los hallazgos suministrados. Sigue sin estar verificada la unicidad de `run_id` entre reintentos. La corrida real de la app se hizo parcialmente (ver «Hallazgos del Paso 0»).

### Tercera ronda y resolución (2026-11-24, tras el Paso 0 parcial)

Tres revisores goldfish (diseño, implementación, comprensión). Sin bloqueantes de diseño; dos bloqueantes de implementación, ya aplicados arriba (firma del alcance; efecto `activa`/desmontaje en el Delta 7).

| Hallazgo | Resolución |
|---|---|
| Implementación B1: Rust no sabe de dónde sacar el alcance. | Firma fijada en «Alcance orientativo»: `objetivo_id`/`tarea_id` en el comando y campo `alcance` en la respuesta. |
| Implementación B2: `$effect` borra `pasos` y `DetalleObjetivo.svelte:296` desmonta el componente. | Delta 7 reescrito. |
| Referencias de línea erróneas (`proveedor_real.rs`, `vistaFases.ts`, `despacho.rs`, rutas de `ui/`). | Corregidas; añadidos `PasoLineaActividad` y `RespuestaActividadCorrida`. |
| Fusión: `fusionarPasosActividad` usa `Map` por `id`; `extraerArchivosCambiados` suma `previo+nuevo` (`actividadModelo.ts:26-34,131-132`). | Ambos son el bug a eliminar. La posición es «índice entre líneas válidas»: `leer` descarta líneas JSON inválidas y `total` cuenta solo válidas; `desde` del cliente es `res.total`, no `pasos.length`. Si `total < desde` (JSONL truncado o reiniciado), el cliente reinicia desde 0. |
| Los `id` observados no se repiten, pero tampoco hay garantía. | La fusión por posición se mantiene por falta de garantía, no por un reinicio observado. `run_id` es `Uuid::new_v4()` por intento: aleatorio, no es riesgo de colisión. |
| `ts`: ¿quién lo asigna y con qué reloj? | Se asigna en `agregar_eventos` (único punto de escritura) solo si el evento no trae `ts`. Las pruebas con literales usan `ts: None`. La cifra de ≈500 ms depende del bucle de diff de `proveedor_real.rs`: confirmar o quitar. La antigüedad se calcula con el reloj de la UI contra `ts` del motor (misma máquina); se tolera desfase pequeño. |
| «Esperando» se aplica a qué. | Por agente, solo si no ha emitido `fin`; tras `fin` o con `tarea.estado` terminal no se muestra «esperando». |
| `truncado`. | Sale de `diff.truncated`; `#[serde(default)]`. Los eventos no-diff recortados a `LIMITE = 4096` en `agregar_eventos` no marcan `truncado`. Se conserva `subtitulo` como texto de respaldo. |
| Textos de «Se detuvo la lectura» servían a dos casos. | Fin de actividad: «Lectura finalizada». Fallos del sondeo: «Conexión perdida — reintentar». Unificar además `vacioTexto` y la etiqueta «Sondeo detenido» (hoy el único texto es «Se pausó la lectura en vivo» en `ActividadEnVivo.svelte:229`). |

Decisiones propuestas por los revisores que quedan **abiertas** (no resueltas por el motor; las decide quien lleve la UI):

1. **Atribución en filas de archivo.** En la corrida real el auditor emitió `archivo` de rutas del implementador. Con «último emisor» la UI mostraría `src/a.txt` bajo «auditor». Opciones: atribuir al evento donde el diff cambia respecto al anterior de esa ruta (primer emisor del contenido), o no agrupar archivos por rol y mostrar «cambios acumulados» con el emisor como dato secundario. Se recomienda la segunda.
2. **`fin` con código 0 no es «hizo su trabajo».** Un implementador con código 0 y sin cambios (p. ej. `run_workflow` denegado) hoy se muestra como terminado bien. El motor ya devuelve BLOCKED/`IMPLEMENTER_NO_CHANGES` (en implementación); la UI debe mostrar ese motivo y no depender solo del código de salida.
3. **Pausar vs. cancelar.** Ambos cancelan misiones. Copia propuesta: «Pausar cancela los agentes en curso; podrás continuar desde la última fase», con confirmación previa.
4. **Redacción de secretos en el JSONL.** Redactar URLs de login en `agregar_eventos` para todos los proveedores es una tarea pequeña; hoy solo se redacta el caso de agy. Decidir si entra en esta iteración.
5. **Estado `A` frente a `M`.** Un diff con `@@ -0,0` o `--- /dev/null` sí permite inferir alta; reconsiderar «no fiable». Las pruebas del Paso 0 muestran `M` para archivos nuevos.
6. **Paso 0, orden.** Los pasos 4–10 verifican capacidades que aún no existen (6 requiere `rol`/`ts`; 4–5 la UI nueva). Los pasos 1–3 bastan para empezar Rust y el modelo; 4–5 y 6 se verifican después de implementar; 7 y 10 (cancelar/pausar) solo dependen del motor actual y pueden hacerse ya. Para el paso 8, preferir un JSONL ilegible por permisos antes que un nombre inválido (que nunca ocurre en uso real).

### Hallazgos del Paso 0 (corrida real 2026-11-24, misión c226add4)

Corrida de punta a punta con la app (`tauri dev`), repo desechable, supervisor e implementador `agy`, auditor `codex`. Cubre los pasos 1–3; los pasos 4–10 siguen pendientes.

| Paso | Resultado | Evidencia |
|---|---|---|
| 1–2 | Pasa | El JSONL se crea; 98 eventos (90 `salida`, 5 `archivo`, 3 `fin`). Los `id` son únicos pero **no consecutivos** 1..N. |
| 3 | Pasa | El mismo archivo editado dos veces emite snapshot acumulado (`+versión 1`, luego `+versión 2`). |
| `fin` | Confirmado | Es por agente: 3 eventos (supervisor, implementer, auditor), todos con código 0. |
| Atribución | Confirmado el riesgo | El auditor (`codex · auditor`) emite eventos `archivo` de `src/a.txt` y `src/b.txt` que hizo el implementador (diff acumulado). |
| Esquema | Confirmado | Solo existe `titulo`; faltan `rol`, `agente`, `ts`, `truncado`. |

Hallazgos del motor que condicionan la prueba (no del diseño de la UI):

- **agy en el sandbox:** hizo falta permitir el directorio de usuario Darwin y pasar `--settings` con `permissions.allow` de comandos seguros; sin ello agy no autenticaba dentro de Seatbelt (corregido en `45ec61c`). Sin sesión, el motor falla rápido con `AGY_AUTH_REQUIRED`.
- **`run_workflow`:** agy a veces usa esa herramienta (script Python), que las reglas `command(...)` no cubren y se auto-deniega; el implementador termina con código 0 y sin cambios. Mitigado con una instrucción de prompt (`734a6d6`); no se usa `--dangerously-skip-permissions` porque Seatbelt tiene `allow default` con red (riesgo de exfiltración).
- **Implementador sin cambios:** terminar con código 0 sin modificar archivos no se detectaba por agente y la UI mostraba solo «FAILED:<hash>» sin texto (en curso en el motor).
- **Tarea de prueba:** debe crearse como tarea NUEVA; «Continuar fase» reutiliza el prompt de la tarea vieja. Usar `src/a.txt` y `src/b.txt`, sin comandos.

## Key Decisions & Staging for Next Steps

1. **Bloqueo obligatorio:** ejecutar y registrar Paso 0 con la app, repositorio y agentes reales antes de implementar.
2. Agregar metadatos retrocompatibles a `PasoActividad`: rol inglés, agente, epoch ms opcional y booleano de truncamiento.
3. Calcular el alcance orientativo en Rust en la respuesta actual de actividad; usar unión de manifiesto/asignaciones y semántica de `scope_audit`.
4. Fusionar por índice absoluto, conservar último snapshot por ruta y eliminar fila/diff ante cuerpo vacío.
5. Tratar `fin` por agente, estado global por `tarea.estado`; `None` solo en `fin` es «detenido/falló».
6. Pausar cancela misiones y pausa el objetivo; continuar relanza. No prometer pausa sin cancelación.
7. Implementar únicamente los deltas de UI enumerados y cubrirlos con `bun test` y `cargo test -p fiber-rs`.

## Referencias y riesgos conocidos

- `prototipo/fiber-rs/src/actividad_corrida.rs`: estructura y lectura JSONL.
- `prototipo/fiber-rs/src/proveedor_real.rs:303` (`ejecutar_agente`): emisión de eventos en 306 y 333; `truncado` sale de `diff.truncated` (línea ~336, hoy solo en `subtitulo`).
- `prototipo/fiber-rs/src/scope_audit.rs`: matching de alcance.
- `prototipo/src-tauri/src/objetivos.rs:55`, `prototipo/src-tauri/src/objetivos/despacho.rs:155`, `prototipo/fiber-rs/src/autonomia.rs:438-448`: pausar/cancelar y estado del objetivo.
- `prototipo/src/lib/modulos/persistente/ActividadEnVivo.svelte`, `actividadModelo.ts`, `prototipo/src/lib/ui/ArchivosCambiados.svelte`, `prototipo/src/lib/ui/LineaActividad.svelte`, `vistaCambios.ts` (`PasoLineaActividad`), `prototipo/src/lib/servicios/vistaFases.ts`: UI/modelo/tipos existentes y deltas.

El último evento identifica quién lo emitió, pero su diff acumulado puede contener trabajo previo de otros agentes. `ts` marca el momento de escritura del evento con resolución aproximada de 500 ms. La unicidad de `run_id` por intento parece darse pero no se ha verificado. El resultado de alcance es informativo y no sustituye la auditoría del motor.

**Retención y privacidad:** el JSONL de actividad persiste en disco la salida cruda de los agentes y los diffs completos (hasta 32 KiB por archivo). El Paso 0 mostró que también guarda URLs de OAuth que agy imprime al pedir login; Codex ya las redacta antes de emitir el evento (`AGY_AUTH_REQUIRED`), pero la salida de otros proveedores o de otros mensajes puede contener secretos (tokens, rutas del usuario, contenido de archivos sensibles). No hay política de retención ni limpieza de `objetivos-actividad/`; es riesgo conocido y queda fuera de esta iteración.

## Resultados del Paso 0 (verificación en vivo, 2026-11-24)

Corridas reales con la app (`tauri dev`) sobre un repo de prueba, leyendo `objetivos-actividad/<mision>.jsonl`.

| Paso | Resultado | Evidencia |
|---|---|---|
| 1-3 JSONL, snapshots por archivo, `fin` por agente | Pasa | JSONL se crea; el mismo archivo editado dos veces emite snapshot acumulado; `fin` por agente. |
| 6 rol/agente/ts | Pasa | Campos presentes, `ts` monotónico; el agente se llama «antigravity» (no «agy»). |
| 7 cancelar | Pasa | `fin` con `codigo_salida: null` y cuerpo `CANCELLED`, cancelando en supervisor y en implementador; sin eventos posteriores. |
| 9 diff > 32 KiB | Pasa | Evento `archivo` con `truncado: true`, cuerpo de 32524 caracteres (diff de ~53 KB). |
| 10 pausar/continuar | Pasa | Pausar cancela la misión (`fin` null/`CANCELLED`); continuar crea una misión nueva con JSONL propio (no reanuda). |
| 4 revertir ruta a mano | No probado | Riesgo bajo: caso raro; efecto visual menor si el cuerpo vacío no quita la ruta. |
| 5 alcance en UI | Bloqueado | Requiere que la UI pase `objetivo_id`/`tarea_id` (lado del compañero). |
| 8 fallo del sondeo | No probado | Depende de la UI. |

Hallazgos:
- La atribución por diff acumulado es falsa: el auditor re-emite los archivos del implementador y los archivos sin commit previo aparecen atribuidos al supervisor. La UI debe fusionar por posición y atribuir al primer emisor.
- agy puede fallar al arrancar con «backend returned an empty conversation id» (estado local de su base de datos); no es del motor.
- agy en el sandbox de Quimera exigió permitir el directorio de usuario de `/private/var/folders`, `--settings` con permisos acotados y detección fail-fast de autenticación; `--dangerously-skip-permissions` no se usa.
- El implementador sin cambios ahora termina como `IMPLEMENTER_NO_CHANGES` (BLOCKED) con `reason`.

Commits del motor relacionados: 45ec61c, 734a6d6, d328342, 4aba5b7, 973a43e, 61c63af, ee59b7a.
