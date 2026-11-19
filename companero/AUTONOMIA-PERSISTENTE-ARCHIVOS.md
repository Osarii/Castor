# Autonomía persistente: qué archivos modificar

Para el agente de IA del compañero. Complementa `companero/CONTEXTO-AGENTE.md` (léelo primero). La visión está en el PDF «CASTOR – Propuesta de Autonomía Persistente» (versión 1.0, nov-2026), que el compañero tiene.

**Aviso de honestidad:** este mapa lo escribió otro agente leyendo nombres de archivos, los encabezados de la arquitectura y cifras de tamaño; **no leyó el código línea por línea**. Antes de editar, lee los archivos de la sección 2 y corrige este documento si algo no coincide.

## 1. Resumen de la propuesta (en 8 líneas)
Castor pasaría de «un agente que responde» a un **motor durable de tareas**: el usuario fija un objetivo, presupuesto, permisos y criterios de éxito; el sistema planifica fases y dependencias, ejecuta en entornos aislados, **verifica con evidencias** y **guarda un punto de reanudación** tras cada avance, de modo que un reinicio, una caída o el cierre de la interfaz no pierdan trabajo ni dupliquen efectos. Pilares: objetivos permanentes, planificación evolutiva, memoria de larga duración, agentes especializados (Director, Arquitecto, Investigador, Programador, QA, Seguridad, Documentador, Supervisor), autorecuperación, verificación autónoma y supervisión humana (**Castor Mission Control**: progreso verificado, costos, bloqueos, evidencias). Tres niveles de autonomía: supervisado, semiautónomo y autónomo controlado; acciones irreversibles o externas siempre requieren política explícita o aprobación.
**Hoja de ruta propuesta:** 1 persistencia de objetivos (reinicio sin pérdida) → 2 planificación duradera → 3 memoria y recuperación → 4 verificación automática → 5 multiagente sin conflictos → 6 control y presupuestos → 7 autonomía prolongada. **Primer hito:** un proyecto de 7 días que sobreviva a reinicios intencionales sin perder ni duplicar trabajo.

## 2. Lo importante: ya existe una base (no empieces de cero)
El PDF propone LangGraph, LiteLLM, Qdrant, PostgreSQL, Temporal, Daytona y Langfuse. **Este repo ya tiene un motor equivalente en Rust y una app de control**, y sus reglas (local, sin APIs de pago, «sin Node en el producto», ver `README.md`) chocan con esa pila. Recomendación: **extender lo existente** y proponer al usuario qué piezas del PDF se adoptan, una por una, antes de añadir infraestructura nueva.

| Pilar del PDF | Ya existe en | Notas |
|---|---|---|
| Motor de misiones, DAG, planificación | `orchestor/fiber/src/mission.rs`, `dag.rs`, `scheduler.rs`, `execution_coordinator.rs`, `contracts.rs` | Fiber: contrato S0, supervisor, implementadores, auditor, reparaciones, evidencia |
| Entornos aislados | `worktrees.rs`, `sandbox.rs`, `safe_git.rs`, `scope_audit.rs`, `trusted_runner.rs` | worktrees de git, `SCOPE_VIOLATION` falla cerrado |
| Verificación y evidencia | `evidence/<run_id>.json` (escritura atómica), `orchestor/docs/avisos-compuertas.md` | Auditor independiente: `PASS`/`REPAIR`/`BLOCK` |
| Costos y presupuesto | `uso.rs`, `orchestor/docs/uso-y-cuotas.md` | Presupuesto de invocaciones `1+N+1+R·(N+1)` |
| Mission Control | `orchestor/desktop/ui/src/lib/components/control/` (`MissionControl.svelte`, `Misiones.svelte`, `Detalle.svelte`, `Eventos.svelte`, `Recibos.svelte`, `Ciclos.svelte`, `Manifiesto.svelte`) | App Weir Desktop: Tauri 2 + Svelte 5 + Bun |
| Memoria semántica | `buscador/` (Castor Search en Go: FTS5 + sqlite-vec + embeddings Ollama) y el puente `orchestor/fiber/src/castor.rs` | Alternativa local a Qdrant para la primera iteración |
| Motor legado (referencia) | `orchestor/src/*.mjs`, `orchestor/server/*.mjs` | Node 22; solo para medir y comparar comportamiento |
| Roadmap existente | `orchestor/docs/roadmap/` y `orchestor/docs/arquitectura.md` | Léelos antes de proponer fases |

**Lo que parece faltar (verifícalo leyendo el código):** persistencia durable del estado del *objetivo* entre reinicios (diario de eventos + puntos de control + reanudación idempotente), reprogramación automática de la siguiente ejecución, reintentos limitados sin duplicar efectos externos, y el concepto de objetivo de larga duración (días o semanas) por encima de una misión.

## 3. Alcance decidido y cadencia: todas las fases, un sprint por día
**El usuario decidió:** construye las 7 fases del PDF, hasta donde llegues, sin esperar aprobación entre fases. Trabaja como un **scrum automático con un sprint por día**: la fase 1 se cierra hoy y la fase 2 arranca sola mañana, y así sucesivamente.
- **Sprint diario = unidad de trabajo.** Cada día tiene una meta, un criterio de terminado (pruebas que pasan y evidencias guardadas) y un **cierre con reporte** (qué se verificó, qué quedó pendiente y el consumo del día, solo informativo). Lo no terminado pasa al siguiente sprint y puede replanificarse.
- **Lo automático es el arranque:** un planificador lanza el siguiente sprint a una hora dada; el cierre del día es el punto de control. Antes de construir esto, lee `orchestor/desktop/ui/src/lib/components/control/Ciclos.svelte` y `orchestor/fiber/src/scheduler.rs`: puede que ya haya algo parecido que se pueda extender.
- **Sin límite de tokens ni de presupuesto** (decisión del usuario): no impongas topes de consumo ni detengas un sprint por gastar. Registra el consumo en el reporte diario solo como información (el PDF lo muestra en Mission Control).
- **El control se hace por reparaciones, no por tokens:** si un mismo agente acumula **3 reparaciones** en una tarea, el motor debe **avisar a la persona** y dejar esa tarea en estado «esperando decisión humana» (las tareas independientes siguen). **Decidido por el usuario:** la tarea NO continúa ni se reintenta hasta que la persona responda. Parte de `orchestor/fiber/src/avisos.rs` y de `orchestor/docs/avisos-compuertas.md`, que ya existen: extiéndelos, no crees otro sistema. El conteo debe sobrevivir a un reinicio (va en el diario de la fase 1).
- **Cómo se entrega el aviso:** tú solo emites el evento (`aviso_humano`: agente, tarea, motivo, evidencias, decisiones posibles) y guardas la respuesta cuando llegue. **El correo, la notificación en la app y la app móvil/web (login de empresarios y FDEs, control de dispositivos y decisiones desde el celular) las construye el usuario por separado: no las implementes.** No añadas servicios de correo ni notificaciones de pago.
- **Se mantienen** los reintentos limitados contra bucles infinitos (el PDF los pide) y los controles de seguridad ya existentes de Fiber (`SCOPE_VIOLATION`, `max_repairs`, auditor): no son límites de gasto y no se quitan.
- **Hasta donde llegues:** en cada sprint escribe en `companero/PLAN-AUTONOMIA.md` qué fase estás haciendo, qué verificaste y qué no. Si algo no se puede probar de verdad, no lo declares terminado.

### Fase 1 (empieza por aquí): persistencia de objetivos
Meta del PDF: reiniciar sin perder progreso. Plan de archivos, de menor a mayor riesgo:

**Crear (código nuevo, cada archivo ≤ 950 líneas):**
- `orchestor/fiber/src/objetivos.rs`: modelo de objetivo, fases, tareas, dependencias, estados y criterios de aceptación.
- `orchestor/fiber/src/diario.rs`: diario de eventos append-only y puntos de control (escritura atómica, igual que la evidencia), con identificador de operación para **idempotencia**.
- `orchestor/fiber/src/reanudar.rs`: reconstruir el estado desde el diario, detectar tareas a medio ejecutar y reanudar o reasignar.
- `orchestor/fiber/tests/reanudacion.rs`: pruebas de «matar el proceso a mitad y reanudar sin duplicar efectos».

**Modificar con cambios mínimos (¡ya superan 950 líneas!):** `orchestor/fiber/src/lib.rs` (exportar módulos), `scheduler.rs` (llamar al diario y reprogramar), `execution_coordinator.rs` (puntos de control antes y después de operaciones importantes), `server.rs` / `backend.rs` / `real_backend.rs` (exponer `/objetivos`). Esos archivos son enormes (`live_runner.rs` 5296, `mission.rs` 3306, `backend.rs` 3074, `real_backend.rs` 2617, `castor.rs` 1870, `contracts.rs` 1829, `safe_git.rs` 1745, `providers.rs` 1605, `server.rs` 1384, `processes.rs` 1367 líneas): **no añadas lógica nueva en ellos**; mete solo llamadas finas a los módulos nuevos. Si hace falta tocarlos mucho, propón dividirlos como tarea aparte.

**Interfaz (Mission Control):**
- Nuevo `orchestor/desktop/ui/src/lib/components/control/Objetivos.svelte` (lista de objetivos, progreso *verificado*, costos, bloqueos y evidencias), montado desde `MissionControl.svelte` con un cambio pequeño.
- `orchestor/desktop/ui/src/lib/api.js` (+ `api.test.js`) y los comandos de Tauri en `orchestor/desktop/src-tauri/src/lib.rs`, `backend.rs`, `real_backend.rs`, con una prueba en `orchestor/desktop/src-tauri/tests/api_parity_tests.rs` para que las dos implementaciones del backend respondan igual.
- `orchestor/desktop/ui/PRODUCT.md` y `DESIGN.md`: respeta lo que dicen («Mission Control conserva sus acciones existentes y sus validaciones»).

**Documentación:** añade una sección a `orchestor/docs/arquitectura.md` y una fase al roadmap en `orchestor/docs/roadmap/`. **No** edites `castor-app/` (la app del FDE) para esto: es otro producto.

## 4. Reglas para esta tarea
- Rama propia (por ejemplo `autonomia-fase1`) creada desde `entrega-companero`. **Sin push ni merge a `main`.**
- Commits en español. Ningún archivo nuevo supera **950 líneas**; no hagas crecer los que ya la superan.
- Cualquier acción irreversible o externa en el diseño (borrar datos reales, desplegar, publicar) debe pedir aprobación: modélalo como política explícita, no como un `if` suelto.
- Pruebas (de `README.md`): `cd orchestor && cargo test --workspace`; `node --test tests/*.test.mjs` y `node --test server/*.test.mjs` (motor legado; usar `node --test`, no `bun test`); `cd desktop/ui && bun test && bun run build`. Aquí sí hace falta Node 22 (solo para el motor legado; la app `castor-app/` no lo usa).
- No inventes capacidades: el propio PDF dice que no certifica que las integraciones estén desarrolladas. Verifica en ejecución real y declara lo que no pudiste verificar.

## 5. Antes de escribir código
1. Lee `orchestor/docs/arquitectura.md`, `orchestor/docs/roadmap/Fiber - motor de orquestacion.md`, `orchestor/fiber/README.md` y los archivos de la sección 2.
2. Escribe un plan de una página en `companero/PLAN-AUTONOMIA.md` (módulos, formato del diario, cómo se prueba la reanudación) y **empieza sin esperar aprobación**: el usuario ya autorizó construir todas las fases.
3. Para la pila del PDF (Temporal, PostgreSQL, Qdrant, LangGraph): usa primero lo local que ya existe; añade una pieza nueva solo si lo local no alcanza, y anótalo en el plan. No uses APIs de pago ni servicios externos.
4. **Sigue pidiendo aprobación** para lo irreversible o externo: borrar datos reales, desplegar, push o merge a `main`, y cualquier gasto fuera del consumo normal de los modelos (por ejemplo, servicios de pago nuevos).
