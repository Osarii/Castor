# Sesión 2026-11-25: MCP de Castor, puente de UI, rondas de Codex y cuentas multiagente

Resumen de todo lo hecho el 25 de noviembre de 2026. Todo está en `integrado`.
Reglas del usuario que rigieron el trabajo: **nada de Node** (bun sí está permitido),
**ningún archivo pasa de 950 líneas y todo modular**, español neutro, y no subir nada
sin orden.

## 1. Servidor MCP `castor-mcp` (cerrado)

Código en `prototipo/fiber-rs/src/mcp/` (ya dividido en `mod.rs`, `herramientas.rs`,
`ui.rs`, `captura.rs`, `ejecutor_real.rs` y `tests.rs`). Guía de uso: `docs/mcp-castor.md`.

- **Ejecutor inyectable** (`ServidorMcp`): el estado dejó de ser global; permite pruebas con
  ejecutor simulado y doble `objetivo_continuar` unificado.
- **`objetivo_esperar` sin worker**: sondea el estado persistido.
- **Señales SIGTERM/SIGINT** (`libc`): cierran stdio por la ruta normal, cancelan misiones y
  esperan a los hilos. Se corrigió que la lectura interrumpida (`Interrupted`) salía por la ruta
  de error sin cancelar trabajadores.
- **Captura de pantalla por URL**: Chrome headless con `--use-mock-keychain` y
  `--password-store=basic`, que eliminó el aviso de macOS «No se encuentra un llavero…».
  Brave headless no genera imagen en esta Mac.
- **`objetivo_crear`** ahora documenta un manifiesto de ejemplo completo y las raíces permitidas
  de `write_scope`: solo `src/`, `tests/`, `workflows/` y `docs/`.

### Primera misión real con agentes por MCP

Repo desechable con Codex como tester: VERIFIED (auditor PASS, ~10 s de agentes).

- La tarea nace «Pendiente de autorización del operador»: hay que llamar `tarea_aprobar`
  (`confirmado:true`) antes de continuar.
- **Causa del 401** de `claude` en modo real: el sandbox del motor bloquea `/usr/bin/security`
  y `claude` caía a un `~/.claude/.credentials.json` viejo. Solución por corrida autorizada:
  `ORCHESTOR_AGY_KEYCHAIN_CLI=1` en el entorno del MCP (no dejar por defecto).
- Guía del tester: `docs/tester-codex.md`.

## 2. Puente de UI para pruebas

- **En la app** (`prototipo/src-tauri/src/ui_bridge/{mod,js,servidor,tests}.rs`): solo en builds
  debug y con `CASTOR_UI_BRIDGE=1`; escucha en `127.0.0.1` con token aleatorio y publica
  `ui-bridge.json` en la carpeta de datos. Acciones cerradas (sin JS arbitrario): snapshot,
  click, escribir, tecla, esperar y texto.
- **En el MCP**: herramientas `ui_snapshot`, `ui_click`, `ui_escribir`, `ui_tecla`, `ui_esperar` y
  `ui_texto`, con permiso `CASTOR_MCP_PERMITIR_UI=1`.
- **Mejoras tras las pruebas en vivo**: `ui_esperar` sondea desde Rust (el webview de macOS no
  resuelve promesas); referencias robustas con `data-castor-ref`; errores claros que piden un
  nuevo `ui_snapshot`; el cliente MCP muestra el mensaje real del puente (antes «HTTP 400»);
  `ui_tecla` acepta combinaciones (`Meta+k`, `Control+n`, `Shift+Tab`, alias `ESC`, `Cmd`).
- **Bug de los atajos**: el cliente MCP descartaba los modificadores y mandaba solo «k»; la
  prueba lo había dado por bueno. Corregido; el evento se despacha desde el elemento activo y
  burbujea hasta `window`. Verificado en la app: `Meta+k` abre y cierra la paleta, `Escape` la
  cierra, `Control+n` abre «Nueva tarea».
- **Captura de ventana**: en desarrollo el proceso se llama `castor` (`{"tipo":"ventana","app":"castor"}`).
  Intenta traer la ventana al frente (requiere permiso de Accesibilidad).
- Inventario de pantallas y flujos para el tester: `docs/tester-ui-casos.md`.

## 3. Rondas de pruebas con Codex como tester

| Ronda | Resultado |
|---|---|
| 1 | Navegación, estados vacíos, formularios. Hallazgos: atajos sin soporte de modificadores (H1), captura intermitente (H2). |
| 2 | A1 («el proyecto abre la paleta») **no se reproduce**; era confusión. Fallas reales del puente. |
| 3 | Nueva tarea, buscador de la paleta y cambio de tema PASAN; atajos seguían fallando (causa: el cliente MCP). |
| 4 (corridas reales) | `planificar_fases` real PASA (2 fases coherentes); la corrida real escribe `objetivos-actividad/<RUN>.jsonl` con diff por archivo; la fase quedó `BLOCKED (MAX_REPAIRS_EXCEEDED)`. |

Verificación manual posterior: pestaña **Diseño** con la landing de Empanadas OK («La Esquinita»,
protecciones activas). Flujo: tarea → Diseño → «Abrir proyecto» → URL local → «Ir».

## 4. Motor y producto

- **Planificador** (`src-tauri/src/vista_fases.rs`): el prompt ahora exige que cada fase de
  código incluya sus propias pruebas (causa del `BLOCKED`: el plan ponía `src/**` en la fase 1 y
  `tests/**` en la 2, y el auditor exigía la prueba ya en la fase 1). Con test unitario; **sin
  reconfirmar con una corrida real**. Queda por decidir `max_repairs` > 0.
- **UI de reanudación**: botón «Recuperar última entrega / Reanudar fase» y campo «Máximo de fases
  por corrida» conectados al motor (`recuperar_ultima`, `max_fases_por_corrida`).
- **Documentos**: `docs/decisiones_auditoria.md` (5 decisiones con opciones y plan),
  `docs/traspaso_companero_svelte.md` (comandos que debe conectar el compañero).

## 5. Cuentas multiagente (Codex, Claude y Gravity)

Código: `prototipo/fiber-rs/src/cuentas_agente.rs` (módulo común), comandos Tauri
`cuentas_agente_*` (los `cuentas_codex_*` se conservan), paneles en Ajustes y selectores por
proveedor al crear objetivos. Guía: `docs/cuentas-agentes.md`; informe del agente:
`docs/informe_logica_cuentas-multiagente.md`.

- Las dos cuentas de Codex del usuario (Predeterminada y Prueba) tienen sesión y son distintas.
- Varias cuentas pueden repartirse el mismo proyecto **por turnos**: el motor ejecuta una misión a
  la vez (candado por proyecto y límite global 1 en `objetivos/despacho.rs`). El selector de cuenta
  es por objetivo/tarea, no por fase dentro de un plan.
- **Límites**: Claude usa `CLAUDE_CONFIG_DIR`, pero el llavero de macOS puede seguir compartido;
  Gravity no tiene variable de aislamiento documentada (aislamiento parcial). Sin probar con login
  real ni agentes reales.
- Ese commit quitó `cuenta_codex` del comando `crear_objetivo_por_fases` (cambio de interfaz).

## 6. Repositorio y tablero

- GitHub: solo queda la rama `integrado`. Se borraron `feat/brave-protecciones-castor`,
  `logica/pulido-fases-mcp`, `logica/roles-modelo` y `docs/integraciones-seguridad-proyecto`, con
  etiquetas de respaldo `respaldo-20261125/*`. Las ~150 ramas locales viejas no se tocaron.
- Trello (solo listas «jared»): «realizado» 46 tarjetas; «proceso» 3 (segunda cuenta en Windows,
  decisiones de la auditoría, informar al compañero); «errores» 3.

## 7. Lecciones

- La **pantalla bloqueada congela el webview** y la captura: probar con la sesión desbloqueada y
  `caffeinate -d`. Las fallas de `ui_*` de esas rondas no eran bugs.
- **No mezclar ramas mientras corre `cargo tauri dev`**: recompila y reinicia la app en plena prueba.
- Los procesos Chrome headless de Diseño quedan huérfanos al matar la app (pendiente menor).
- Un `vite` aparece como proceso `node` aunque se lance con `bun --bun`.

## 8. Pendientes

- Confirmar con una corrida real que el arreglo del planificador evita el `BLOCKED`; decidir `max_repairs`.
- Probar con login real las cuentas de Claude y Gravity, y resolver el aislamiento del llavero.
- Segunda cuenta de Codex en Windows; enviar la guía al compañero.
- `mission_orchestration.rs` quedó en 599 líneas (pruebas en su propio módulo). Sigue pasando de 950 `prototipo/fiber-rs/tests/objetivos_persistentes.rs` (1373 líneas, archivo de pruebas).
- CI de GitHub: los jobs ni arrancan («recent account payments have failed or your spending limit needs to be increased»): es facturación de la cuenta, no código. Además los workflows seguían desactivados a mano (solo «CRM Rust and Svelte» activo); runner de macOS a veces no se asigna.
- Paralelismo real de cuentas en fases independientes del mismo proyecto (hoy solo por turnos).

## 9. Ronda final: corrida real VERIFIED desde la app (tarde)

Tras las rondas 5 y 6 se resolvieron en cadena varias causas y la corrida real de la app terminó
**VERIFIED (AUDITOR_PASS)** con Claude como supervisor y auditor y Codex como implementador:

1. **Claude 401 en el sandbox**: el sandbox del motor bloquea `/usr/bin/security`. Ahora hay un ajuste
   persistente «Permitir que Claude use el llavero de macOS» (Ajustes > Agentes, apagado por defecto) y
   un error accionable `CLAUDE_AUTH_FAILED` en vez de «terminó con código 1».
2. **Regresión propia** (cuentas multiagente): se fijaba `CLAUDE_CONFIG_DIR=~/.claude` en la cuenta
   predeterminada y `claude` buscaba otra entrada del llavero, perdiendo la sesión. Ahora solo se fija
   para cuentas con carpeta propia (`entorno_claude` en `agents.rs`, con prueba de regresión).
3. **Alcance por defecto** de «Nueva tarea»: incluye `tests/**`.
4. **Comando de pruebas**: se detecta el real (bun, pytest/unittest, cargo, make, go); ya no se usa un
   comando de relleno que no ejecutaba nada (`passed=0`). Si no se detecta, la UI avisa y deja editarlo.
5. **Diff del auditor** incluye archivos nuevos sin seguimiento dentro del alcance, sin tocar el índice
   git del usuario.
6. **Auditor**: REPAIR/BLOCK solo para corrección, seguridad, alcance o pruebas; hallazgos de estilo con
   severidad `low` no cambian el veredicto (REPAIR solo con `low` se normaliza a PASS).
7. **Diseño**: detecta el `index.html` (raíz, public, src, dist, build, www), avisa ante un listado de
   directorios y el inspector ya no rechaza contenedores decorativos.

Lección: `cargo tauri dev` solo vigila `src-tauri`; los cambios en `fiber-rs` exigen reiniciar la app.
También: el título de una tarea admite como máximo 200 caracteres.

### CI propio (runner en el PC)
Runner self-hosted `pc-osari-windows` (etiquetas `pc-osari`, `windows-pc`) instalado por SSH/Tailscale en
`C:\actions-runner`, con tarea programada `GitHubRunnerCastor` al iniciar sesión. Workflow manual
`.github/workflows/verificar-pc.yml`. Encontró un bug real (`CASTOR_MCP_REPOS_PERMITIDOS` con `:` rompía
rutas `C:\`); ahora usa el separador del sistema. Todos los demás workflows siguen desactivados
(facturación de GitHub fallida): la causa del CI rojo era el cobro, no el código.

### Agentes de Codex: partir pruebas y cuentas por fase
- **partir-tests**: `tests/objetivos_persistentes.rs` (1373 líneas) quedó en `tests/objetivos_persistentes/`
  (`main`, `ayuda`, `creacion_validacion`, `ciclo_aprobacion`, `recuperacion`, `integracion`); las 30 pruebas
  son las mismas, sin cambiar aserciones. Ningún archivo pasa de 950 líneas.
- **paralelo-cuentas**: política `concurrencia_maxima_fases` (1..4, por defecto 1) y límite local en
  `concurrencia_fases.json`; campo `cuenta` por tarea/fase aplicado al proveedor implementador; módulo
  `fase_concurrencia.rs` (dependencias transitivas y solape de alcances); controles en Ajustes, selector de
  cuenta en la tarea guiada e indicador en el resumen de fases.
- **Límite importante**: valores > 1 se aceptan y guardan pero **todavía no ejecutan fases a la vez**. El
  despacho conserva la reserva exclusiva por proyecto; faltan worktrees/ramas por fase, scheduler e
  integración serializada. Con 1 (valor por defecto) el comportamiento es el de antes. `repartir_cuentas`
  queda guardado sin rotación real.
- Unión: al fusionar, los campos nuevos (`cuenta`, `concurrencia_maxima_fases`, `repartir_cuentas`) se
  aplicaron a mano en los módulos de pruebas partidos y se quitaron imports sin usar (clippy `-D warnings`).
- Verificación local: clippy limpio, fiber-rs todo verde, src-tauri 47, bun test 258, check 0/0, líneas OK.
  No se corrió `verificar-pc.yml` (Windows).

### Segunda ronda: concurrencia real y reparto de cuentas
- **Concurrencia real** (`docs/informe_concurrencia_real.md`): rama `castor/fase/<run_id>` + worktree por fase,
  scheduler (`autonomia/concurrente.rs`), integración serializada con cerrojo y manejo de conflictos, cancelación
  por fase y reconciliación al iniciar. **Se activa** con `concurrencia_maxima_fases` 2..4 en el objetivo, límite
  global local >1 (`concurrencia_fases.json`) y modo semiautónomo/autónomo controlado. Con límite efectivo 1 se
  usa el código de siempre. Límites: agentes reales sin probar (solo ejecutores falsos con repos Git reales);
  la UI aún no tiene botón de integrar/cancelar por fase (las acciones `confirmar_integracion` y `cancelar_fase`
  existen); el lote termina y se vuelve a pulsar continuar.
- **Cuentas por fase** (`docs/informe_cuentas_por_fase.md`): selector por fila del editor de plan y reparto
  round-robin determinista (`reparto_cuentas.rs`); la cuenta explícita siempre gana. Falta el botón de la UI que
  cree el objetivo por fases con estos datos.
- Windows: `verificar-pc.yml` falló por una prueba con `/tmp` fijo; corregida (usa `temp_dir`) y en verde.

### Tercera ronda (agentes de Codex)
- UI: botones de integrar y cancelar por fase; botón «Crear objetivo con estas fases» con cuentas, reparto y
  concurrencia. Sin probar en la app abierta.
- Prueba con agentes reales (`prototipo/fiber-rs/examples/fases_concurrentes_reales.rs`, Codex `gpt-6-sol` medium,
  auditor Claude): **incompleta**.
  1. Bug encontrado y corregido: un ejecutor reutilizado ignoraba el `repo` del manifiesto de la fase y los agentes
     escribían en el checkout principal (violación de alcance cruzada). La app y el MCP crean un ejecutor por
     manifiesto, así que no les afectaba.
  2. Tras el arreglo el auditor termina con `AUDITOR_EXIT_NONZERO` sin mensaje. Causa probable (sin confirmar): el
     acceso de Claude al llavero está desactivado. Para repetir, activarlo en la app o usar `CASTOR_CLAUDE_KEYCHAIN=1`
     (decisión del usuario) y correr `cargo run --example fases_concurrentes_reales`.
  Integración, conflicto y cancelación con agentes reales siguen sin probar.

### Prueba con agentes reales: completa
Con `CASTOR_CLAUDE_KEYCHAIN=1` (autorizado por el usuario, solo para la ejecución; el ajuste de la app no se tocó)
pasaron las cuatro comprobaciones: dos fases simultáneas en dos worktrees, dos integraciones simultáneas
serializadas (2 merges), conflicto detectado y cancelación de una fase real. Reemplaza el «incompleta» anterior.
Observación: con `test_command: "true"` el auditor Claude devolvió `REPAIR` de forma intermitente sobre un diff
correcto (y la tarea queda bloqueada porque los objetivos exigen `max_repairs: 0`); con una comprobación que
imprime salida pasó. Fue una sola corrida verde y la evidencia no guarda los hallazgos del auditor: conviene
guardarlos para poder diagnosticarlo.

```sh
cd prototipo/fiber-rs && CASTOR_CLAUDE_KEYCHAIN=1 cargo run --example fases_concurrentes_reales
```

### Auditor inestable: causa y arreglo
Con la evidencia ampliada se reprodujo al primer intento (`test_command: "true"`): el auditor devolvió `REPAIR`
(`medium`: «No hay pruebas: passed=0 y failed=0») sobre un diff correcto; en la otra fase marcó lo mismo como
`low` y pasó. **Causa:** el prompt no incluía el objetivo, mostraba `passed=0, failed=0` cuando no había conteo
y decía sin matices que las pruebas ausentes justifican `REPAIR`.

- La evidencia guarda `extra.audit_findings`, `audit_raw_verdict` y `audit_response_excerpt` (saneados y
  acotados); el motivo de bloqueo muestra los hallazgos (`proveedor_real/dictamen.rs`).
- El auditor recibe el objetivo, ve «conteo no disponible» / «(sin salida)», y `REPAIR`/`BLOCK` exigen un
  defecto concreto `medium` o `high`. `BLOCK`, `REPAIR` sin hallazgos y pruebas fallidas siguen bloqueando.
- Validación: el ejemplo real pasó completo 3 de 3 veces con `test_command: "true"`.

Riesgos: el auditor sigue siendo un modelo (3 corridas no garantizan que no vuelva a pasar; ahora quedan los
hallazgos para verlo). El saneado de secretos es por patrones y no es exhaustivo. El objetivo (hasta 8000
caracteres) entra en el prompt del auditor como dato delimitado.
