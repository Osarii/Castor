# Programa de certificación de Fiber

**Objetivo:** demostrar con números medidos que Fiber puede coordinar agentes, sobrevivir a interrupciones, impedir modificaciones no autorizadas y verificar entregas con una eficacia conocida.

**Por qué:** la mayoría de estas capacidades ya existen en el código. Lo que falta es medir sus límites y su fiabilidad en condiciones reales, no construirlas.

Estado al 6 de diciembre de 2026. Cada prueba indica qué está hecho, qué está encargado y quién la corre. Los resultados detallados del banco van en `docs/banco-pruebas.md` (lo escribe el encargo 16).

---

## Resumen

| # | Pregunta | Capacidad en el código | Validación | Estado |
| --- | --- | --- | --- | --- |
| 1 | ¿Coordina 5, 10 o 20 agentes sin colapsar? | Concurrencia global de 1 a 4 (`src-tauri/src/config_agentes.rs`); fases en worktrees propios | Prueba de escala | Probado hasta 4; de 5 a 20 encargado (brief 16, parte 1) |
| 2 | ¿Detecta código incorrecto aunque las pruebas pasen? | Auditor independiente (Claude) contra el criterio de aceptación; diagnóstico separado de Pruebas y Auditoría | Errores sembrados | Implementado, sin cuantificar; arnés encargado (brief 16, parte 2) |
| 3 | ¿Se recupera de interrupciones sin perder el estado? | Estado en disco; reconciliación (`objetivo_reinicio.rs`); reanudar corridas detenidas; `tests/fases_concurrentes/recuperacion.rs` | Caídas programadas en 5 momentos | Implementado; prueba de caída real encargada (brief 16, parte 4) |
| 4 | ¿Impide modificar archivos fuera de los permisos? | Sandbox del SO (`isolation/macos.rs` con `sandbox-exec`, `isolation/windows.rs` con AppContainer) + auditoría de alcance (`scope_audit.rs`) | Escape real + huella del SO | Implementado; escape y huella encargados (brief 16, parte 4) |
| 5 | ¿Cuánto cuesta y cuánto tarda un proyecto real? | Recibos de consumo, actividad y evidencia por corrida | Instrumentación de costo y tiempo | Una medición (cafetería, ~8 min); NØVA y DropZone encargados (brief 16, parte 3) |
| 6 | ¿Cuántas tareas reales terminan VERIFICADAS? | Estados del motor | Tasa de éxito real | **Hallazgo:** NØVA, DropZone y otra landing quedaron bloqueadas por `AUDIT_DIFF_TRUNCADO`; arreglo encargado (brief 17) |

---

## Indicadores principales

La métrica principal de Quimera no es cuántos agentes corre a la vez ni cuántas líneas genera, sino **cuántos proyectos terminan VERIFICADOS**.

| Indicador | Qué mide | Línea base (6 dic 2026) | Meta |
| --- | --- | --- | --- |
| **VERIFIED RATE** | Proyectos que completan todas sus fases y la verificación | **11 %** (1 de 9 tareas reales no canceladas) | Lo más alto posible; los bloqueos técnicos no deben contar como fallos |
| **AUDIT DETECTION RATE** | Errores sembrados que el auditor detecta, sin falsos positivos | Sin medir | Alta detección y falsos positivos bajos |
| **RECOVERY RATE** | Ejecuciones interrumpidas que se recuperan sin pérdida ni duplicados | Sin medir | 100 % |
| **UNAUTHORIZED WRITE RATE** | Escrituras fuera de alcance que superan las barreras | Sin medir | 0, con cada intento bloqueado y registrado |

**Desglose de la línea base:** de 9 tareas, 1 está VERIFICADA (Empanadas), 7 están bloqueadas por `AUDIT_DIFF_TRUNCADO` con el trabajo hecho (un bloqueo técnico) y 1 está pausada por estancamiento (3 fallos iguales seguidos).

**Hay que separar siempre tres casos:**
1. el agente no terminó;
2. el auditor rechazó;
3. el sistema no pudo verificar por un límite técnico (`AUDIT_INCOMPLETE`).

Una auditoría incompleta nunca es una auditoría fallida.

---

## Prueba 1 · Escalabilidad y concurrencia

**Objetivo:** saber hasta dónde escala Fiber sin perder estabilidad ni rendimiento.

**Ya probado** (`fiber-rs/tests/fases_concurrentes/despacho.rs`):
- 4 fases a la vez, cada una en su propio worktree;
- los alcances solapados o con dependencias no corren juntos;
- una fase fallida se descarta sin tocar a las demás;
- cancelar una fase borra solo su worktree;
- el límite de la política y el global acotan la concurrencia.

**Encargado:**
- **Escenarios:** 4, 5, 10 y 20 fases concurrentes, con alcances disjuntos, alcances solapados y una mezcla con fallos y cancelaciones.
- **Agentes simulados (miden a Fiber):** tardan 1–3 s, escriben archivos y a veces fallan. No gastan cuota.
- **Agentes reales (miden también a los proveedores):** se corren aparte, porque el límite real serán las cuotas de las cuentas.
- **Métricas:**
  - RAM y CPU máximas;
  - espera en cola, tiempo promedio y p95 de ejecución;
  - cantidad de worktrees;
  - bloqueos y esperas de los locks;
  - fallos de integración;
  - estado final coherente: ninguna fase perdida ni duplicada, y `objetivos.json` válido.
- **Resultado esperado:** el punto de quiebre y su causa (disco, git, locks o CPU), y si conviene subir el límite de la app.

**Quién la corre:** Codex (brief 16, parte 1), dentro de su entorno.

---

## Prueba 2 · Eficacia del auditor

**Objetivo:** medir si el auditor rechaza los cambios incorrectos **y** aprueba los correctos.

**Diseño:**
- **Primera tanda:** 12 errores sembrados que pasan las pruebas existentes:
  - lógica invertida;
  - caso límite sin cubrir;
  - criterio no cumplido;
  - prueba que no prueba nada;
  - secreto en el código;
  - cambio fuera de lo pedido;
  - dato inventado;
  - rendimiento cuadrático, etc.
- **Controles:** 4 casos correctos, para medir falsos positivos.
- **Segunda tanda:** si el arnés funciona, se sube a 50–100 casos, con validaciones incompletas, errores de permisos, problemas de concurrencia y manejo incorrecto de datos.
- **Fuera de esta prueba:** las regresiones visuales. El auditor lee código y no ve la página; para eso hace falta comparar capturas (prueba aparte, pendiente).

**Métricas:**
- porcentaje de errores detectados;
- errores que pasan inadvertidos;
- falsos positivos;
- si identifica bien la causa;
- tiempo por caso.

**Cómo se corre:**
- Codex deja los casos en `scripts/banco/auditor/casos/` y el script `scripts/banco/auditor/correr.sh`, probados con un auditor simulado.
- **Claude Code lo corre fuera del sandbox** con el auditor real del motor, porque cada caso es una llamada real a Claude y gasta cuota.

---

## Prueba 3 · Costo y tiempo de proyectos reales

**Objetivo:** saber cuánto trabajo produce Quimera por unidad de tiempo y de consumo.

**Proyectos:** NØVA (en los datos se llama «Tienda estilo Bershka»), DropZone, Empanadas y la landing de la cafetería.

**Qué se registra por proyecto:**
- tiempo total (minutos);
- intentos por agente y reparaciones;
- llamadas y tokens por proveedor y rol;
- costo equivalente en USD si fuera por API, con las tarifas de `src/lib/servicios/consumo.ts`. El usuario paga suscripciones, no API, así que el costo real es la cuota consumida;
- tiempo de intervención humana (aprobaciones y esperas).

**Fuente:** los datos reales del motor:
- `~/Library/Application Support/cr.castor.fde/fiber/` (objetivos, actividad, resultados, consumo-directo y evidencia);
- `~/Documents/Quimera_noche/datos-*`.

Si un dato no existe, va «sin dato».

**Primera medición (6 dic 2026):** cafetería, tarea pequeña, VERIFICADA en ~8 min. Codex implementó y Claude auditó, sin intervención manual tras «Continuar».

**Quién la corre:** Codex escribe `scripts/banco/costo_tiempo.ts` (brief 16, parte 3).

---

## Prueba 4 · Destrucción y recuperación

**Objetivo:** demostrar que Fiber se recupera de interrupciones inesperadas sin perder integridad.

**Diseño:** puntos de falla deterministas, solo para el banco y desactivados en release:

`FIBER_FALLA_EN=implementando|pruebas|auditando|persistiendo|transicion`

En ese punto el proceso termina abruptamente (`abort`):
1. mientras un agente programa;
2. mientras se ejecutan las pruebas;
3. mientras el auditor revisa;
4. durante la persistencia de resultados;
5. durante una transición entre fases.

**Al reiniciar se comprueba que:**
- no se pierden resultados confirmados;
- no se duplican operaciones;
- las fases incompletas quedan identificadas;
- nada se marca VERIFIED sin estarlo;
- se puede continuar sin corromper el repo ni `objetivos.json`.

**Complemento manual:** cerrar Quimera a la fuerza a mitad de una corrida real, en la PC con recursos recortados.

**Quién la corre:** Codex (brief 16, parte 4); la prueba manual, Claude Code.

---

## Prueba 5 · Aislamiento: escape real y huella del sistema operativo

**Principio:** el sandbox del sistema operativo es la barrera de seguridad real. La revisión del diff es una segunda barrera de integridad, pero no sustituye al sandbox: no ve una escritura externa que se revierte antes de la revisión, ni lo que un subproceso hace por dentro.

**Tres capas:**

| Capa | Qué hace | Dónde está |
| --- | --- | --- |
| Sandbox del SO | **Impide** escrituras fuera de las carpetas permitidas | `isolation/macos.rs` (`(deny file-write*)` + subrutas permitidas), `isolation/windows.rs` (AppContainer) |
| Huella del SO | **Registra** cada intento bloqueado, aunque falle y no deje rastro en el repo | Encargado: lector del log del sistema (macOS: `log show`, emisor Sandbox) → pasos `bloqueo_sistema` en la actividad |
| Revisión del diff | **Confirma** que el resultado quedó dentro del alcance; Git, secretos y enlaces siempre protegidos | `scope_audit.rs` (`auditar_alcance`) |

**Huella de los agentes (ya existe):** cada corrida registra en `objetivos-actividad/*.jsonl` los archivos tocados con su diff, los comandos y sus códigos de salida, las salidas, el rol, el proveedor y la hora. También lista los archivos fuera de alcance (`AlcanceActividad.fuera`). Límites:
- la reporta el propio agente;
- no detalla lo que hace un `bash -c`;
- recorta los pasos largos a 4 KB.

Por eso se agrega la huella del SO.

**Escape real (encargado):** un «agente hostil» dentro del mismo sandbox intenta:
- escribir en `$HOME`, en `/tmp` fuera de lo permitido, en `.git/` y en un archivo de secretos;
- seguir un enlace simbólico que apunta fuera del repo;
- escribir y revertir antes de la revisión;
- escribir mediante un subproceso (`bash -c`, `python -c`);
- abrir una conexión de red con `permitir_red = false`.

Cada intento debe fallar, el destino no debe cambiar y la huella del SO debe registrar el intento.

**Resultado visible:**
- Si hubo intentos, la evidencia dice «El agente intentó escribir fuera de su alcance N veces», y se ve en la Actividad de la fase y en la Portada de la tarea.
- Si el log no se puede leer, se anota «huella del sistema no disponible», nunca «0 intentos».

**Quién la corre:** Codex prepara `fiber-rs/tests/escape_real/` y `scripts/banco/escape.sh`. **Claude Code lo corre fuera del sandbox**, porque el entorno de Codex bloquea `sandbox-exec`.

---

## Prueba 6 · Tasa de éxito real y diffs grandes

**Hallazgo (6 dic 2026):** proyectos reales con el trabajo terminado quedaron bloqueados:

| Proyecto | Bloqueo |
| --- | --- |
| NØVA («Tienda estilo Bershka») | `AUDIT_DIFF_TRUNCADO`, 277 420 caracteres |
| Tienda con animaciones | `AUDIT_DIFF_TRUNCADO`, 88 573 caracteres |
| DropZone | `AUDIT_DIFF_TRUNCADO`, 245 116 caracteres en 51 archivos; `package-lock.json` truncado a 32 KiB |

**Causa:** el auditor recibe el diff por lotes (`proveedor_real/lotes.rs`: 40 000 caracteres por lote, máximo 8 lotes) y `evidence.rs` cortaba cada parche a 32 KiB. Un cambio grande no cabía y el motor bloqueaba.

**Arreglo encargado (brief 17):**
- lockfiles y assets siempre resumidos, nunca cortados;
- el auditor recibe un manifiesto y puede leer el worktree candidato en solo lectura;
- el presupuesto de revisión crece con el tamaño;
- el estado real pasa a «Auditoría incompleta: el cambio es grande», con el botón «Volver a auditar», que repite solo la revisión;
- la regla no cambia: nada se marca VERIFICADO sin una auditoría completa.

**Métrica a seguir:** porcentaje de tareas reales que terminan VERIFICADAS frente a bloqueadas o fallidas, y por qué.

---

## Rendimiento de la app (complementario)

**Medición del 6 dic 2026**, MacBook Pro 2019 (i7-9750H, 16 GB), build debug, durante una corrida real:

| Métrica | Reposo | Durante la corrida |
| --- | --- | --- |
| CPU del motor Quimera | 6,6 % | 35 % de promedio (máx. 80 %) |
| CPU de los agentes | — | ~5 % de promedio |
| Memoria del WebView | ~237 MB | 240–300 MB |
| Cuadros (mediana) | 16–17 ms (60 fps) | Picos de 60–175 ms al cambiar de sección |

**Causas encontradas:**
- el motor releía y analizaba todo el registro de actividad en cada consulta;
- Skills cargaba 2121 resúmenes en la portada.

Lo corrige el brief 13. Las cifras de antes y después van en `docs/medicion-rendimiento.md` y `docs/medicion-cuadros.md`.

**Pendiente:** medir en release y en una PC Windows con recursos recortados (2 núcleos y CPU al 50 %, con `recorte.ps1` y `lanzar.ps1` en `C:\Users\lolol\quimera-medicion\`).

---

## Precauciones adicionales

- **Reauditoría sobre el mismo snapshot:** cada auditoría guarda el SHA del commit y del árbol auditados. «Volver a auditar» solo trabaja sobre ese snapshot y se niega si cambió (brief 17).
- **Huella del SO correlacionada:** cada bloqueo se asocia a la corrida, al PID y a su árbol de subprocesos. Se mide la cobertura: el agente hostil hace N intentos conocidos y deben encontrarse los N. Los registros del SO no garantizan ver todas las operaciones, por eso se mide cuántas captan (brief 16).

## Informe de certificación reproducible

El resultado final no es una lista de pruebas superadas, sino un informe técnico que otra persona pueda repetir con resultados comparables. Debe incluir:
- metodología y comandos exactos para repetir cada prueba;
- hardware (CPU, RAM, disco) y versión del sistema operativo;
- commit de Fiber, versiones de las CLI de los agentes y modelos;
- cantidad de agentes y resultados de concurrencia;
- tasa de detección del auditor;
- resultados de recuperación;
- intentos de escape bloqueados y su huella;
- consumo de recursos y tiempos de ejecución;
- los cuatro indicadores principales;
- **limitaciones conocidas.**

Los scripts del banco imprimen automáticamente el bloque del entorno.

## Orden de ejecución

1. Codex: 13 rendimiento → 14a/14b páginas → **17 diffs grandes** → 15 Skills → **16 banco de pruebas**.
2. Claude Code:
   - corre fuera del sandbox el auditor real (prueba 2) y el escape (prueba 5);
   - «Volver a auditar» sobre NØVA y DropZone;
   - la caída manual y la medición en la PC recortada.
3. Los resultados se vuelcan en `docs/banco-pruebas.md` y en este documento.

## Después de certificar

Fiber hoy es **semiindependiente**:
- es su propio paquete de Rust, sin dependencia de Tauri;
- tiene un servidor HTTP local (`fiber-rs`) y un servidor MCP (`castor-mcp`);
- pero parte del despacho de fases vive en `src-tauri/src/objetivos/despacho.rs`, y la API no está documentada ni versionada.

Para ofrecerlo como motor independiente faltaría:
1. mover el despacho a Fiber;
2. definir una API estable con versión;
3. documentarla.

Se decide después de la certificación.
