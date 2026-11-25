# Auditoría de Castor — 2026-11-24

Cuatro auditorías de solo lectura sobre la rama `claude/ui-logica` (commit `e8aaf37`), con las corridas reales del día como evidencia.

| Alcance | Agente | Qué revisó |
|---|---|---|
| A | Codex `gpt-6-sol` (esfuerzo bajo) | Ciclo de vida de objetivos y tareas (Rust) |
| B | Codex `gpt-6-sol` (esfuerzo bajo) | Ejecución de agentes, auditor, alcance y git (Rust) |
| C | Gravity `gemini-4-neon-medium` | Interfaz Svelte/TS y sus contratos con Tauri |
| D | Gravity `gemini-4-neon-medium` | Puente Tauri, ciclo de vida de la app, CI y análisis de las 12 corridas |

**Estado actual de UI y CI:** véase la sección 7, que sustituye los estados históricos de esas áreas en las secciones 1, 4 y 6.

**Estado de cada hallazgo:** *Verificado* = lo comprobé leyendo el código yo mismo. *Del informe* = lo dijo un auditor y no lo he comprobado. Los informes crudos no se guardan en el repo.

**Actualización posterior (2026-11-25):** V3 queda atendido en el flujo de diff para el auditor: los archivos nuevos se incorporan con un índice temporal y solo se adjuntan los autorizados, sin alterar el índice del usuario. V4 también queda endurecido: cualquier parche individual truncado impide PASS. La detección de pruebas y severidad baja se documentan en [informe de lógica de pruebas y auditoría](informe_logica_pruebas-auditor.md).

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

## 6. Verificación Rust en `codex/trello-rust`

Estados respecto al código de esta rama (no respecto al commit auditado). Los hallazgos de Svelte y CI quedan fuera del alcance Rust solicitado.

| Hallazgo | Estado | Evidencia en esta rama |
|---|---|---|
| V1, campos omitidos en `listar` | Confirmado y arreglado previamente | `autonomia.rs` serializa los seis campos; aserciones de contrato en su prueba unitaria. |
| V2, `crear_proyecto` snake_case | Confirmado y arreglado previamente (§7) | TS ya envía `baseCommit`. |
| V3, `git add -N` sobre índice del usuario | Confirmado y arreglado previamente | `evidence.rs::diff_fase` usa `GIT_INDEX_FILE` temporal y su prueba comprueba el índice original. |
| V4, PASS con diff truncado | Confirmado y arreglado previamente | `proveedor_real.rs::bloquear_pass_diff_truncado` impide PASS; prueba dedicada. |
| V5, supervisor pierde stdout | Confirmado y arreglado previamente | `proveedor_real.rs::error_supervisor` conserva stdout, stderr y respuesta. |
| V6, aprobación sin confirmación ni origen | Confirmado y arreglado previamente | `objetivos.rs` valida `confirmado`; la acción persistente registra origen (con `desconocido` como respaldo). |
| Incidente 1, salida vacía por denegación de herramienta | Confirmado y arreglado aquí | `proveedor_real` clasifica señales explícitas de denegación en stdout/stderr como `AUDITOR_TOOL_DENIED` antes de exit/JSON; prueba sin agentes reales. |
| Incidente 3, código 1 de Claude con stderr vacío | No verificable sin lanzar una misión real | Se prohíbe gastar cuota; queda como hipótesis del informe. |
| Cancelar y eliminar misión en curso | Confirmado y arreglado aquí | `JsonObjetivosStore::eliminar` rechaza toda tarea `EnCurso`, incluso cancelada; prueba de regresión. |
| Error de lectura del historial sustituido por lista vacía | Confirmado y arreglado aquí | `registrar_evento` propaga el error; `cambiar_con_detalle` comprueba el historial antes de escribir; prueba con JSON corrupto. |
| Aprobaciones repetidas duplican eventos | Confirmado y arreglado previamente | `autonomia.rs` retorna estado existente si la tarea pendiente ya se aprobó; prueba dedicada. |
| Reserva sin conciliación con uso observado | Confirmado y arreglado aquí (observación) | Despacho llena `uso_observado` desde recibos: invocaciones por agente y suma de duraciones conocidas; sin recibos conserva None. La reserva sigue siendo un techo conservador, no se devuelve cuota ni se infieren tokens/coste. |
| `sustituciones` no limita nada | Confirmado y arreglado aquí | Rotación automática y aprobación manual respetan `variante < sustituciones`; prueba con límite cero y variantes disponibles. |
| Error al guardar resultado ignorado | Confirmado y arreglado aquí | `autonomia/despacho.rs` propaga el fallo y deja el intento recuperable. |
| Recuperación marca `Verificada` sin alcance | Falso en esta rama | `objetivo_reinicio.rs` exige `leer_resultado`, que valida PASS, terminación y alcance antes de devolver evidencia VERIFIED. |
| Alcance comparado solo entre instantáneas | Confirmado; pendiente de decisión de diseño | Propuesta: validar el diff base contra el alcance global de misión y mantener atribución por turno para cada agente. Aplicarlo por implementador atribuye cambios de agentes anteriores al siguiente y rompe misiones de varios agentes; requiere separar ambos controles. |
| `dueno_de_archivo` no entiende `src/**` | Falso en esta rama | `coincide_alcance` cubre `/**`; pruebas en `scope_audit.rs`. |
| Independencia del auditor limitada al nombre | Confirmado; pendiente de decisión de diseño | Propuesta: definir un perfil de credenciales exclusivo de revisión y un HOME aislado con permisos de solo lectura; decidir qué proveedores soportan esa identidad antes de implementarlo. |
| `TableroProyecto` omite confirmación de `continuar` | Confirmado y arreglado previamente (§7) | Existe `window.confirm` antes del servicio. |
| Triple polling, orden de respuestas y errores tragados | Confirmado y pendiente (§7) | Propuestas sobre estado compartido y errores en §7. |
| `seguirLanzamientoFiber` deja intervalos vivos | Confirmado y pendiente (§7) | Los llamadores descartan el cancelador; propuesta en §7. |
| Mensajes de ejecución incorrectos, estado/versionado fijos | Confirmado: mensajes arreglados; barra pendiente (§7) | Desglose y propuesta en §7. |
| Chat re-dispara `gitHead` y compositor borra antes de validar | Confirmado: compositor arreglado; sincronización pendiente (§7) | Desglose y propuesta en §7. |
| `planificar_fases` bloquea hilo principal | Falso en esta rama | Comando `async` usa `spawn_blocking`; la invocación no tiene cancelación explícita. |
| Servidor sin enlace y posible Bearer a tercero | Confirmado; pendiente de decisión de diseño | Propuesta: publicar el endpoint solo tras bind exitoso y verificar identidad por handshake ligado a la instancia antes de enviar Bearer; acordar el contrato cliente/servidor. |
| Condición de carrera `latest.json` en publicación | Confirmado y arreglado (§7) | Serialización de matriz y workflow. |
| Versión sin validar, permisos amplios, acciones sin pinning | Versión: falso; permisos arreglados; pinning pendiente (§7) | Desglose y propuesta en §7. |
| Otros comandos Tauri síncronos | Confirmado y arreglado aquí | `git_head` y `actividad_corrida` son async y delegan proceso/filesystem a `spawn_blocking`, conservando sus argumentos y resultados. |
| `data_dir` con respaldo `/tmp/castor` | Falso en esta rama | Las rutas inspeccionadas usan `app_data_dir` y fallan explícitamente si no está disponible. |
| Cierre de `tauri dev` cancela corrida | Confirmado; pendiente de decisión de diseño | Propuesta: elegir entre cancelación ordenada con persistencia al cerrar o trabajador externo al proceso; definir primero si las corridas deben sobrevivir al cierre de la app. |
| Confirmación de recuperación de huérfanos al arrancar | Falso en esta rama | `src-tauri/src/lib.rs::run` llama `recuperar` desde setup. |

### Verificación de las tareas en `codex/trello-motor`

No se lanzaron misiones reales. `cargo test` en fiber-rs compila; la última ejecución dejó 156 pruebas unitarias correctas, 10 fallidas y 2 ignoradas. Los fallos incluyen bind de sockets y sandbox-exec bloqueados por el sandbox, y disponibilidad de sesión Codex. No se afirma que la suite completa pase. La prueba nueva de actividad usa aislamiento falso y repositorio temporal y pasa por separado; las 10 pruebas de `objetivos_dominio` también pasan. En src-tauri: 32 correctas y 1 fallida por un socket denegado en `castor::transporte`; ambas ejecuciones compilaron.

El sandbox impide escribir el índice Git del worktree (está fuera de las raíces autorizadas), por lo que no se pudieron crear los dos commits solicitados. Cambios de tarea 1: actividad_corrida, emisión y prueba de actividad en proveedor_real, contrato. Tarea 2: resto de cambios Rust y esta auditoría; proveedor_real y sus pruebas contienen cambios de ambas tareas y requieren separar hunks al hacer los commits.

## 7. Verificación UI y CI en `codex/trello-auditoria-ui`

Estado frente al código actual. «Arreglado» indica cambio verificado después en la rama unida (`npm run check` sin errores y `bun test` con 248 pruebas correctas, fuera del sandbox del agente). No se modificó Rust, plantillas, Diseño ni las funciones de planificación reservadas.

| Hallazgo | Estado | Evidencia / propuesta |
|---|---|---|
| V2, `crear_proyecto` snake_case | Confirmado y arreglado previamente | `servicios/tauri/index.ts` ya envía `baseCommit: datos.base_commit ?? null`. |
| V6, aprobación desde UI | Confirmado y arreglado previamente | Los botones solicitan confirmación; `servicioObjetivos.aprobarTarea` envía `confirmado` y `origen`. La persistencia Rust queda fuera de esta revisión. |
| `TableroProyecto` omite confirmación | Confirmado y arreglado previamente | `continuar` retorna si `window.confirm` se rechaza antes de invocar el servicio. |
| Triple polling y respuestas fuera de orden | Confirmado y pendiente | `App`, `AvanceObjetivo` y `TrabajoPersistente` mantienen consultas independientes; no hay exclusión de solicitudes solapadas. Propuesta: definir un único estado compartido de objetivos y su política de refresco tras mutaciones antes de centralizar el sondeo. |
| Errores tragados en polling | Confirmado y pendiente | `TrabajoPersistente.recargarSilencioso` ignora errores; los otros dos muestran o guardan error. Propuesta: acordar un indicador de datos desactualizados que conserve la última respuesta y comunique el fallo sin alertas repetidas. |
| `seguirLanzamientoFiber` sin limpieza | Confirmado y pendiente | El servicio devuelve `detener` y corta tras finalizar o cinco errores, pero `lanzarTrabajoFiber` y `DetalleTrabajo` descartan el cancelador. Propuesta: decidir si el seguimiento pertenece a la sesión global (publicación aunque se cierre el detalle) o a la vista; asignarle un propietario y limpieza explícitos. |
| `FasesResumen` afirma que sigue en curso ante archivo faltante | Confirmado y arreglado | Mensaje neutral «No hay evidencia disponible»; se conserva la actividad condicionada al estado real de tarea. No se tocaron capturas ni componentes de Diseño. |
| `DiffTarea` afirma que sigue en curso ante archivo faltante | Confirmado y arreglado | Mensaje neutral para evidencia no disponible; un archivo ausente no prueba ejecución. |
| `BarraEstado`: «Servidor local» y «v0.1.0» fijos | Confirmado y pendiente | Ambos literales permanecen. Propuesta: usar la versión instalada de Tauri y definir qué conexión representa el indicador (backend local o Supabase); no confundir la conectividad Realtime con salud del servidor. |
| Chat: efecto vuelve a cargar contexto y puede pisar edición / disparar `gitHead` | Confirmado y pendiente | El efecto inicial lee el contexto reactivo; guardar el SHA vuelve a escribirlo y puede restaurar campos mientras se editan. El efecto `gitHead` sí cancela respuestas antiguas y comprueba que base y repo siguen siendo válidos. Propuesta: definir cuándo sincronizar contexto externo frente a un borrador local y limitar la inicialización al cambio de proyecto. |
| `CompositorChat` borra antes de validar | Confirmado y arreglado | El callback devuelve aceptación; se borra solo tras resultado positivo, conservando texto en rechazo y fallo. Único consumidor actualizado; tres pruebas ejecutan el manejador real sin DOM ni agentes. |
| Incidente 6: controles por frases exactas | Confirmado y pendiente | `esMensajeControl` decide si exigir alcance mediante una lista de frases; otras consultas pasan a validación de construcción. Propuesta: distinguir consulta y ejecución explícitamente en el contrato del chat; mantener la validación de alcance al ejecutar. |
| Carrera `latest.json` | Confirmado y arreglado | Las tres plataformas publicaban en paralelo con `uploadUpdaterJson: true`. `max-parallel: 1` serializa escritores; concurrencia global de publicación sin cancelación impide dos releases simultáneos dentro de este repositorio. |
| Versión inyectada sin validar formato | Falso en esta rama | El paso `preparar` ya restringe a `/^0\.1\.\d+$/` antes de producir el output usado por el shell; también rechaza modificar releases publicados. |
| Permisos mínimos de workflows | Confirmado y arreglado | Se añade `contents: read` en lanzamiento, Windows y host. Seguridad ya lo tenía; Diseño queda reservado. Publicación conserva el PAT explícito para el repositorio de releases. |
| Acciones sin pinning | Confirmado y pendiente | Persisten referencias por tag (`@v4`, `@v2`, `@stable`, etc.). Propuesta: fijar SHA verificados de los upstream y acordar actualizaciones automáticas; sin acceso de red no se inventan hashes. Diseño queda a cargo del compañero. |
| YAML inválido en seguridad (detectado al validar) | Confirmado y arreglado | `run: cargo test security::` necesita comillas por los dos puntos finales. Se cita el escalar sin alterar el comando. |

**Verificación realizada:** los cinco YAML se parsearon con Ruby/Psych; aserciones locales verificaron `max-parallel`, `cancel-in-progress` y permisos de los cuatro workflows no reservados. No se ejecutó ningún workflow ni script de arranque. Los scripts `puente/arrancar.sh` e `instalar-servicio.sh` se leyeron; no contienen la publicación de `latest.json` ni la inyección de versión auditadas.

Las siete pruebas nuevas pasan (tres del compositor y cuatro de workflows, incluida ejecución del preparador con versiones válidas y maliciosas contra dobles locales). En `prototipo`, `npm run check` supera el límite de líneas pero falla al acceder a la caché externa de Bun (`EPERM`); faltan dependencias. `bun install --cache-dir /tmp/castor-bun-cache` falla por `DNSResolveFailed`. `bun test` completo da 127 pass y 21 fail, con módulos ausentes y fallos en chats; **no se afirma que la suite esté verde**. No se crean commits mientras no pasen ambas comprobaciones obligatorias.

Riesgo de publicación: la serialización alarga la compilación y no coordina escritores externos a este repositorio; mantener un único publicador en `Osarii/releases`. El pinning sigue pendiente.
