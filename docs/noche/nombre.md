# Nombre del producto: Quimera

Trabajo del 27 de noviembre de 2026. Se revisó y continuó el intento parcial que ya estaba en esta carpeta. Este informe describe el estado final y sustituye las excepciones sobre nombres internos de `renombre.md`; los informes anteriores se conservan como historia.

## Cambios

- El paquete y binario de escritorio son `quimera`; su biblioteca es `quimera_lib`. `main.rs`, dependencias locales, imports y `Cargo.lock` usan esos nombres. Esto corrige el nombre del proceso que macOS toma en desarrollo. La configuración ya mostraba el producto como Quimera.
- Android usa `quimera-movil` / `quimera_movil_lib`. Se renombraron los crates locales del navegador a `quimera-browser-core`, `quimera-design-mode`, `quimera-host-native` y los dos prototipos experimentales. Se actualizaron sus consumidores, CI y documentación operativa.
- Los módulos `src-tauri/src/castor/`, `lib/modulos/castor/`, `chatCastor` y `fiber_castor` pasan a `quimera/`, `Quimera.svelte`, `chatQuimera` y `fiber_quimera`. Se actualizaron tipos, servicios, navegación, imports dinámicos, fixtures y pruebas.
- Los comandos privados de la interfaz son `chat_quimera` y `recientes_quimera`; definiciones, registro Tauri, llamadas y fixture cambian juntos. No guardan datos con esos nombres. Las herramientas MCP públicas conservan sus nombres.
- Se actualizaron nombres internos de hilos, variables JavaScript privadas del inspector, perfiles temporales de aislamiento Windows, directorios temporales nuevos, ejemplos de pruebas, comentarios y descripciones del producto.
- Los scripts de captura, el parche local de Zephium, sus filtros de pruebas y las guías de captura usan Quimera. La guía del tester identifica el proceso de desarrollo como `quimera`. El preparador compara el diff completo salvo los hashes derivados de blobs: el renombre los cambia; rutas, modos y contenido siguen verificándose exactamente, con dos pruebas locales de esa comparación.
- Las fuentes y los dos ZIP de plantillas usan Quimera; se regeneraron con el empaquetador existente. Se revisaron las funciones de Supabase, incluida la vinculación por correo: no quedan textos de marca Castor en ellas, solo variables de entorno compatibles. No existe aquí una plantilla de correo adicional que renombrar.
- Los comentarios SQL usan Quimera y el título permitido en la **fuente** de `cambios-12.sql` coincide con el cliente: `Quimera: necesita tu decisión`. No se cambian nombres SQL ni registros. No se ejecutó SQL ni se desplegó nada.
- Se corrigió una excepción del intento parcial: el orquestador vuelve a conservar su carpeta de estado `Castor/Lodge/orquestacion`.

El alcance es el nombre: no se añadieron dependencias, procesos de arranque, sondeos ni capas nuevas. Se mantienen imports diferidos, perfiles de compilación y diseño. Los lockfiles de escritorio y navegador fueron procesados por Cargo offline; una comparación normalizada contra HEAD confirma que **no cambian versiones, fuentes, checksums ni dependencias de terceros**. Ningún archivo de código modificado supera 950 líneas.

## Nombres conservados y migración necesaria

| Qué queda | Por qué y qué haría falta para migrarlo |
|---|---|
| `cr.castor.fde`, `cr.castor.movil` y sus carpetas de datos | Identidad de instalaciones existentes. Requeriría migración de perfiles, permisos, firma y actualización de instaladores, con respaldo y recuperación. |
| `castor.db`, `/tmp/castor`, `.castor-mision.lock`, `Castor/Lodge/orquestacion` | Estado y coordinación existentes. Requeriría detener procesos, trasladar datos de forma atómica, conservar permisos y compatibilidad con la versión anterior; cambiar el lock aisladamente permitiría dos escritores. |
| Claves `castor*` de localStorage | Tema, accesibilidad, recorrido, chats, tareas, avisos, tablero, comentarios, datos de plantillas, consumo y alertas móviles. Requeriría lectura compatible y copia de cada clave, incluidas las que contienen IDs, sin borrar las anteriores antes de validar. |
| Servicio de llavero `castor`, entradas existentes, `com.castor.puente`, plist y `castor-puente.log` | Credenciales y servicio instalado. Requeriría migración autorizada de entradas y reinstalación coordinada del servicio; no basta renombrar el código. |
| Alias Android `castor`, `castor-upload.jks`, llaves `castor.key` | Son material de firma y rutas existentes. Requeriría conservar la misma clave y actualizar referencias de manera coordinada; sustituir la clave rompería actualizaciones. |
| `castor.json` | Configuración ya versionada en proyectos y aprobaciones ligadas a su contenido. Requeriría soporte simultáneo de ambos nombres, definir precedencia y renovar aprobaciones cuando corresponda. Los errores que indican este archivo conservan su nombre real. |
| Ramas `castor/fase/*`, `castor/pr/*`, `refs/castor/*`, `castor-v*`, rutas de repositorios y ejemplos de esas ramas | Las usa recuperación, integración, PR y trabajo existente. Requeriría migrar refs y metadatos juntos y mantener lectura de los anteriores. Se conservan también los filtros CI de esas ramas. |
| Binario y servidor registrado `castor-mcp`; alias `mcp_servers.castor` | Herramientas externas pueden tenerlos registrados. Requeriría actualizar registros y ofrecer transición compatible. Su archivo fuente sí pasa a `src/bin/quimera_mcp.rs`. |
| Variables `CASTOR_*`, `ORCHESTOR_FIBER_CASTOR_*`, `WEIR_PUENTE_CASTOR` y sus mensajes de configuración | Son configuración externa. Requeriría aliases, precedencia documentada y actualizar instalaciones, secretos y scripts antes de retirarlas. El filtro de variables reservadas también se conserva. |
| Esquemas `castor.sesion/v1`, `castor.mission/v1`, `castor.objetivos/v1`, `castor.crm.mission.v1`, `castor.design-context/v1`, dominio hash `castor.preparacion.v1`, cabecera `CASTOR-EXCEPTIONS/1` | Datos y protocolos versionados. Requeriría lectores de ambas versiones, migradores y pruebas de ida y vuelta. |
| `castor-design-context`, `data-castor-ref` y la comprobación contra el antiguo `__castorRefs` | Contrato de contexto exportado y puente de automatización. Requeriría actualizar consumidores externos y mantener compatibilidad durante la transición. |
| Valores de replay `castor_guide` / `castor_silent` | Etiquetas aceptadas en datos de experimentos. Requeriría aliases y migración de fixtures o conjuntos existentes, sin invalidar replays guardados. |
| Nombres de tablas, columnas, funciones, políticas y datos de la base | Contratos de persistencia y clientes desplegados. Requeriría una migración revisada, respaldo y despliegue coordinado. Los avisos antiguos seguirán mostrando su título almacenado hasta una migración de contenido. |
| `Osarii/Castor`, URLs, rutas de herramientas externas, grupo CI `castor-publicacion` | Destinos reales y coordinación con publicaciones en curso. Requeriría cambiar el servicio o coordinar trabajos de CI; cambiar texto local no mueve el repositorio ni una instalación. |
| `public/iconos/castor-{192,512}.png` y sus aliases del generador | URLs antiguas que pueden estar guardadas o en caché. Requeriría invalidar referencias/cachés y confirmar que ningún cliente las solicita antes de retirarlas. |
| `docs/mcp-castor.md`, `concepts_brief_mejoras_castor.md`, documentos históricos, informes y auditorías pasadas, mediciones y nombres de artefactos anteriores | Conservan enlaces y evidencia. Para cambiar rutas documentales harían falta redirecciones o aliases y actualizar enlaces externos; los hechos históricos no se reescriben. La prueba móvil que rechaza `castor-0.2.0.apk` también conserva ese caso negativo. |

El SQL modificado es solo una fuente local: una instalación cuya política remota siga exigiendo el título anterior puede rechazar nuevos avisos del cliente. Su revisión y actualización remota quedan pendientes, fuera de esta tarea sin despliegues.

## Archivos reservados al otro agente

No se modificaron `VentanaEscritorio.svelte`, `BarraEscritorio.svelte`, `BarraTitulo.svelte`, `Ventana.svelte`, `Proyecto.svelte`, `PanelDerecho.svelte` ni `lib/modulos/persistente/**`. No fue necesario cambiar imports en ellos.

Las únicas coincidencias en ese conjunto son:

- `lib/modulos/persistente/TrabajoPersistente.svelte:231`: muestra la ruta real `refs/castor/reversiones`.
- `lib/modulos/persistente/faseModelo.test.ts:16,17,27`: ramas de prueba `castor/fase/a`.

También se conservarían aunque no estuvieran reservados: describen refs persistentes cuya migración está excluida.

## Verificación

| Comprobación | Resultado |
|---|---|
| `bun test src`, en `prototipo/` | **333 pasan, 0 fallan**, 70 archivos. También pasaban al recibir el intento parcial. |
| `bun run check`, en `prototipo/` | **Verde**: 0 errores, 0 advertencias. Control de líneas: máximo 941 en `src/`. |
| `bun run build`, en `prototipo/` | **Verde**, compilación de producción completada. |
| `bun test tests/workflows.test.ts supabase/functions/_shared plantillas/grilli.test.cjs` | **15 pasan, 0 fallan**, 4 archivos. |
| Comparación del parche de Zephium (`scripts/zephium/test_prepare.py`) | **2 pasan** con la biblioteca estándar; no se invoca el preparador ni se obtiene el repositorio externo. |
| `cargo metadata --offline --locked --no-deps --format-version 1` | **Verde** en escritorio, Fiber, móvil, puente Windows, servidor y workspace del navegador. Confirma los targets `quimera` / `quimera_lib`, rutas de fuentes y el nombre público conservado `castor-mcp`. No sustituye compilar. |
| `cargo test --offline`, en `prototipo/{fiber-rs,src-tauri,servidor-rs,movil-tauri,puente-windows}` | **Bloqueado antes de ejecutar pruebas**: no puede abrir `/Users/osariii/Documents/Quimera_noche/target-uso/debug/.cargo-build-lock`, `Operation not permitted (os error 1)`. Ese target está fuera de las raíces de escritura permitidas. |
| `cargo test --offline`, en `navegador/` | **Bloqueado antes de ejecutar pruebas**: falta `accesskit v0.22.0` en caché; offline impide descargarlo. Incluye los cinco crates locales del workspace. |
| Comparación con la base | Se extrajeron las fuentes de **HEAD** mediante `git archive` a `/tmp/quimera-nombre-base`, sin cambiar rama ni índice. Los mismos seis comandos Rust reproducen exactamente los mismos bloqueos. No se atribuyen al renombre ni se afirma que haya pruebas unitarias ejecutadas o en verde. |
| Integridad local | `git diff --check`, comprobación de rutas protegidas, contenido de ZIP frente a fuentes y comparación de lockfiles sin cambios de versiones. |

No se cambió `CARGO_TARGET_DIR`, no se instalaron ni descargaron dependencias, no se ejecutaron Node, Playwright, Chromium, Electron, servicios reales, llaveros ni despliegues. No se hicieron operaciones Git de escritura.

Queda pendiente ejecutar las suites Rust con permiso de escritura sobre el target ya configurado y las dependencias cacheadas. No se pudo comprobar la barra de menú/Dock en una app macOS abierta, compilar/instalar el APK ni medir arranque, memoria o fluidez con hardware real. El cambio de nombre del proceso está verificado en los metadatos de Cargo, no visualmente en macOS.
