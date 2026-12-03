# Corridas detenidas · 2 de diciembre de 2026

Implementado en `motor/reanudar-corridas`, sin commit ni push.

## Comportamiento

- `isolation/silencio.rs` vigila bytes de stdout y stderr, incluidos fragmentos sin salto de línea. El límite predeterminado es **20 minutos**. Se transmite a supervisor, implementador, redactor, auditor y pruebas aisladas.
- El presupuesto admite `silence_timeout_ms` opcional, en milisegundos; ausente o `null` conserva los 20 minutos. Cero se rechaza al validar el manifiesto. La aplicación de permisos conserva el valor configurado.
- macOS termina el grupo con SIGTERM y después SIGKILL mediante `terminar_grupo`; el perfil privado usa el mismo ejecutor. Windows comparte el evaluador y termina el Job que contiene a los descendientes.
- El error reconocible `SILENCIO:` deja la tarea **Parcial**, con checkpoint, objetivo pausado y aprobación revocada. No llama a la política de reintentos automáticos. Si la terminación no puede confirmarse o cambió HEAD, queda bloqueada para revisión.
- Las fases concurrentes conservan su worktree parcial. La recuperación al arrancar lo respeta y la aprobación existente lo retoma en un nuevo intento, conservando el historial. La rama adopta el ID nuevo para conservar la preparación de fase. Un fallo antes de despachar devuelve el worktree y su rama al checkpoint anterior.
- `src-tauri/despertar.rs` compara los dos relojes cada cinco segundos. No lee disco ni consulta procesos. Su hilo tiene una pila de 256 KiB y se detiene al salir. Un salto de pared superior a 60 segundos emite `corridas-despertar`. El despertar no termina procesos ni cambia estados. La vigilancia usa `Instant` (tiempo activo en macOS): una suspensión de tres horas no consume el límite de silencio. No existe un plazo adicional de 90 segundos.
- El aviso compartido de la tarea aparece en **Chat y Fases**: hora local de la última salida, **Reanudar** (`aprobar_tarea` → `Tarea::reanudar`) y **Cancelar** (`descartar_tarea`). La cabecera dice **Detenida** y el resumen pide atención. Las acciones muestran errores y respetan los límites y permisos existentes. No se creó un panel independiente.
- Se corrigió la cuenta del resumen para considerar la cuenta heredada del proveedor actual. El mensaje de creación nuevo remite al estado actual de Fases; no se reescribió el historial de conversaciones anterior.

Ejemplo del campo nuevo dentro de `budget`:

```json
{
  "max_provider_invocations": 3,
  "silence_timeout_ms": 1200000
}
```

## Verificación de la primera ronda

| Comprobación | Resultado |
| --- | --- |
| `bun test src` | **690 pasan**, 0 fallos |
| `bun run check` | Control de líneas correcto; 4 errores en la terminal por dependencias locales ausentes |
| `cargo test --offline`, Fiber | Compila; la biblioteca encuentra restricciones del sandbox |
| Fiber con `--no-fail-fast` | **526 pasan, 16 fallan, 2 ignoradas**; todos los grupos de integración pasan |
| `cargo test --offline`, Tauri | **130 pasan, 7 fallan** por puertos locales denegados |
| Prueba pura `despertar` | Pasa con relojes simulados |
| `cargo check --offline --target x86_64-pc-windows-msvc --lib`, Fiber | Correcto |
| `git diff --check` | Correcto |
| Detector de diseño sobre aviso y vista de tarea | Sin hallazgos |

Las pruebas nuevas cubren los límites predeterminado/configurable, lectura de presupuestos anteriores, renovación por bytes, margen de despertar, respuesta en su primer muestreo, script silencioso y salida periódica por ambos canales, recuperación serial y concurrente con ejecutor falso, conservación/restitución del worktree, estado del aviso y conexión de ambos botones.

Los 16 fallos de Fiber corresponden a `sandbox-exec: sandbox_apply: Operation not permitted` o listeners locales denegados (API, MCP y canario de pruebas). Incluyen la prueba nueva del proceso silencioso: debe ejecutarse fuera del sandbox. Los 7 fallos de Tauri son listeners de las pruebas de biblioteca, autenticación y transporte, también con `Operation not permitted`. No se debilitaron ni omitieron estas pruebas.

Los cuatro errores de Svelte están en `src/lib/modulos/terminal/sesion.ts`: faltan `@xterm/xterm` y `@xterm/addon-fit`, y los dos parámetros asociados pierden sus tipos. No se instalaron dependencias. Ningún archivo supera 950 líneas; el máximo sigue en 939.

## Límites pendientes

Falta validar suspensión real y presentación en WebKit/Tauri, ejecutar las pruebas de aislamiento fuera del sandbox y ejecutar Windows en hardware. No se midieron batería, arranque ni memoria en una Mac real. El detector solicitado también puede interpretar un ajuste manual grande del reloj como suspensión; solo muestra el aviso; el silencio se sigue midiendo con el reloj monotónico, sin sumar ese salto.

No se usaron Playwright, Node, Electron ni Chromium; no se añadieron dependencias ni se modificaron servicios reales. Se conservó `CARGO_TARGET_DIR` y los archivos ajenos que ya estaban presentes.

## Segunda ronda: nombre, detalles y recuperación autónoma

- `objetivo_texto::componer` reúne nombre y detalle, evita repetir un nombre ya contenido y recorta únicamente el nombre para respetar `MAX_OBJECTIVE_CHARS`. Si el detalle por sí solo es inválido, el validador lo rechaza sin truncarlo.
- La creación completa las variantes después de calcular `firma_solicitud` y de comprobar la idempotencia. La lectura de objetivos guardados no transforma manifiestos, firmas ni evidencia. `agents.rs` y `con_objetivo_auditoria` siguen recibiendo el mismo `objective` persistido que compara `entrega_pr.rs`.
- Las fases y las divisiones usan la misma función. Se eliminó el recorte previo de 800 caracteres de los detalles al dividir. La proyección `objetivo_agente` también lleva nombre y criterio al planificador de fases, sin modificar el objetivo guardado.
- El aviso al despertar dice «puede estar detenida», conserva Reanudar/Cancelar y no tiene vencimiento. Se retira al observar salida posterior; las ediciones de archivos o el paso del tiempo no cuentan como respuesta. Consulta actividad solo mientras hay avisos activos, con cursor, sin solapamiento y pausando al ocultarse el documento. Cambiar entre pestañas del proyecto conserva el aviso.
- Reanudar una corrida viva requiere el gesto de la persona: registra la solicitud antes de señalar cancelación, conserva el parcial serial/concurrente y espera su conciliación antes de aprobar el siguiente intento. No detiene el intento si no queda presupuesto. Si no se confirma la terminación o cambia HEAD, bloquea la reanudación. Cancelar mantiene la cancelación de fase existente.
- Pruebas nuevas: nombre «airpods», deduplicación, Unicode y límite, lectura de un objetivo antiguo con su firma intacta, tres horas suspendida con relojes simulados, aviso sin plazo, botones y reanudación del parcial serial/concurrente.

No se encontró `briefs/reanudar.md` en este checkout; se revisó la implementación existente y este informe de la ronda anterior. No se usaron servicios reales ni agentes reales para las pruebas.

### Verificación de la segunda ronda

| Comprobación | Resultado |
| --- | --- |
| `bun test src` | **693 pasan**, 0 fallos |
| `bun run check` | Límite de líneas correcto (máximo 939); los mismos 4 errores previos de Xterm en `terminal/sesion.ts` |
| `cargo test --offline --no-fail-fast`, Fiber | **530 pasan, 16 fallan, 2 ignoradas**; las 28 pruebas de fases concurrentes y las 32 de objetivos persistentes pasan |
| `cargo test --offline --no-fail-fast`, Tauri | **130 pasan, 7 fallan** |
| `git diff --check` | Correcto |

Los 16 fallos de Fiber y 7 de Tauri siguen siendo las restricciones de `sandbox-exec` y listeners locales detalladas en la primera ronda. Las pruebas nuevas pasan, incluida la prohibición de reanudar si no se confirma la terminación. No se instalaron Xterm ni otras dependencias para ocultar los errores existentes.

Pendiente de validación manual: suspensión real de la Mac, presentación del aviso en WebKit/Tauri y ejecución fuera del sandbox de las pruebas que requieren Seatbelt o puertos. No se midieron arranque, memoria, fluidez ni batería en hardware. No hubo commit, push, cambio de rama, migraciones ni comunicación con servicios reales.
