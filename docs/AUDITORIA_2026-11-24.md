# Auditoría de Castor — 2026-11-24

Cuatro auditorías de solo lectura sobre la rama `claude/ui-logica` (commit `e8aaf37`), con las corridas reales del día como evidencia.

| Alcance | Agente | Qué revisó |
|---|---|---|
| A | Codex `gpt-6-sol` (esfuerzo bajo) | Ciclo de vida de objetivos y tareas (Rust) |
| B | Codex `gpt-6-sol` (esfuerzo bajo) | Ejecución de agentes, auditor, alcance y git (Rust) |
| C | Gravity `gemini-4-neon-medium` | Interfaz Svelte/TS y sus contratos con Tauri |
| D | Gravity `gemini-4-neon-medium` | Puente Tauri, ciclo de vida de la app, CI y análisis de las 12 corridas |

**Estado de cada hallazgo:** *Verificado* = lo comprobé leyendo el código yo mismo. *Del informe* = lo dijo un auditor y no lo he comprobado. Los informes crudos no se guardan en el repo.

## 1. Hallazgos verificados

| # | Sev. | Hallazgo | Dónde |
|---|---|---|---|
| V1 | Alta | **`listar` omite 6 campos que la interfaz espera** (`base_integrada`, `division_aplicada`, `candidato_reversion`, `historial_misiones`, `uso_intentos`, `diagnostico`). Tras recargar, la UI pierde la base integrada, la división aplicada y el historial de intentos. | `fiber-rs/src/autonomia.rs:83-97` |
| V2 | Alta | **`crear_proyecto` envía `base_commit` en snake_case.** Tauri 2 espera `baseCommit`; el parámetro opcional llega como `None` sin error y el commit base se descarta en silencio. | `src/lib/servicios/tauri/index.ts:8-15` y `src-tauri/src/castor/comandos.rs:36` |
| V3 | Alta | **El motor modifica el índice git del repo del usuario** (`git add -N` sobre todo archivo nuevo) y lo hace aunque la misión falle. | `fiber-rs/src/evidence.rs:68` |
| V4 | Alta | **El auditor ve el diff truncado a 12 000 caracteres** (`[DIFF TRUNCADO]`) y aun así puede dar PASS. | `fiber-rs/src/proveedor_real.rs:90` y `:637` |
| V5 | Media | **El diagnóstico del supervisor pierde `stdout`**: solo se guarda `stderr`, que estaba vacío en los dos `SUPERVISOR_EXIT_NONZERO: 1`. Por eso no sabemos por qué falló. | `fiber-rs/src/proveedor_real.rs:459-465` |
| V6 | Media | **`aprobar_tarea` no pide confirmación ni registra quién la pidió.** `continuar` sí valida `confirmado`. No hay ninguna llamada automática en la interfaz: solo botones. | `src-tauri/src/objetivos.rs:49`, `TarjetaAprobacion.svelte`, `DetalleObjetivo.svelte` |

## 2. Incidentes de hoy

1. **Auditor agy con salida vacía.** Causa: en modo sin pantalla `agy` intentó usar la herramienta `command`, se auto-denegó y no devolvió texto. El prompt «NO uses ninguna herramienta» lo mitiga, pero la configuración del rol de revisión sigue sin resolver los permisos (`agents.rs:168`, `:230`). Si el modelo ignora el prompt, vuelve a pasar. Conviene tratar una denegación de permiso como error propio antes de intentar leer JSON.
2. **`.DS_Store` fuera de alcance.** Causa: el `git add -N` de V3 lo incluía. Ya se filtra (commit `76863da`), pero el efecto lateral sobre el repo del usuario sigue.
3. **`SUPERVISOR_EXIT_NONZERO: 1` sin mensaje (4 s).** El comando es `claude --permission-mode plan --restricted --safe-mode --disable-slash-commands --strict-mcp-config --output-format json -p …` bajo `sandbox-exec`. Una salida inmediata con código 1 y `stderr` vacío sugiere que el CLI rechaza alguna bandera y escribe el error por `stdout`, que descartamos (V5). **Hipótesis sin probar:** ejecutar ese comando a mano y ver qué responde.
4. **Aprobación de las 08:49:18.** Los eventos registran `aprobar_tarea` (secuencia 41) y el intento reservado en el mismo segundo. Ningún `$effect`, temporizador ni atajo de la interfaz la llama; solo dos botones. Pudo ser un clic accidental (la tarjeta de aprobación aparece encima del compositor del chat) o una sesión con control de la pantalla. **No se puede atribuir** porque el evento no guarda actor ni origen.
5. **Intentos huérfanos tras reiniciar.** La recuperación existe (`autonomia/trabajador.rs:32`, `objetivos/despacho.rs:71`), pero A y D coinciden en que no se llama al arrancar la app, sino al iniciar el trabajador o al prevalidar. **Del informe, sin verificar del todo.** Mi commit `ae85b30` arregló la lógica interna, no el punto de llamada.
6. **Chat exigía commit base y archivos.** Corregido en la 0.1.7 solo en parte: C indica que `esMensajeControl` admite 15 frases exactas y todo lo demás activa `exigirAlcance`.
7. **Reiniciar `tauri dev` cancela la corrida.** El trabajador vive en un hilo del proceso y no hay manejador de cierre.

## 3. Resultado de las corridas (según D, 12 en total)

- 5 terminaron `BLOCKED` por `AUDITOR_JSON_INVALID` (defecto del motor + configuración del agente), 1 por `.DS_Store`, 1 por `MAX_REPAIRS_EXCEEDED` (repo vacío, presupuesto 0 reparaciones).
- 2 fallaron en el supervisor `claude` (incidente 3), 1 fue cancelada por el operador y 1 quedó huérfana sin evidencia (la de las 08:49).
- **Una sola `VERIFIED`**, y D señala que es débil: solo creó `docs/gsap.md` y pasó porque el comando de pruebas solo comprueba que exista algún archivo no vacío. Ninguna corrida de Empanadas llegó a VERIFIED.

## 4. Otros hallazgos de los informes (sin verificar)

**Ciclo de vida (A)**
- Cancelar y luego eliminar mientras la misión sigue en curso borra el objetivo y deja el resultado sin dueño.
- `historial de eventos`: un error de lectura se sustituye por lista vacía y se puede pisar el historial (`objetivos_store.rs:288`, `:384`).
- Aprobar repetidamente una tarea pendiente añade eventos duplicados.
- La reserva de presupuesto no se concilia con el uso observado, y `sustituciones` no limita nada.
- Se ignora el error al guardar el resultado y el intento se cierra igual (`autonomia/despacho.rs:196`).
- La recuperación marca `Verificada` sin repetir la comprobación de alcance del despacho normal.

**Ejecución y auditor (B)**
- El alcance del implementador se compara solo entre dos instantáneas, no contra el commit base.
- `dueno_de_archivo` compara por igualdad y no entiende `src/**`: un hallazgo de reparación sobre `src/app.js` termina `BLOCKED`.
- La independencia del auditor se limita al nombre; comparten el mismo `HOME`.

**Interfaz (C)**
- `TableroProyecto` llama `continuar` con `confirmado: true` sin pedir confirmación.
- Triple polling de `objetivos('listar')` sin control de orden y con errores tragados; `seguirLanzamientoFiber` deja un `setInterval` sin limpiar.
- `FasesResumen` y `DiffTarea` muestran «La corrida sigue en curso» ante cualquier archivo faltante; `BarraEstado` muestra «Servidor local» y «v0.1.0» fijos.
- El `$effect` del chat re-dispara `gitHead` y puede pisar lo que escribe el usuario; `CompositorChat` borra el mensaje antes de validar.

**Puente, app y CI (D)**
- `planificar_fases` es síncrono y ejecuta agentes en el hilo principal, sin timeout ni cancelación.
- Si el servidor embebido no logra enlazar, el token Bearer podría ir al puerto 8080 de otro proceso.
- Condición de carrera sobre `latest.json` en la publicación; la versión del workflow se inyecta sin validar formato; faltan permisos mínimos y pinning en el CI.
- Varios comandos síncronos bloquean el hilo principal; `data_dir` inconsistente con respaldo en `/tmp/castor`.

## 5. Orden de arreglo propuesto

1. **Diagnóstico del supervisor (V5) y probar el comando de `claude` a mano:** barato y desbloquea el incidente 3.
2. **Contratos de la interfaz (V1, V2):** son fallos funcionales claros.
3. **Evitar el `git add -N` en el repo del usuario (V3)** y **bloquear PASS con diff truncado (V4).**
4. **Registrar actor y origen en cada evento y confirmar `aprobar_tarea` (V6, incidente 4).**
5. **Llamar la recuperación de huérfanos al arrancar y cerrar bien las corridas al salir.**
6. El resto, por severidad.
