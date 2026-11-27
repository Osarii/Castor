# Optimización del motor Fiber

Fecha: 2026-11-27. Alcance de cambios: `prototipo/fiber-rs` y este informe. No se modificaron `prototipo/src`, `prototipo/src-tauri`, `movil-tauri` ni `fiber-rs/src/isolation/macos.rs`. Sin dependencias nuevas, descargas, cambios de rama ni operaciones de publicación.

## Evidencia y límites

- **Medido por la persona en su Mac, no repetido aquí:** motor debug 76 MB, WebView 108 MB, Chrome headless 816 MB en 28 procesos, cuatro raíces huérfanas de hasta 21 horas. No atribuyo esos 816 MB al heap de Fiber.
- **Observado en el código:** la combinación `--headless=new`, `--remote-debugging-port=0` y `--proxy-server=http://…` se construye en `navegador/design-mode/src/browser.rs:136`. Es el origen compatible con los argumentos medidos; no demuestra qué ruta concreta dejó los huérfanos. Ese módulo queda fuera del alcance. No inicié navegadores ni terminé procesos ajenos.
- **Observado:** la captura MCP existente usa `--no-proxy-server`, no esa combinación. Sus rutas de error merecen revisión independiente.
- **No medido:** RSS, tiempo de arranque, tamaño del binario ni fluidez de la aplicación después del cambio. Los ahorros descritos debajo son de buffers/estructuras eliminados y complejidad espacial, no una promesa de MB recuperados en el Mac.

## Código retirado y comprobación de usos

Búsqueda global de nombres con `rg`, incluyendo archivos ocultos salvo `.git` y dependencias instaladas. Se incluyeron escritorio y móvil, comandos Tauri/JS, `src-tauri`, `movil-tauri`, binarios, MCP, CLI, pruebas, scripts y fuentes con `cfg` de otras plataformas. Antes de retirarlos, estos seis nombres solo aparecían en su declaración:

| Archivo | Función retirada | Motivo |
| --- | --- | --- |
| `src/objetivo_proveedores.rs` | `comprobar_proveedores_json` | Wrapper JSON sin llamadores; el diagnóstico usado sigue disponible. |
| `src/objetivo_reinicio.rs` | `cambio_arranque` | Comparación auxiliar sin llamadores. Se conserva la recuperación real. |
| `src/director.rs` | `import_plan` | Entrada alternativa de importación sin llamadores. |
| `src/experiment_replay.rs` | `experiment_from_env` | Parser de configuración sin llamadores; se conserva el replay y los tipos usados. |
| `src/misiones_activas.rs` | `plazas_libres` | Consulta sin llamadores. |
| `src/misiones_activas.rs` | `id_activo` | Consulta sin llamadores. |

También desaparecieron imports que solo servían a esas funciones y los lectores/consultores privados reemplazados por el código compartido. No se borraron pruebas, módulos públicos completos, tipos ni variantes con uso dudoso.

**Cargo:** se comprobaron usos de todas las dependencias directas (`flate2`, `base64`, `hex`, `hmac`, `rand`, `serde`, `serde_json`, `sha2`, `uuid`, `libc` y `windows`, esta última bajo `cfg(windows)`). Todas tienen referencias; no se retiró ninguna. Los módulos con pruebas o contratos reutilizables se conservaron aunque no tengan un llamador de producción evidente.

## Duplicados unificados y memoria

### Procesos y diagnóstico

`src/proceso.rs` concentra la captura con límite de bytes, lectura concurrente de stdout/stderr, espera, timeout opcional y limpieza del hijo. Lo usan el diagnóstico CLI, el broker y el ejecutor limitado de Git/gh. Se mantienen sus límites: diagnóstico 8192 bytes por canal, Git/gh 1 MiB por canal y 120 segundos; broker conserva el límite pedido o 64 KiB y no recibe un timeout nuevo.

- Antes, el broker llamaba a `Command::output()` y truncaba **después** de guardar toda la salida. Ahora descarta el exceso mientras drena las tuberías: el contenido retenido depende del límite, no del volumen total producido.
- Antes, el diagnóstico esperaba la salida del hijo antes de leer. Un CLI que llenaba la tubería podía acabar en timeout aunque funcionara. Ahora se vacían ambas tuberías mientras trabaja.
- La limpieza usa un guard que mata y espera al hijo también ante errores de espera. En Unix se termina además su grupo, incluidos helpers que mantienen tuberías abiertas después de salir el padre. No limpia huérfanos preexistentes ni procesos que se separen de ese grupo.
- La prueba genera 100 000 bytes en cada canal y comprueba que solo se devuelven 1024 por canal, sin bloqueo. Otras pruebas cubren timeout y un descendiente que deja la salida abierta.
- Los lectores usan hilos transitorios; no se añadió un servicio ni un hilo residente al arranque. No se midió su coste de RSS.

La comprobación de PID también se comparte entre candados de objetivos, reservas de misión y reconciliación. Reutiliza la implementación con `libc::kill(pid, 0)` que ya existía en reconciliación: elimina dos lanzamientos externos de `kill` y solo considera muerto un PID ante `ESRCH`. Los errores de permisos y PID inválidos se tratan conservadoramente, sin robar candados. En plataformas no Unix se conserva la respuesta conservadora anterior.

### JSON persistente

- `objetivos.json` y plantillas se deserializan con `BufReader`; desaparece la copia textual completa que coexistía con el documento deserializado.
- Objetivos y plantillas se serializan directamente mediante `BufWriter` al temporal atómico; desaparece el `Vec<u8>` del JSON pretty completo. Se conservan `sync_all`, rename y sincronización del directorio.
- `objetivos_eventos.json` se valida, consulta y copia para anexar un evento mediante un visitante de Serde. Validación y anexo retienen un registro a la vez; consulta retiene los resultados del objetivo solicitado, además del registro actual. Ya no se construye el vector de todo el historial ni su copia textual/serializada completa.
- Con un archivo de aproximadamente 900 KB, se evitan buffers completos de ese orden de tamaño en las operaciones correspondientes; el ahorro total depende del tamaño de los registros y de sus `Value`. **No es una medición de RSS.**
- El archivo continúa siendo el mismo arreglo JSON pretty, con los mismos campos y secuencias. Una prueba compara los bytes con `to_vec_pretty` del formato anterior. No se podó ni migró información.
- Se unifica la escritura desde bytes y desde serializador en el mismo camino atómico. Ante un error de escritura/serialización se borra el temporal y se conserva el destino. Las pruebas cubren fallo parcial, corrupción posterior al evento buscado, registros incompletos, JSON sobrante y reapertura de un historial corrupto.

### Actividad y respuestas CLI

- `actividad_corrida::leer_con_alcance` lee el JSONL por líneas y reutiliza el buffer. Solo conserva pasos a partir de `desde`; calcula el total y el estado final de alcance recorriendo todos los registros válidos. La memoria pasa de texto completo + todos los pasos a resultados solicitados + línea mayor + mapa de rutas, cuando se comprueba alcance.
- Se mantienen eventos antiguos, timestamps, omisión de líneas JSON inválidas y comprobación de reversiones previas a `desde`. No se truncan diffs ni se cambia la numeración. La consulta sigue leyendo todo el archivo: se redujo memoria, no su complejidad temporal.
- La búsqueda inversa de respuestas JSONL del auditor es un iterador. Evita conservar un vector con los textos de todos los eventos y termina al encontrar una respuesta válida. Se conserva la reconstrucción de deltas agy y su prioridad, comprobada por una prueba. El parser de uso medido (`provider_usage`) ya estaba compartido y se conservó.

## Líneas antes y después

Conteo físico de `.rs`, incluidos tests y módulos nuevos, frente a `HEAD` al comenzar. No incluye este informe ni Cargo. El trabajo inicial no tenía cambios dentro de Fiber.

| Archivo o conjunto | Antes | Después |
| --- | ---: | ---: |
| `src/actividad_corrida.rs` | 143 | 156 |
| `src/broker.rs` | 107 | 95 |
| `src/director.rs` | 360 | 327 |
| `src/experiment_replay.rs` | 175 | 147 |
| `src/fases_reconciliar.rs` | 117 | 109 |
| `src/lib.rs` | 62 | 63 |
| `src/misiones_activas.rs` | 237 | 210 |
| `src/objetivo_proveedores.rs` | 646 | 587 |
| `src/objetivo_reinicio.rs` | 134 | 130 |
| `src/objetivos_store.rs` | 523 | 516 |
| `src/proveedor_real.rs` | 947 | 945 |
| `src/proveedor_real/tests.rs` | 844 | 856 |
| `src/safe_git.rs` | 563 | 528 |
| `tests/mcp_stdio.rs` | 258 | 258 |
| `src/proceso.rs` (nuevo, con pruebas) | 0 | 128 |
| `src/objetivos_store/eventos.rs` (nuevo) | 0 | 24 |
| `src/objetivos_store/tests.rs` (nuevo) | 0 | 54 |
| **Todo Fiber, incluidos archivos sin cambios** | **28 226** | **28 243** |

El aumento neto de 17 líneas incluye las pruebas nuevas y la limpieza de procesos. Ningún archivo Rust supera 950 líneas; el mayor queda en 945.

## Verificación

- `cargo test --offline` inicial: 250 aprobadas, 11 fallidas, 2 ignoradas en la biblioteca. Los once fallos se debieron a `sandbox-exec` sin permiso o sockets locales denegados; no se modificó su aislamiento para hacerlas pasar.
- Ejecución completa posterior con exclusiones explícitas: 327 aprobadas, 2 ignoradas, 12 filtradas, 13 suites. Se corrigió además la expectativa antigua “Castor” en la prueba MCP stdio para que coincida con la respuesta existente “Quimera”.
- Última ejecución con la prueba adicional del iterador CLI: **328 aprobadas, 0 fallidas, 2 ignoradas y 12 filtradas**, 13 suites; salida completa en `/tmp/fiber-opt-cargo.log` (temporal local).
- `bun test src`, desde `prototipo/`: **300 aprobadas, 0 fallidas**, 65 archivos.
- `bun run check`: **bloqueado por permisos del entorno**. El control de líneas pasa; Vite no puede crear `node_modules/.vite-temp/vite.config.ts.timestamp-….mjs` (`EPERM`). `node_modules` ya era un enlace a la copia `final/prototipo/node_modules`, fuera de las raíces escribibles. Los 130 errores de preprocesamiento resultantes no verifican tipos de la UI. No se cambió ese enlace ni se editaron archivos del otro agente.
- `git diff --check`: sin errores. No se compiló escritorio, Android ni Windows; las eliminaciones públicas se comprobaron mediante búsqueda de usos en sus fuentes.

Exclusiones de la ejecución completa: siete pruebas de `isolation::macos::tests` que ejecutan `sandbox-exec` (`streaming_emite_lineas_antes_del_fin_y_conserva_stdout`, `timeout_mata_grupo_sin_huerfanos`, `entorno_no_hereda_secretos`, `limita_salida_total`, `ejecuta_comando_benigno_bajo_sandbox_exec`, `cancelar_mata_proceso_sleep_rapido_sin_esperar`, `stdin_abierto_del_padre_no_bloquea_al_agente`); API bootstrap/SSE, puente UI MCP, sandbox real de preparación y prueba de veredicto real del auditor por sockets/aislamiento. Se excluyó también `proceso_stdio_captura_local_y_rechaza_sin_permiso` para no ejecutar su rama de navegador. Las pruebas puras de perfiles y el modo nativo sí se ejecutan. Se usó `cargo test --offline -- --skip <nombre> …`, sin cambios en los atributos de las pruebas.

## Pendiente o dudoso, por valor

1. **Fuga Chrome medida, fuera del alcance:** revisar todo el ciclo de `Browser::launch_scoped`, errores previos a construir `Browser`, cierre normal, cierres forzados y su propietario en escritorio. Los argumentos coinciden con `navegador/design-mode`; no se puede afirmar resuelta con esta tanda de Fiber. Falta repetir la medición de procesos y RSS en el Mac.
2. **Aislamiento macOS excluido:** `leer_salida` acumula una línea para callbacks sin límite hasta encontrar `\n`, aunque la salida guardada tenga límite. Una salida larga sin saltos puede retener mucha memoria. También merece revisar todos los retornos de error y el cierre de grupos. No se tocó el archivo prohibido.
3. **Aislamiento Windows:** el propio código documenta que lee tuberías antes de esperar y que faltan Job Object/timeout efectivo para esas rutas. El ejecutor compartido nuevo solo termina el hijo directo en Windows. Requiere implementación y pruebas en Windows; no se sustituyó el aislamiento por el ejecutor genérico.
4. **I/O repetida de objetivos y eventos:** abrir y mutar todavía valida archivos varias veces y el anexo de eventos reescribe el arreglo completo. La memoria es menor; la E/S sigue siendo O(historial). Un índice, caché con invalidación o journal necesita preservar corrupción detectable, bloqueo y recuperación. No se introdujo una caché que pueda ocultar ediciones o corrupción externas.
5. **Historiales crecientes:** eventos, JSONL, `historial_misiones`, `uso_intentos`, recibos de `StateStore`, eventos de `ExecutionCoordinator`, borradores y sesiones/mensajes de `WorkspaceStore` no tienen una política uniforme de retención. Podarlos quitaría información observable/de auditoría; requiere decidir archivo, paginación y conservación antes de borrar datos.
6. **Procesos aún no unificados:** `trusted_runner`, varias operaciones de `safe_git`, preparación y capturas conservan `Command::output()`. Algunas salidas pueden crecer con repositorios grandes. No se aplicó un límite silencioso a resultados que se usan para seguridad, evidencia o decisiones Git. El límite de 1 MiB de Git/gh ya existente tampoco comunica truncamiento a sus llamadores; conviene fallar de forma explícita antes de usar una revisión incompleta.
7. **Otros duplicados JSON:** `StateStore`, `ExecutionCoordinator` y `WorkspaceStore` conservan escrituras propias con distintas políticas de errores y sincronización. Unificarlas indiscriminadamente añadiría `fsync` o cambiaría errores y latencia. La redacción central de `secretos` y la limpieza de credenciales en URLs tienen propósitos distintos: no se fusionaron sin comprobar equivalencia.
8. **Detección de pruebas duplicada:** `contexto_proyecto::comando_pruebas` y `objetivo_completar::detectar_comando_pruebas` difieren en prioridad, scripts vacíos, Bun sin script y gestores de paquetes. Se conservan para no cambiar el comando ejecutado de forma visible. Unificar requiere acordar esos casos.
9. **Código solo usado por pruebas / API pública:** almacenes auxiliares y varias utilidades tienen contratos y pruebas, aunque no se vea uso de producción. No se eliminaron solo para reducir líneas. No hay dependencias demostrablemente muertas ni evidencia suficiente para borrar variantes completas con seguridad.
