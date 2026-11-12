# Informe: renderizado de plantillas

Fiber integra las plantillas S0 opcionales en `live_runner`: lee el ZIP desde el commit base con Git, entrega al supervisor únicamente la lista de campos (nombre, descripción y máximo) y exige un objeto JSON estricto. El motor valida claves y longitudes, escapa HTML, renderiza la salida en el worktree candidato y copia `LICENSE-ATRIBUCION.md`; el agente no escribe la salida. Después se ejecutan las pruebas y el auditor. Las misiones sin `template` mantienen su ruta anterior.

`flate2` se declara como dependencia directa porque el lector ZIP mínimo necesita descomprimir entradas deflate de forma acotada; ya estaba presente de forma transitiva en `Cargo.lock`. No se añadió ningún otro crate.

Cobertura incorporada:

- claves faltantes o extra, tipo y longitud máxima;
- marcadores `{{`/`}}` inválidos, escape de HTML, zip-slip y ZIP sobredimensionado;
- misión de extremo a extremo con proveedores shell simulados, candidata generada por Fiber y atribución MIT.

Verificado: `cargo fmt --check -p fiber` y `cargo clippy -p fiber --all-targets -- -D warnings` sin avisos. La prueba de extremo a extremo usa scripts locales, nunca proveedores reales.

No verificado en verde: `cargo test -p fiber` completo sigue pendiente; su caso extremo a extremo falla localmente en la fase de pruebas aisladas (`TESTS_FAILED`) después de generar el candidato. `bun test` de `desktop/ui` ejecutó 51 pruebas correctas y 2 fallidas porque falta el módulo local `svelte/compiler`. No se probó la UI en vivo ni Windows.

Falta resolver esos dos entornos de prueba y volver a ejecutar las suites antes de declarar LISTO.
