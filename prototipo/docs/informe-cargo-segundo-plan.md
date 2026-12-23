# Instalar paquetes Rust al replanificar

`cargo add` modifica el manifiesto y el instalador restaura el lock anterior para que `cargo fetch` resuelva los cambios. El segundo plan conservaba `--locked` porque ya existía `Cargo.lock`. La excepción solo cubría proyectos Cargo recién creados en la raíz.

Cuando cambia un manifiesto, el paso Cargo de su workspace usa la caché normal y resuelve a partir del lock anterior para conservar las versiones compatibles. El lock actualizado entra en el commit de dependencias aunque Git lo ignore. En un workspace con raíz virtual se prefiere el manifiesto del miembro previsto en las fases. Si falla la descarga, se restauran los archivos y el estado de Git, y el diagnóstico empieza por el error de Cargo y conserva el detalle completo.

| Prueba | Antes | Después |
| --- | --- | --- |
| `cargo test --locked` en `instalador-rs` | 18 pasaron, 1 ignorada | 22 pasaron, 2 ignoradas |
| `cargo test --locked instalador_plan` en `src-tauri` | 5 pasaron | 5 pasaron |

Antes del arreglo ejecuté `cargo test --locked segundo_plan_instala -- --nocapture`. Los dos casos simulados fallaron porque el comando conservaba `CARGO_HOME` y `--locked`, tanto en la raíz como en `src-tauri/`. Ahora pasan y comprueban el comando exacto y el lock del commit. También pasan el caso sin crates nuevas, que conserva `--locked`, y la reversión con lock versionado e ignorado.

`cargo test --locked descarga_crates -- --ignored` pasó las dos pruebas reales. La nueva instaló `itoa` y luego `ryu`, conservó la resolución de `itoa` y ejecutó `cargo test --offline --locked` en un worktree temporal nuevo.

La descarga fallida se comprobó con el ejecutor simulado. Quedaron sin ejecutar la suite completa de Tauri y las pruebas en otros sistemas operativos.
