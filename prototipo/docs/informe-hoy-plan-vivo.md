# Informe: Hoy con plan vivo

## Resumen

1. Se incorporó en `fiber-rs` y `src-tauri` el seguimiento vivo de cada fase en curso contra los `pasos` de su plan mediante `.quimera/avance.json` (fuera de lo que se integra y tolerante a ausencia o JSON roto), junto con los supuestos del agente y evidencia de pruebas y capturas.
2. Se implementó un resumen determinista «Ahora» en lenguaje llano (`ahora_fase.rs`) que combina el paso actual con los últimos eventos de la traza, agrupa repeticiones («18 arranques · 4 esperas de cuota») y filtra comandos y códigos internos sin invocar modelos.
3. Se agregó el comando de solo lectura `preguntar_fase_en_curso` y el armado seguro de contexto (`pregunta_fase.rs`, acotado a 8 KiB, sin secretos ni rutas de llavero) para consultar al proveedor elegido en Conversar sin detener ni tocar al agente constructor.
4. Se rediseñó `Hoy.svelte` alrededor de **qué pasa ahora**, **qué necesita de vos** y **cómo fue el día**, con `<Orbe>`, `brilloLinea` en el motor de movimiento, tres cifras con `contar`, tarjetas `TarjetaPlanVivo` con `<HazBorde>`, `anilloProgreso`, supuestos, enlace a `TrazaAgente` y caja compartida `CajaPreguntaIA`.
5. Todas las fases quedaron implementadas y verificadas de forma aditiva en la rama `gravity/hoy-plan-vivo` (sin push, sin nuevas dependencias JS, sin tocar `TrazaAgente.svelte` ni contratos existentes).

## Conteos de pruebas antes y después

| Suite | Línea base | Fase A | Fase B | Fase C | Fase D (Final) | Delta vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `bun test` | 1207 pass · 12 fail | 1207 pass · 12 fail | 1207 pass · 12 fail | 1207 pass · 12 fail | **1215 pass** · 12 fail | **+8 pass** |
| `svelte-check` | 0 errores · 0 avisos | 0 errores · 0 avisos | 0 errores · 0 avisos | 0 errores · 0 avisos | **0 errores · 0 avisos** | = |
| `bun scripts/lineas.ts` (>950 líneas) | 3 preexistentes | 3 preexistentes | 3 preexistentes | 3 preexistentes | **3 preexistentes** (0 nuevos) | = |
| `fiber-rs` (`--lib`) | 735 pass · 0 fail · 16 ign | 744 pass · 0 fail · 16 ign | 750 pass · 0 fail · 16 ign | 754 pass · 0 fail · 16 ign | **754 pass** · 0 fail · 16 ign | **+19 pass** |
| `fiber-rs` (bins + integración) | 83 pass · 3 fail | 83 pass · 3 fail | 83 pass · 3 fail | 83 pass · 3 fail | **83 pass** · 3 fail | = |
| `src-tauri` (`cargo test --offline`) | 260 pass · 1 fail · 2 ign | 261 pass · 1 fail · 2 ign | 261 pass · 1 fail · 2 ign | 262 pass · 1 fail · 2 ign | **262 pass** · 1 fail · 2 ign | **+2 pass** |
| `bun run build` (Vite) | — | — | — | — | **OK (2,47 s)** | verificado |

### Fallos preexistentes observados (no tocados)

- **`bun test` (12 fail):** `patronColor.test.ts` (2 — al rediseñar `Hoy.svelte` se eliminó su literal `rgba`/`#ffffff`, quedando solo `CargadorTetris.svelte` y `BotonBrillo.svelte`, más la tabla de tokens de superficies), `glass.test.ts` (2), `paleta.test.ts` (7), `rankings.test.ts` (1, formato de hora con `a. m.`).
- **`bun scripts/lineas.ts` (3 archivos):** `fiber-rs/src/arranque_proyecto.rs` (961), `fiber-rs/src/proveedor_real.rs` (960, sin líneas agregadas), `fiber-rs/src/mission_orchestration.rs` (952).
- **`fiber-rs` integración (3 fail):** `chat_flujo::la_segunda_fase_espera_verificacion_y_base_integrada`, `objetivos_persistentes::creacion_validacion::fases_exigen_aprobacion_y_base_entre_misiones`, `simulacion_runs::tabla_de_simulacion_de_runs` (`diff_enorme_pass`).
- **`src-tauri` (1 fail):** `coordinador_alcance::tests::no_propone_node_ni_comandos_vacios`.

## Archivos tocados

### Fase A — Avance de la fase (`22bb8a0a`)
- `prototipo/fiber-rs/src/avance_fase.rs` (nuevo)
- `prototipo/fiber-rs/src/lib.rs`
- `prototipo/fiber-rs/src/proveedor_real.rs`
- `prototipo/src-tauri/src/plan_vivo.rs` (nuevo)
- `prototipo/src-tauri/src/lib.rs`

### Fase B — «Ahora» en lenguaje llano (`f695e249`)
- `prototipo/fiber-rs/src/ahora_fase.rs` (nuevo)
- `prototipo/fiber-rs/src/avance_fase.rs`
- `prototipo/fiber-rs/src/lib.rs`

### Fase C — Preguntar sin frenar (`aa92371d`)
- `prototipo/fiber-rs/src/pregunta_fase.rs` (nuevo)
- `prototipo/fiber-rs/src/lib.rs`
- `prototipo/src-tauri/src/asistente.rs`
- `prototipo/src-tauri/src/asistente/cli.rs`
- `prototipo/src-tauri/src/plan_vivo.rs`
- `prototipo/src-tauri/src/lib.rs`

### Fase D — Rediseño de Hoy (`da0e936f`)
- `prototipo/docs/catalogo-movimiento.md`
- `prototipo/src/lib/ui/movimiento/brilloLineaModelo.ts` (nuevo)
- `prototipo/src/lib/ui/movimiento/brilloLinea.test.ts` (nuevo)
- `prototipo/src/lib/ui/movimiento/detalles.ts`
- `prototipo/src/lib/ui/movimiento/index.ts`
- `prototipo/src/lib/modulos/asistente/compositor/CajaPreguntaIA.svelte` (nuevo)
- `prototipo/src/lib/modulos/asistente/compositor/CompositorConversar.svelte`
- `prototipo/src/lib/modulos/asistente/compositor/proveedorConversar.svelte.ts` (nuevo)
- `prototipo/src/lib/servicios/planVivo.ts` (nuevo)
- `prototipo/src/lib/modulos/hoy/avancesHoy.svelte.ts` (nuevo)
- `prototipo/src/lib/modulos/hoy/planVivoHoyModelo.ts` (nuevo)
- `prototipo/src/lib/modulos/hoy/planVivoHoyModelo.test.ts` (nuevo)
- `prototipo/src/lib/modulos/hoy/TarjetaPlanVivo.svelte` (nuevo)
- `prototipo/src/lib/modulos/hoy/Hoy.svelte`

## Qué no se pudo probar y por qué

- **Ejecución interactiva en WebView de Quimera Escritorio (macOS):** en este entorno de terminal sin ventana interactiva no se lanzó la app Tauri completa para inspeccionar visualmente `<Orbe>`, `<HazBorde>`, `brilloLinea`, la transición compacta/abierta ni el modo de movimiento reducido en WebKit real.
- **Consulta en vivo contra el CLI de Claude Code desde `preguntar_fase_en_curso`:** el comando requiere ventana principal enfocada y una sesión activa del proveedor de Conversar; se verificó mediante pruebas unitarias el armado del contexto en solo lectura, los límites de tamaño, la redacción de secretos/llavero, el esquema JSON estricto y el validador de salida estructurada.
- **Dictado con micrófono real en la tarjeta de Hoy:** requiere hardware de audio y modelo de voz local descargado; se reutilizó intacto `CajaDictado.svelte` a través de `CajaPreguntaIA.svelte` sin alterar su flujo de captura ni transcripción.
- **Pruebas ignoradas por sandbox/entorno en `fiber-rs` (16) y `src-tauri` (2):** requieren Seatbelt no anidado, red o almacén local real y quedaron intactas en su estado original.
