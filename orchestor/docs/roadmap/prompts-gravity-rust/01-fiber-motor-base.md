My request for Gravity: Sí: implementa la etapa 1 de la migración de Weir a Rust: crear la crate `fiber` (el motor de orquestación en Rust) con sus módulos base de contratos, orden de tareas, auditoría de alcance, git seguro, worktrees y modo experimento, con `cargo test` que traduzca las pruebas de Node, commit local y un informe.

## My request for Gravity

Sí: implementa la etapa 1 de la migración de Weir a Rust: crear la crate `fiber` (el motor de orquestación en Rust) con sus módulos base de contratos, orden de tareas, auditoría de alcance, git seguro, worktrees y modo experimento, con `cargo test` que traduzca las pruebas de Node, commit local y un informe.

**El usuario está durmiendo y no puede responderte ni darte indicaciones. Trabajá solo, de principio a fin, sin preguntar nada.** Las reglas comunes están al final de este prompt (y en `docs/roadmap/prompts-gravity-rust/00-reglas-comunes.md`): cumplilas todas.

Contexto: es una de cinco etapas encadenadas de esta noche. En paralelo con vos, otro agente trabaja la app de escritorio en `orchestor/desktop/`: **no toques esa carpeta**. Después de vos vienen la etapa 2 (procesos, proveedores y motor de misiones) y la 3 (puente con Castor), que construyen sobre tu crate, así que dejala ordenada y con una API pública clara.

## Qué hacer

1. Leé `docs/roadmap/Fiber - motor de orquestacion.md` completo (secciones 3, 4, 6 y 9 son las de esta etapa) y `docs/roadmap/Weir To Rust.md` (etapa 1).
2. Creá la crate `orchestor/fiber/` (librería `fiber`, edition 2021, con su propio `Cargo.toml`; **no** crees un workspace en `orchestor/` todavía: eso lo hace la etapa 5). Agregá `orchestor/fiber/target/` al `.gitignore` de `orchestor/`.
3. Portá estos módulos de Node, uno por archivo en `fiber/src/`, con el mismo comportamiento:

   | Node | Rust | Qué hace |
   |---|---|---|
   | `src/contracts.mjs` | `contracts.rs` | validación de planes y manifiesto S0 (archivos exactos, sin comodines, sin solapamientos, raíces permitidas, presupuesto `1 + impl + 1 + max_repairs × (impl + 1)`, `max_repairs ≤ 2`) |
   | `src/dag.mjs`, `src/m0-dag-scheduler.mjs` | `dag.rs`, `scheduler.rs` | orden de tareas y planificador |
   | `src/scope-audit.mjs` | `scope_audit.rs` | auditoría de alcance: nuevos, modificados, borrados, symlinks, permisos; límites 50.000 entradas, 64 MB por archivo, 512 MB total; si no se puede verificar es fallo |
   | `src/safe-git.mjs` | `safe_git.rs` | envoltura de git: lista cerrada de subcomandos, `--git-dir`/`--work-tree` explícitos, `--no-replace-objects`, `--no-ext-diff --no-textconv`, binario fijado, timeout y límite de salida |
   | `src/git-worktrees.mjs` | `worktrees.rs` | crear y limpiar worktrees `task-<id>-<agente>` |
   | `server/experiment-replay.mjs` | `experiment.rs` | mutaciones del modo experimento (anteponer, reemplazar exactamente una vez) |

   Usá también la sección 3 de la especificación para el manifiesto S0: el validador debe aceptar el manifiesto real `../evidence-mvp-real/E2E_MANIFEST_006.json` (está en la raíz del worktree, al lado de `orchestor/`) y rechazar variantes rotas.
4. Pruebas: traducí a `cargo test` los casos de `tests/contracts.test.mjs`, `tests/m0-dag-scheduler.test.mjs`, `tests/security-m0-scope-audit.test.mjs`, `tests/security-m0-safe-git.test.mjs` y `server/experiment-replay.test.mjs` (mismos casos y mismas expectativas). Las pruebas de git crean repos temporales con `tempfile`. Agregá una prueba con el manifiesto 006 real.
5. `cargo fmt`, `cargo clippy --all-targets` y `cargo test` dentro de `orchestor/fiber/`, todo en verde.
6. Hacé commits locales a medida que cada módulo pase sus pruebas (`git add orchestor/fiber orchestor/.gitignore` y el informe; nada más).
7. Escribí `docs/roadmap/prompts-gravity-rust/informes/etapa-1.md` con el formato de las reglas comunes, incluyendo una tabla de la API pública de la crate (para la etapa 2).

Terminado = crate `orchestor/fiber` con esos 7 módulos, `cargo test` en verde con los casos traducidos, commits locales y el informe.
