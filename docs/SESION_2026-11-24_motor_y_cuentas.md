# Sesión 2026-11-24: motor, sandbox, fases y cuentas de Codex

Rama: `logica/roles-modelo` (sin push al momento de escribir esto). Todo lo de abajo está unido en esa rama y verificado con `cargo test` (fiber-rs y src-tauri), `npm run check` y `bun test` (241 pruebas). **Nada se ha probado todavía con una corrida real desde la app.**

## Qué se hizo

### Arreglo del exit 1 del supervisor claude dentro de sandbox-exec (`70b37c7`)
- **Síntoma:** claude, lanzado con el perfil Seatbelt de `prototipo/fiber-rs/src/isolation/macos.rs`, salía con código 1 y el JSON decía «Failed to authenticate: OAuth session expired and could not be refreshed».
- **Causa (reproducida a mano):** el perfil no permitía escribir en `/private/var/folders`. Solo esa subruta basta (exit 0); `~/Library/Keychains` o `~/.claude` por sí solos no.
- **Arreglo:** `agents.rs` añade a la escritura de claude el directorio de usuario derivado de `TMPDIR` (canónico, verificado bajo `/private/var/folders`). Codex y agy no lo reciben. Además `proveedor_real.rs` propaga el campo `result` cuando claude devuelve `is_error=true`, en vez de «exit 1 sin mensaje».
- **Antigravity (`agy`):** el mismo permiso de escritura al directorio de usuario derivado de `TMPDIR` se añade a su solicitud. `ORCHESTOR_AGY_KEYCHAIN_CLI=1` sigue habilitando `/usr/bin/security`; Codex no recibe el permiso de escritura al directorio de usuario.

### Plan por fases ejecutable y auditoría (`codex/trello-rust`, `0766b1b`)
- Comando nuevo `crear_objetivo_por_fases`: toma el plan guardado (`fases_previstas_guardadas`), el prompt, repositorio y HEAD actuales y crea un objetivo pausado con una tarea por fase. La compuerta entre fases sale de la cadena de dependencias y la confirmación de integración. Contrato en `docs/objetivos-contrato.md`; pruebas con ejecutor falso.
- Auditoría (`docs/AUDITORIA_2026-11-24.md`): estados anotados para los hallazgos de Rust; corregidos tres (borrar objetivos con tareas en curso, errores al leer/escribir el historial, errores al guardar resultados).

### UI: selector por rol y actividad en vivo (`gravity/trello-ui`)
- Selector de agente, modelo y esfuerzo por rol (supervisor, implementador, auditor) al crear objetivos.
- Actividad en vivo con `LineaActividad`, `ArchivosCambiados` y `DiffPrompt`, con corte del sondeo tras fallos repetidos. (El motor ya emite `ruta` y diff por archivo, ver más abajo; la UI aún debe usarlos.)

### Varias cuentas de Codex (`codex/cuentas-codex` y `codex/cuentas-ui`)
- Cada cuenta es un `CODEX_HOME` propio en `<data_dir>/cuentas-codex/<id>/`; la «predeterminada» es `~/.codex`. Diseño y preguntas abiertas en `docs/cuentas-codex-idea.md`; contrato implementado en `docs/cuentas-codex.md`.
- Comandos Tauri: `cuentas_codex_listar`, `_crear`, `_iniciar_sesion`, `_estado`, `_elegir`, `_eliminar`, y parámetro opcional `cuenta_codex` al crear un objetivo.
- UI: panel «Cuentas de Codex» en Ajustes · Agentes y selector de cuenta en los dos formularios de creación.
- No probado: el inicio de sesión real (abre una Terminal con `codex login`) ni Windows.

### Actividad por archivo, hallazgos de la auditoría, Grilli, interfaz y CI (unido al final)
- **Motor** (`codex/trello-motor`): la actividad en vivo emite `ruta`, `cuerpo_tipo: "diff"` y los parches por archivo; la denegación de herramienta del auditor es error propio; `sustituciones` limita el despacho; `uso_observado` se llena desde recibos; `git_head` y `actividad_corrida` usan `spawn_blocking`.
- **Plantilla Grilli** (`codex/trello-grilli`): menú, carrito y pedido por WhatsApp para el motor de zips (`prototipo/plantillas/grilli.zip`, `docs/plantilla-grilli.md`). Usa datos de ejemplo; faltan menú e identidad reales.
- **Interfaz y CI** (`codex/trello-auditoria-ui`): el compositor del chat ya no borra antes de validar, mensajes de evidencia neutrales en `FasesResumen` y `DiffTarea`, publicación serializada (`max-parallel: 1`), permisos mínimos y YAML corregido. Cambia `lanzamiento.yml`, `navegador-host.yml`, `seguridad.yml` y `windows.yml` sin haberlos ejecutado; la serialización alarga los lanzamientos.
- Pendientes con propuesta en la auditoría: independencia de credenciales del auditor, Bearer del servidor, cierre de `tauri dev`, triple sondeo, errores tragados, `seguirLanzamientoFiber`, barra de estado con literales, sincronización del contexto del chat, controles por frases exactas y pinning de acciones.

### Limpieza
Worktrees `Castor_UI_logica_async` y `_auto` y sus ramas borrados (ya unidas); servidor estático del puerto 5173 detenido; 5 tarjetas nuevas en «realizado jared» del Trello.

## Verificación pendiente en corrida real
`objetivos-actividad/<run>.jsonl` se escribe según la prueba de integración `objetivo_actividad`, pero no existe aún en `cr.castor.fde`: hay que lanzar un objetivo desde la app para confirmarlo.

## Para el compañero (informar cuando termine lo del Trello)
Esto es lo que tiene que conectar en Svelte; el diseño no se toca desde aquí.
- Actividad en vivo: usar el nuevo campo `ruta` por archivo; reemplazar el diff por `ruta`, limpiar cuando `cuerpo` venga vacío y avanzar `desde` con `total`.
- `detectar_contexto_proyecto`: autocompleta repo, commit base, archivos y pruebas (hoy DesignMode.svelte los pide al chat y falla si la tarea nació de la barra lateral; validación en `chatCastor.ts:155`).
- `fases_previstas_guardadas`, `planificar_fases` y `crear_objetivo_por_fases`, seguidos de las acciones existentes `continuar`, `aprobar_tarea` y `confirmar_integracion`.
- Cuentas de Codex: ya hay panel y selector; solo comprobar que encajan con su navegación.
- Rama por defecto: avisar a Yubran y José antes de cambiarla y de borrar sus ramas remotas.
