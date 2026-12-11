# Encargo 70: verificación

Implementado sin commit ni push. HEAD continúa en `4ed977a4` (encargo 69). Se conservaron los cambios que el runner había incorporado del instalador independiente.

## Cambios

1. El plan declara dependencias de registro con versión y distingue desarrollo/runtime; Quimera las valida y las instala antes de la primera fase, con manifiesto y lockfile en «Dependencias del proyecto». El plan guardado permite reintentar una instalación fallida sin consultar nuevamente al agente.
2. Las fases reciben las dependencias instaladas, copian los módulos al candidato y protegen manifiestos/locks. Un intento de edición se restaura, se registra con una causa clara y conserva los cambios permitidos de código. La ruta anterior requiere `QUIMERA_INSTALACION_EN_FASE=1`.
3. `NECESITA_DEPENDENCIA` pausa la fase, valida e instala aparte y permite un solo reintento. La repetición de una causa de reparación detiene la fase; se ignoran diferencias de duración en los diagnósticos de pruebas.
4. Una lista compartida de cachés cubre snapshots, exclusiones e integración. La instalación regenera locks ajenos y registra su procedencia mediante una referencia propia de Git. Se conserva la validación existente del metadato de fase y se refuerza la exclusión exacta de `node_modules` en la raíz.
5. La UI agrega únicamente la etapa de instalación, su resultado y el botón de reintento. El E2E acumula fallas y ejecuta tanto fases aisladas como el objetivo persistente completo con la compuerta real de integración.

## Conteos

| Suite | Base | Después |
|---|---:|---:|
| Bun | 1164 pass | 1164 pass, 0 fail |
| Fiber, pruebas definidas (lib + integración) | 725 | 730 (+5) |
| Tauri, pruebas definidas | 247 en commit 69; 250 con el instalador del runner | 253 (+3 del runner, +2 normales, +1 E2E ignorado) |
| Instalador incorporado | 10 | 13 pass, 0 fail |

La base de Fiber se enumeró compilando una copia temporal de los archivos de HEAD, sin modificar la rama. No se eliminó ninguna prueba. Las pruebas antiguas de instalación se ejecutan en subprocesos con la bandera de compatibilidad, para no contaminar el entorno de las pruebas nuevas.

## Comprobaciones

- `bun test`: **1164 pass, 0 fail**.
- `bun run check`: **0 errores, 0 avisos**.
- `bun scripts/lineas.ts`: ningún archivo sobre 950 líneas; máximo 939.
- `cargo test --offline --manifest-path instalador-rs/Cargo.toml`: **13 pass**.
- Fiber: suite amplia `--lib --tests --no-fail-fast`; **615 pass, 18 fallas de permisos, 11 ignoradas** en la biblioteca. Las integraciones terminan con **84 pass y las 2 fallas previas documentadas**, tras actualizar y volver a pasar la tabla de simulaciones para la nueva política de locks/reparaciones.
- Pruebas focalizadas de reparación: **19 pass**. Tabla de simulaciones: **1 pass, 20 escenarios**.
- Tauri `--lib`: **240 pass, 11 fallas previas o por permisos, 2 ignoradas**. Los dos tests nuevos de instalación pasan.
- Compatibilidad explícita `QUIMERA_INSTALACION_EN_FASE=1`: **17 pass** en la suite de instalación. El caso que requiere el canario nativo se ejecutó en la suite amplia y falla porque este entorno impide abrir el listener; no se eliminó ni se marcó ignorado.
- `zsh scripts/e2e-motor.sh`: **0 fallas**, pruebas reales con Bun y objetivo persistente **Verificado**, tres fases integradas, dos intentos en la fase que pide zod y dos instalaciones en todo el proyecto.
- `git diff --check`: sin errores.

La tabla de simulaciones conservó sus 20 escenarios: ahora exige detener una reparación repetida y rechazar el lockfile escrito por el agente sin perder el cambio de código permitido.

## Límites de esta ejecución

Las suites Rust completas no quedan verdes en este entorno: se deniegan listeners locales y `sandbox-exec` con `Operation not permitted`. Se conservaron los fallos previos que `_comun-apps-e2e.md` pide no corregir: `no_propone_node_ni_comandos_vacios`, `la_segunda_fase_espera_verificacion_y_base_integrada` y `fases_exigen_aprobacion_y_base_entre_misiones`. También se conservó el ejemplo `medir_actividad`, que no compila; por eso la comprobación amplia de Fiber usa `--lib --tests`, como indica esa guía.

El informe de cada ejecución del motor está en `e2e-motor.txt`. Las instrucciones están en [e2e-motor.md](e2e-motor.md). Los commits de la prueba ocurren exclusivamente en repositorios temporales.

## Archivos modificados durante este encargo

Además de los archivos ya incorporados por el runner, se modificaron o agregaron:

- `.gitignore`
- `docs/e2e-motor.md`
- `docs/encargo-70-verificacion.md`
- `e2e-motor.txt`
- `fiber-rs/Cargo.lock`
- `fiber-rs/Cargo.toml`
- `fiber-rs/src/agents.rs`
- `fiber-rs/src/agents/tests.rs`
- `fiber-rs/src/arranque_proyecto.rs`
- `fiber-rs/src/autonomia/completo_tests.rs`
- `fiber-rs/src/autonomia/concurrente.rs`
- `fiber-rs/src/autonomia/intento.rs`
- `fiber-rs/src/autonomia/intento_tests.rs`
- `fiber-rs/src/dependencias_stack.rs`
- `fiber-rs/src/evidence.rs`
- `fiber-rs/src/evidence/snapshot.rs`
- `fiber-rs/src/fase_silencio.rs`
- `fiber-rs/src/fases_git.rs`
- `fiber-rs/src/guia_web.rs`
- `fiber-rs/src/isolation/macos.rs`
- `fiber-rs/src/isolation/privado.rs`
- `fiber-rs/src/lib.rs`
- `fiber-rs/src/mission_orchestration.rs`
- `fiber-rs/src/mission_orchestration/reparacion.rs`
- `fiber-rs/src/mission_orchestration/tests.rs`
- `fiber-rs/src/permisos_proceso.rs`
- `fiber-rs/src/plan_stack.rs`
- `fiber-rs/src/plantillas.rs`
- `fiber-rs/src/preparacion/tests.rs`
- `fiber-rs/src/proveedor_real.rs`
- `fiber-rs/src/proveedor_real/dependencias.rs`
- `fiber-rs/src/proveedor_real/preparacion.rs`
- `fiber-rs/src/proveedor_real/prompt_implementador.rs`
- `fiber-rs/src/proveedor_real/pruebas.rs`
- `fiber-rs/src/proveedor_real/tests/candidato.rs`
- `fiber-rs/src/proveedor_real/tests/fase_node_e2e.rs`
- `fiber-rs/src/proveedor_real/tests/lotes.rs`
- `fiber-rs/src/scope_audit.rs`
- `fiber-rs/src/secretos/tests.rs`
- `fiber-rs/tests/simulacion_runs.rs`
- `instalador-rs/Cargo.lock`
- `instalador-rs/Cargo.toml`
- `instalador-rs/src/git.rs`
- `instalador-rs/src/lib.rs`
- `instalador-rs/src/proyecto.rs`
- `instalador-rs/tests/instalacion.rs`
- `scripts/e2e-motor.sh`
- `src-tauri/Cargo.lock`
- `src-tauri/src/dependencias/fases.rs`
- `src-tauri/src/dependencias/instalacion/tests.rs`
- `src-tauri/src/dependencias/pruebas.rs`
- `src-tauri/src/e2e_motor.rs`
- `src-tauri/src/e2e_motor_objetivo.rs`
- `src-tauri/src/instalador.rs`
- `src-tauri/src/instalador_faltante.rs`
- `src-tauri/src/instalador_plan.rs`
- `src-tauri/src/instalador_plan_tests.rs`
- `src-tauri/src/lib.rs`
- `src-tauri/src/vista_fases.rs`
- `src/lib/modulos/persistente/DetalleObjetivo.svelte`
- `src/lib/modulos/persistente/FasesPrevistas.svelte`
- `src/lib/modulos/persistente/InstalacionStack.svelte`
