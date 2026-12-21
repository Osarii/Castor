# Instalación de Cargo antes de la fase 1

El plan guardado de Vigilia reproducía este error en «Crear proyecto»:

> «Datos locales y alineación de palabras en Rust» propone Cargo.toml fuera del alcance autorizado.

La reparación agregaba los manifiestos a los archivos de escritura de las fases. La comprobación de alcance de `crear_por_fases` los rechazaba incluso con una plantilla que autorizaba `**`, porque `scope_audit` excluye los archivos de dependencias. Al mismo tiempo, el instalador dependía de que ya existiera un manifiesto.

## Cambios

- `instalador-rs/src/proyecto_cargo.rs` comparte con la reparación la detección de crates por rutas Rust. `proyecto.rs` y `lib.rs` crean los manifiestos y los targets mínimos que faltan, instalan las crates y registran los archivos y el lockfile en «Dependencias del proyecto». La instalación nueva usa la caché normal de Cargo para que los worktrees de Fiber puedan ejecutar las pruebas sin red. Si falla, se revierten el índice, el árbol y los archivos nuevos de la instalación.
- `fiber-rs/src/plan_stack.rs` y `planificacion_fases.rs` dan por provistos esos manifiestos al validar, sin agregarlos al alcance ni anunciar reparaciones. El prompt y la consigna de dependencias explican quién los escribe.
- `src-tauri/src/vista_fases.rs` aplica esa validación al crear el objetivo. Con un plan guardado que todavía requiere Cargo, `instalador_plan.rs` completa la instalación y las fases se basan en el commit resultante. El estado de instalación muestra las entradas omitidas.

Para un workspace nuevo, `tauri` y `tauri-build` van a la crate identificada por `tauri.conf.json` o `src-tauri`. `tauri-build` se instala como dependencia de compilación, incluso si el plan la marca de desarrollo. Vigilia declara `src-tauri/build.rs` en F3, por lo que esa fase lo escribe. Si ninguna fase lo declara y falta en disco, el instalador crea uno mínimo que invoca Tauri cuando existe la configuración. Los demás paquetes se reparten entre todas las crates en `[dependencies]` o `[dev-dependencies]` según el plan. Así cada crate tiene los paquetes que podría usar, ya que el plan no identifica qué miembro los consume. `tauri-cli` se registra como omitida porque es una herramienta.

## Pruebas

| Suite | Antes: pasan / fallan / ignoradas | Después: pasan / fallan / ignoradas |
| --- | ---: | ---: |
| `fiber-rs` | 869 / 22 / 17 | 869 / 22 / 17 |
| `instalador-rs` | 16 / 0 / 0 | 18 / 0 / 1 |
| `src-tauri` | 263 / 11 / 2 | 265 / 11 / 2 |

Totales de `cargo test --offline --no-fail-fast` por crate, incluidas las pruebas de integración. El lockfile de `instalador-rs` fija `memchr 2.8.4`, que falta en la caché. Para ambos conteos usé copias temporales con `memchr 2.8.3` y dejé intacto el lockfile del worktree.

El sandbox rechazó listeners locales y el sandbox anidado de macOS con `Operation not permitted`. Esto explica 19 fallos unitarios de Fiber y 10 de Tauri. También se repitieron los fallos previos de `chat_flujo` y `coordinador_alcance`, más dos fallos de integración presentes en la línea base de Fiber (`fases_exigen_aprobacion_y_base_entre_misiones` y `tabla_de_simulacion_de_runs`). Git funcionó en los repositorios temporales.

La prueba de Vigilia usa una versión reducida del plan guardado, verifica el alcance y ejecuta `cargo test --offline --locked` sobre los dos miembros en un repositorio temporal. Las pruebas del instalador simulan el registro para comprobar el reparto y la reversión. La prueba `descarga_crates_para_los_worktrees_de_las_fases` está marcada `#[ignore]` porque descarga `itoa` de crates.io y luego la usa sin red en otro worktree.
