# Encargo 72: skills grandes de la biblioteca

Base: `82a3ca88` (encargo 71), árbol limpio antes de empezar. Se leyó `/Users/osariii/Documents/Quimera_noche/briefs/rediseno/_comun-apps-e2e.md`. Sin commit ni push.

1. La instalación permite hasta 256 archivos y 4 MiB de texto; conserva 256 KiB por archivo, rutas, duplicados, hashes, seguridad y aprobación.
2. Nueva app avisa «Demasiado grande para instalar (N archivos)» y deshabilita Instalar con explicación si conoce un exceso de archivos o bytes. También lo indican el catálogo y su detalle.
3. Los errores de skills viven en su tarjeta, incluyen el nombre y se pueden cerrar. Los errores de aprobación regresan a esa tarjeta en Nueva app. Los códigos técnicos quedan en el registro de consola.
4. El esquema conserva referencias por encima de 64, cuenta los archivos resueltos sin duplicados y rechaza un catálogo con más de 5000 referencias por elemento en vez de truncarlo. Los bytes se informan solo con un caché completo.
5. El lector de propuestas admite el texto de 4 MiB más el escape JSON y metadatos. Los límites de aportes permanecen en 256 archivos/4 MiB, comprobados en una prueba.

## Pruebas

- Se conservan todos los casos existentes. Se añaden seis pruebas Bun, cuatro Fiber y una Tauri.
- Fiber prueba una skill sintética de 100 archivos desde el esquema hasta aprobación y lectura íntegra, el paso de 256 y rechazo de 257, exactamente 4 MiB con comillas escapadas y el rechazo de 4,25 MiB.
- También cubre 300 archivos sin truncamiento y bytes desconocidos hasta completar el caché.
- El modelo de UI prueba límites inclusivos, 50–150 archivos, bloqueo por archivos o bytes, caché incompleto y errores sin códigos internos.
- Tauri prueba que 257 archivos fallan con su conteo antes de hacer solicitudes HTTP; usa un destino local sin servidor y no descarga recursos externos.

## Conteos y comprobaciones

La base ejecutada aquí tiene 1174 aprobadas en Bun; Fiber 615 de biblioteca y 84 de integración (699 en total), con 20 fallos previos y 11 ignoradas; Tauri 240 aprobadas, 11 fallos previos y 2 ignoradas.

| Comprobación | Base 71 | Resultado final |
| --- | ---: | ---: |
| `bun test` | 1174 aprobadas, 0 fallos | 1180 aprobadas, 0 fallos |
| Fiber biblioteca | 615 aprobadas, 18 fallos, 11 ignoradas | 619 aprobadas, 18 fallos, 11 ignoradas |
| Fiber integración | 84 aprobadas, 2 fallos | 84 aprobadas, 2 fallos |
| Fiber total | 699 aprobadas | 703 aprobadas |
| Tauri | 240 aprobadas, 11 fallos, 2 ignoradas | 241 aprobadas, 11 fallos, 2 ignoradas |
| `bun run check` | 0 errores, 0 avisos documentados en 71 | 0 errores, 0 avisos |
| `bun scripts/lineas.ts` | Máximo 939, límite 950 | Máximo 939, límite 950 |

Se compararon los conjuntos de nombres de pruebas fallidas: Fiber conserva exactamente los mismos 20 fallos y Tauri los mismos 11, sin casos nuevos. Las suites Rust completas salen con código 101 por esos fallos, incluidos listeners locales y `sandbox-exec` denegados. No se desactivaron ni corrigieron los fallos ajenos al encargo. `git diff --check` sin errores. Los logs de esta sesión están en `/tmp/enc72-*.log`.

El `cargo test` literal de Fiber falla previamente al compilar `examples/medir_actividad.rs` por el campo `uso_en_curso` ausente. Por eso la comparación usa `cargo test --offline --manifest-path fiber-rs/Cargo.toml --lib --tests --no-fail-fast`, como exige la guía común. Tauri usa `cargo test --offline --manifest-path src-tauri/Cargo.toml`.

No se cambian los formatos persistidos, las dependencias ni las pruebas ignoradas. No se descargan skills reales ni se modifica la instalación abierta de Quimera. La instalación de 100 archivos se verifica con datos sintéticos locales; no se hizo una comprobación visual de Nueva app en el WebView.

## Archivos tocados

- `fiber-rs/src/biblioteca/{consulta.rs,esquema.rs,instalacion.rs,instalacion_disco.rs,instalacion_tipos.rs,instalacion_tests.rs}`.
- `src-tauri/src/biblioteca/{mod.rs,instalacion.rs}`.
- `src/lib/modulos/persistente/RecomendacionesProyecto.svelte` y `src/lib/modulos/asistente/coordinador/EditorDecisiones.svelte`.
- `src/lib/modulos/skills/{AccionInstalacionDetalle.svelte,CatalogoBiblioteca.svelte,DetalleEmpresa.svelte,ExploradorGithub.svelte,ModalAprobacionInstalacion.svelte,TarjetaCatalogo.svelte,catalogoModelo.ts,catalogoServicio.ts,instalacionLimitesModelo.ts,instalacionLimitesModelo.test.ts}`.
- Este documento.
