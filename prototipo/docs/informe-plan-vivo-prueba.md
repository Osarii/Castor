# Informe: Plan vivo visible y probado

## Resumen

1. Se implementó la vista demo de solo debug (`QUIMERA_PLAN_VIVO_DEMO=1`) en `src-tauri/src/plan_vivo_demo.rs` y `src/lib/modulos/hoy/planVivoDemoModelo.ts`, estrictamente aislada tras `#[cfg(debug_assertions)]` en Rust y `__QUIMERA_DEBUG__` en Svelte/Vite (verificado con pruebas unitarias y comprobación de que el bundle de producción `dist/` no contiene ningún rastro del código demo).
2. `avance_fases_en_curso` en modo demo devuelve la fase «La última vigilia · Fase 7 · Modo historia» con 4 pasos (2 hechos con evidencia, 1 en curso con últimos eventos y reintento, 1 pendiente), 1 supuesto y resumen «Ahora» que avanza automáticamente cada 5 segundos; `preguntar_fase_en_curso` responde sin llamar a ningún proveedor y `actividad_corrida` entrega una traza técnica de ejemplo.
3. Se agregaron pruebas punta a punta sin agentes en Rust (`fiber-rs/src/avance_fase_e2e_tests.rs`) y en el modelo de Hoy (`planVivoHoyModelo.test.ts`), cubriendo lectura inicial de `.quimera/avance.json` + traza, actualización a mitad de corrida, desaparición del archivo, JSON roto (vuelta limpia a «sin reporte») y garantía de que `.quimera/avance.json` jamás entra al commit de la fase ni a la evidencia del auditor (`SnapshotAuditoria`).
4. Se levantó una instancia aislada en modo de prueba (`CASTOR_PRUEBA_UI=1`, copia nueva en scratch y `CARGO_TARGET_DIR` propio, sin tocar la Quimera principal) y se recorrió toda la tarjeta por el puente de UI (`CASTOR_UI_BRIDGE=1`): avance automático `2 / 4` → `3 / 4`, supuesto con «Revisar», línea de tiempo técnica (`TrazaAgente`), pregunta enviada en `CajaPreguntaIA` con respuesta renderizada en `MensajeHilo` y compactar/expandir.
5. A partir de la inspección contra las reglas de Hoy simple se corrigieron tres detalles con cambios mínimos: eliminar la repetición `Fase 7 de 7` debajo del título `Fase 7 · Modo historia`, calcular `necesitanCount` sobre `proyectosBento` para no contar proyectos ya visibles en `TarjetaPlanVivo` y unificar el voseo costarricense («Podés») en el mensaje de cancelación.

## Conteos de pruebas frente a la base

| Suite | Línea base | Fase A | Fase B | Fase C (Final) | Delta vs base |
| --- | ---: | ---: | ---: | ---: | ---: |
| `bun test` | 1225 pass · 12 fail | 1228 pass · 12 fail | 1229 pass · 12 fail | **1229 pass** · 12 fail | **+4 pass** |
| `svelte-check` | 0 errores · 0 avisos | 0 errores · 0 avisos | 0 errores · 0 avisos | **0 errores · 0 avisos** | = |
| `bun scripts/lineas.ts` (>950 líneas) | 3 preexistentes | 3 preexistentes | 3 preexistentes | **3 preexistentes** (0 nuevos) | = |
| `fiber-rs` (`cargo test --offline --lib`) | 761 pass · 0 fail · 16 ign | 761 pass · 0 fail · 16 ign | 763 pass · 0 fail · 16 ign | **763 pass** · 0 fail · 16 ign | **+2 pass** |
| `src-tauri` (`cargo test --offline --lib`) | 265 pass · 1 fail · 2 ign | 269 pass · 1 fail · 2 ign | 269 pass · 1 fail · 2 ign | **269 pass** · 1 fail · 2 ign | **+4 pass** |
| `bun run build` (Vite release) | — | OK (sin demo en `dist/`) | OK | **OK (sin demo en `dist/`)** | verificado |

### Fallos preexistentes reportados (no tocados)

- **`bun test` (12 fail):** `patronColor.test.ts` (2), `glass.test.ts` (2), `paleta.test.ts` (7), `rankings.test.ts` (1, formato de hora `3:14 a. m. UTC`).
- **`bun run check` / `bun scripts/lineas.ts` (3 archivos >950 líneas en `fiber-rs`):** `fiber-rs/src/arranque_proyecto.rs` (961), `fiber-rs/src/proveedor_real.rs` (960), `fiber-rs/src/mission_orchestration.rs` (952). Ningún archivo nuevo o editado supera las 950 líneas.
- **`src-tauri` (1 fail):** `coordinador_alcance::tests::no_propone_node_ni_comandos_vacios`.

## Archivos tocados

### Fase A — Vista de prueba del plan vivo en debug (`aaa8b8b6`)
- `prototipo/src-tauri/src/plan_vivo_demo.rs` (nuevo, compilado solo bajo `#[cfg(debug_assertions)]`)
- `prototipo/src-tauri/src/plan_vivo.rs`
- `prototipo/src-tauri/src/vista_fases.rs`
- `prototipo/src-tauri/src/lib.rs`
- `prototipo/src/lib/modulos/hoy/planVivoDemoModelo.ts` (nuevo)
- `prototipo/src/lib/modulos/hoy/planVivoDemoModelo.test.ts` (nuevo)
- `prototipo/src/lib/modulos/hoy/avancesHoy.svelte.ts`
- `prototipo/src/lib/modulos/hoy/Hoy.svelte`
- `prototipo/src/lib/modulos/hoy/TarjetaPlanVivo.svelte`
- `prototipo/docs/tester-codex.md`

### Fase B — Punta a punta sin agentes (`e8520594`)
- `prototipo/fiber-rs/src/avance_fase_e2e_tests.rs` (nuevo)
- `prototipo/fiber-rs/src/lib.rs`
- `prototipo/src/lib/modulos/hoy/planVivoHoyModelo.ts`
- `prototipo/src/lib/modulos/hoy/planVivoHoyModelo.test.ts`
- `prototipo/src/lib/modulos/hoy/TarjetaPlanVivo.svelte`

### Fase C — Revisión contra Hoy simple e informe
- `prototipo/src/lib/modulos/hoy/TarjetaPlanVivo.svelte`
- `prototipo/src/lib/modulos/hoy/Hoy.svelte`
- `prototipo/src/lib/modulos/hoy/hoySimpleModelo.test.ts`
- `prototipo/docs/informe-plan-vivo-prueba.md` (nuevo)

## Cómo abrir la vista demo

Desde `prototipo/` (con datos de prueba aislados y binario debug, como documenta `docs/tester-codex.md`):

```sh
datos="/ruta/a/carpeta-nueva-de-prueba"
bun scripts/preparar-datos-prueba.ts "$datos"

export CARGO_TARGET_DIR="$PWD/src-tauri/target/prueba-ui"
bun --bun tauri build --debug --no-bundle -- --features tauri/custom-protocol

CASTOR_PRUEBA_UI=1 CASTOR_DATA_DIR="$datos" CASTOR_UI_BRIDGE=1 \
  CASTOR_PRUEBA_PUERTO=0 QUIMERA_PLAN_VIVO_DEMO=1 \
  "$CARGO_TARGET_DIR/debug/quimera"
```

En desarrollo local también funciona con `QUIMERA_PLAN_VIVO_DEMO=1 bun --bun tauri dev`.

## Qué se vio por el puente de UI (`CASTOR_UI_BRIDGE=1`)

- **Encabezado y tarjeta inicial (etapa `2 / 4`):**
  - Encabezado: `Buenas tardes`, `Miércoles, 16 de diciembre`, `Codex construye La última vigilia · fase 7`.
  - Sección Proyectos: `Proyectos 8 · 4 necesitan de vos`, con `TarjetaPlanVivo` quieta (sin border glow) y el resto de los proyectos debajo (`cenit`, `radar-wifi`, `tutor-ingles`, `erp-crm`, `Quimera Play`, `Metete en el cuadro`, `Prueba`), sin duplicación con el proyecto activo.
  - Contenido de la tarjeta tras el ajuste de Fase C: `2 / 4`, `La última vigilia · Fase 7 · Modo historia`, `Ir a la fase`, `Codex construye · Claude revisa al final · 0:51 · 7 de 7`, bloque `Ahora` (`Conectar el mapa narrativo con las decisiones del jugador. Las últimas 8 pruebas pasaron.`), 4 pasos (`captura`, `6 pruebas`, paso en curso con últimos eventos y paso 4 pendiente), `1 supuesto tomado por el agente` con botón `Revisar` y `2 arranques · 1 reintento`.
- **Transición automática (`2 / 4` → `3 / 4`):** `accion: "esperar"` con `"3 / 4"` devolvió `{ encontrado: true, ok: true }`; el paso 3 pasó a hecho con evidencia `8 pruebas` y el paso 4 pasó a en curso con `Editó src/historia/transiciones.ts` y `Tomó una captura de pantalla`.
- **Supuesto con «Revisar»:** al hacer clic en `Revisar` (`e31`), el botón cambió a `Ocultar` y mostró el listado con `Dejé 5 capítulos base con guardado automático al cambiar de escena porque el plan no fijó el total.`.
- **Enlace «Ver línea de tiempo técnica»:** al hacer clic (`e32`), cambió a `Ocultar línea de tiempo técnica` y desplegó `TrazaAgente` con `Actividad de la fase · 6 llamadas · 3 comandos · 6 ediciones · 1 fallo · En vivo` y los 6 pasos con sus duraciones (`420 ms`, `1.15 s`, `380 ms`, `Falló 890 ms`, `940 ms`, `310 ms`).
- **Caja para preguntar y respuesta:** al escribir `¿Por qué dejaste 5 capítulos?` en `textbox` (`e33`) se habilitó `Enviar pregunta sobre la fase` (`e36`); al enviarla apareció el mensaje del usuario y debajo la respuesta del asistente sin invocar proveedores externos: `En Modo historia, el agente dejó 5 capítulos base con guardado automático al cambiar de escena porque el plan no indicaba una cantidad exacta. Ahora lleva 3 de 4 pasos listos y sigue en «Ajustar transiciones finales y verificar accesibilidad».`.
- **Compactar y expandir:** clic en `Compactar tarjeta de fase` (`e30`) ocultó los pasos y la caja de pregunta (`Expandir tarjeta de fase`), y volver a hacer clic restauró la vista expandida.
- La instancia de prueba se cerró al finalizar y se comprobó que no quedó ningún proceso de prueba abierto.

## Qué no se pudo probar y por qué

- **Inspección visual píxel a píxel en pantalla (WebKit):** el puente de UI (`CASTOR_UI_BRIDGE=1`) inspecciona el árbol accesible, referencias y texto renderizado, pero no captura píxeles ni mide cuadros por segundo; el render visual exacto de `<Orbe>`, `anilloProgreso`, `entrarFilas`, `brilloLinea` y el modo de movimiento reducido conviene confirmarlo abriendo la ventana demo en pantalla.
- **Dictado con micrófono real dentro de `CajaPreguntaIA`:** requiere hardware de audio interactivo y modelo de voz local descargado; se verificó la presencia y habilitación del botón `Dictar con el micrófono` (`e35`) en la tarjeta.
- **Consulta en vivo contra el CLI de Claude Code sin modo demo:** con `CASTOR_PRUEBA_UI=1` las invocaciones reales a agentes y cuotas permanecen bloqueadas por diseño (`Consulta de cuota desactivada en el modo de prueba de interfaz`); el flujo de `preguntar_fase_en_curso` en producción sigue cubierto por las pruebas unitarias de armado de contexto y validación de salida en `fiber-rs` y `src-tauri`.
- **Pruebas ignoradas por entorno/sandbox en `fiber-rs` (16) y `src-tauri` (2):** requieren Seatbelt no anidado, red o almacén real y se mantuvieron sin cambios.
