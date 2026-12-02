# p60 · Línea base de Fase 0

Comprobado el 30 de noviembre de 2026 en esta Mac: macOS 14.3.1 (23D60), x86_64, Bun 1.4.4, Cargo 1.99.1. Se conservó `CARGO_TARGET_DIR`; todos los comandos Cargo usaron `--offline`.

Se leyó el plan completo. El árbol inicial solo tenía `docs/plan-equipo.md` sin seguimiento; no había implementación parcial de Fase 0. No se implementaron A1–A8, B1–B8 ni L1–L5.

| Comprobación | Antes de editar | Resultado de cierre |
| --- | --- | --- |
| Dependencias y lockfile | No se instaló nada | `bun install --frozen-lockfile --offline --ignore-scripts --dry-run`: correcto, sin instalar ni descargar |
| `bun test src` | 605 correctas, 0 fallos | 606 correctas, 0 fallos |
| `bun run check` | 0 errores, 0 avisos | 0 errores, 0 avisos; ningún archivo sobre 950 líneas |
| `bun run build` | No ejecutado antes de editar | Correcto |
| `cargo test --offline --manifest-path fiber-rs/Cargo.toml` | 283 correctas, 13 fallos, 2 ignoradas | 294 correctas, los mismos 13 fallos, 2 ignoradas |
| `cargo test --offline --manifest-path src-tauri/Cargo.toml` | 102 correctas, 2 fallos | 102 correctas, los mismos 2 fallos |
| `cargo test --offline --manifest-path prototipo/fiber-rs/Cargo.toml --test fases_concurrentes` (desde raíz) | No ejecutado antes de editar | 19 correctas, incluidas las integraciones |
| `bun test scripts/verificar.test.ts` (desde raíz) | Archivo nuevo | Correcto; prueba éxito, fallo, los seis pasos y modo sin instalación |
| `git diff --check` | Árbol sin cambios de código | Correcto |

`scripts/verificar.sh` ejecuta los seis pasos, continúa para informar todos los fallos y devuelve código 1 si alguno falla. En esta Mac devuelve 1 por las dos suites Rust. El paso de instalación de la sección 6 se ejecuta deliberadamente como comprobación seca, por la prohibición expresa de instalar o descargar. No equivale a certificar una instalación desde cero.

La primera pasada detectó una expectativa antigua del listado de herramientas del escritorio; se actualizó a los siete paneles y se volvió a ejecutar `bun test src` en verde. No quedó como fallo de línea base.

## Fallos que ya existían

Todos se reprodujeron antes de editar. Este entorno restringido devuelve `Operation not permitted` al abrir listeners locales o aplicar `sandbox-exec`. No se omitieron ni silenciaron en el script.

En Fiber:

- `api::tests::flujo_completo_api_bootstrap_sesion_proyecto_mision_y_sse`: `API_BIND_FAILED` en `127.0.0.1:0`. Se repitió por separado como exige el plan; vuelve a fallar por el mismo permiso, no por una fluctuación de la API.
- `isolation::macos::tests::cancelar_mata_proceso_sleep_rapido_sin_esperar`.
- `isolation::macos::tests::ejecuta_comando_benigno_bajo_sandbox_exec`.
- `isolation::macos::tests::entorno_no_hereda_secretos`.
- `isolation::macos::tests::limita_salida_total`.
- `isolation::macos::tests::streaming_emite_lineas_antes_del_fin_y_conserva_stdout`.
- `isolation::macos::tests::timeout_mata_grupo_sin_huerfanos`.
- `isolation::macos::tests::stdin_abierto_del_padre_no_bloquea_al_agente`.
- `isolation::privado::tests::sandbox_real_bloquea_lectura_escritura_y_enlaces_privados`.
- `isolation::privado::tests::sandbox_real_herramienta_sin_sesiones_y_con_cargo_de_solo_lectura`.
- `mcp::tests::herramientas_ui_envian_acciones_y_validan_permiso_y_puente`: listener local prohibido.
- `preparacion::tests::sandbox_real_confina_escritura_y_niega_red`: `sandbox-exec` termina con código 71.
- `proveedor_real::tests::veredicto_se_deriva_de_la_salida_real_del_auditor_y_falla_cerrado_si_es_invalida`: la sonda de aislamiento no puede abrir su listener (`TEST_SANDBOX_CANARY_FAILED`).

Los fallos de aislamiento macOS anteriores derivan de `sandbox-exec: sandbox_apply: Operation not permitted`; también alteran las salidas y los estados que esperan las pruebas de timeout, cancelación y streaming.

En Tauri:

- `auth_github::tests::cancelacion_y_plazo_liberan_listener`.
- `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`.

Ambas fallan al abrir un listener local. No se inició sesión ni se contactaron servicios reales.

Cargo conserva tres avisos previos: dos imports sin usar en `experiment_replay.rs` y `entorno_base_windows` sin uso en esta plataforma. No se modificaron esas responsabilidades.

## Evidencia nueva y puntos de edición

Diez pruebas de `contratos/tests.rs` verifican ejemplos JSON, veredicto, límites UTF-8, todos los fallos del trait, redacción de secretos, rutas, enlaces, protección, lectura estricta del commit base y exclusión de `.quimera/` de alcance/diff/commit. La prueba `proveedor_real::tests::salida::fase0_vacia_conserva_prompt_y_resultado_y_no_entrega_aportes_al_auditor` conserva el prompt exacto y resultados del implementador/pruebas/auditor. El registro vacío conserva también el resultado completo de la misión sin crear archivos. Las pruebas usan repositorios temporales; no se hicieron operaciones Git de escritura en este repositorio de trabajo.

| Área | Acciones | Panel | Enganches y MCP |
| --- | --- | --- | --- |
| Cerebro | `prototipo/src-tauri/src/cerebro/mod.rs` → `prototipo/fiber-rs/src/cerebro/mod.rs::comando` | `prototipo/src/lib/modulos/cerebro/Panel.svelte` | `prototipo/fiber-rs/src/cerebro/mod.rs` (`impl Modulo`, activar `ACTIVO` al ampliarlo) y `cerebro/mcp.rs` |
| Apps | `prototipo/src-tauri/src/apps/mod.rs` → `prototipo/fiber-rs/src/apps/mod.rs::comando` | `prototipo/src/lib/modulos/apps/Panel.svelte` | `prototipo/fiber-rs/src/apps/mod.rs` (`impl Modulo`, activar `ACTIVO` al ampliarlo) y `apps/mcp.rs` |
| Biblioteca | `prototipo/src-tauri/src/biblioteca/mod.rs` → `prototipo/fiber-rs/src/biblioteca/mod.rs::comando` | `prototipo/src/lib/modulos/skills/Skills.svelte` (existente) | `prototipo/fiber-rs/src/biblioteca/mod.rs` (`impl Modulo`, activar `ACTIVO` al ampliarlo) y `biblioteca/mcp.rs` |

Los servicios nuevos están en `prototipo/src/lib/servicios/cerebro.ts` y `apps.ts`, con entrada local `servicio.ts` en cada módulo. Biblioteca conserva el servicio del módulo Skills. Las instrucciones de cada área están en [Cerebro](cerebro.md), [Apps](apps.md) y [Biblioteca](biblioteca.md).

Los únicos registros centrales son `contratos/registro.rs`, `contratos/mcp.rs`, los dos `lib.rs` y `src/lib/modulos/registro.ts`. `src-tauri/src/lib.rs` ya rechaza cualquier ventana cuyo identificador no sea `main` antes de despachar; los tres comandos se registran una sola vez dentro de ese cierre.

Los enganches compartidos están en `proveedor_real.rs` (implementador, aportes, comprobación y exclusión del auditor), `agents.rs` (fin, también errores), `fases_integracion.rs` (antes del merge), `contratos/motor.rs` y `contratos/registro.rs` (protección y aislamiento). `evidence.rs`, `scope_audit.rs`, `fases_git.rs`, `objetivo_carpeta.rs` y `entrega_pr.rs` excluyen o bloquean la entrega de `.quimera/`.

## Decisiones y comprobaciones pendientes

- Un `revisar` detiene el avance automático usando los errores existentes; no se inventó la pantalla A7. El hallazgo queda serializado en el error. No se permite que un módulo fallido convierta el resultado en `bien`.
- `ArchivoAportado.ruta` es relativo a `.quimera/aportes/`, como dice el comentario del contrato; el motor antepone esa carpeta. Se redacta el contenido y se rechazan rutas que contengan secretos registrados.
- Las áreas vacías no materializan copias adicionales para integrar. Cada área activa su propio indicador `ACTIVO` al agregar enganches; desde entonces se recompueba en una copia temporal del commit candidato, nunca sobre el árbol editable de la persona.
- `url` es opcional para aplicaciones sin servidor; cuando existe solo acepta HTTP(S) con host literal `127.0.0.1` y puerto válido. No se interpreta texto de terminal ni se ejecuta el manifiesto.
- No se agregaron dependencias, procesos de fondo, sondeos, fuentes, imágenes ni consultas al abrir los paneles. Los dos componentes nuevos se cargan al abrirlos. No se midieron arranque, memoria, tamaño del binario ni fluidez en hardware.
- Falta repetir la sección 6 fuera de estas restricciones y en la segunda PC. No se verificaron Windows, Android real ni la interfaz renderizada en Tauri/WebKit; no se ejecutaron Playwright, Chromium ni Electron. Cuando existe `.quimera/`, el auditor recibe otra copia del commit base sin esos datos, además de la denegación del mecanismo de aislamiento existente. Sin notas ni aportes no se crea esa copia. No se certifica aquí la ejecución real de los aisladores en Windows.
- Los módulos permanecen vacíos. No hay memoria, lecciones, ejecución de apps, plantillas de producto, instalación de biblioteca ni aprobaciones nuevas.

## Comprobaciones tras co-01 (2026-12-01)

La prueba `integrar_no_retiene_el_candado_del_almacen_durante_la_fusion` fallaba al leer
una marca que debía escribir `pre-merge-commit`. `safe_git` desactiva esos hooks por seguridad.
Se reprodujo el fallo y se sustituyó esa observación por un ejecutable de prueba que registra
el estado del candado al invocar `git merge` y delega al Git real con los mismos argumentos.
Su PATH solo se cambia en un subproceso de la prueba, sin afectar las pruebas paralelas.
También se comprueba que el hook permanezca desactivado y que la fase quede integrada.
No se cambió código de producción, configuración de seguridad ni dependencias.

- `bun test src`: 652 correctas; `bun run check`: sin errores ni advertencias y límite de líneas correcto.
- `bun run build`: correcto.
- `cargo clippy --offline --all-targets` en ambos crates: sin errores; 14 advertencias
  en Fiber y 29 en Tauri, en código ajeno a esta corrección.
- `cargo test --offline --test fases_concurrentes` en Fiber: 19 correctas, incluido el caso corregido.
- `cargo test --offline` en Fiber: 404 correctas, 13 fallos y 2 ignoradas existentes.
  Los 13 fallos corresponden a las restricciones de listeners y `sandbox-exec` detalladas arriba.
  Se repitió la prueba de API por separado: sigue fallando con `API_BIND_FAILED: Operation not permitted`.
- `cargo test --offline` en Tauri: 113 correctas y 7 fallos por listeners locales denegados
  (auth GitHub, transporte y cinco pruebas de red/instalación de Biblioteca).

Pendiente: repetir las suites completas fuera del sandbox anfitrión y en la otra PC.
No se instalaron paquetes ni se verificó Windows o Android. No hay decisiones funcionales pendientes.
