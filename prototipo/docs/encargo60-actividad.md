# Encargo 60: actividad prolongada en Fases

Implementación lista para revisión, sin commit ni push. Queda pendiente confirmar el pintado en WebKit: este entorno impide abrir sockets locales y aborta el navegador de prueba. No se reprodujo visualmente la pantalla negra.

## Resumen de cinco líneas

1. Acoté la línea de tiempo a 60 hitos recientes, sus padres y 24 marcas dibujadas por grupo; las duraciones siguen usando el historial completo del grupo.
2. Desmonté las filas plegadas y conservé referencias de las filas intactas para evitar actualizaciones innecesarias.
3. Cambié el reloj en vivo de un ciclo por cuadro a una actualización por segundo y sustituí el canvas de Fases por un ícono fijo.
4. Agregué «Ver todo»: páginas de 60 grupos, parches idénticos agrupados por ruta y acceso a cada ocurrencia completa; Cambios también permite recorrer archivos anteriores.
5. Agregué seis pruebas del modelo, un objetivo aislado de prueba con Fases y dos ensayos de navegador que reciben la traza real sin agentes.

## Medición antes y después

Entrada: primeros 1 000 eventos de `actividad.jsonl` de Mini Tickets, leídos del directorio de evidencia indicado, sin modificarlo ni copiarlo al repositorio. Cada evento se agrega por separado al modelo. Se mide modelo más render completo de Svelte en servidor; media y p95 sobre las últimas 200 actualizaciones. «Antes» carga los dos componentes originales desde `HEAD` mediante un plugin de Vite, sin cambiar el árbol de trabajo.

| Medida | Antes | Después |
| --- | ---: | ---: |
| Eventos de entrada | 1 000 | 1 000 |
| Elementos HTML generados de la línea de tiempo | 547 | 229 |
| Media por actualización, modelo + SSR | 1,607 ms | 1,108 ms |
| p95 por actualización, modelo + SSR | 1,942 ms | 1,252 ms |

Estos son elementos del HTML generado, **no un conteo del DOM de un navegador**. Los tiempos no incluyen parche DOM, layout ni composición de WebKit. El ensayo de Playwright mide esos nodos y el tiempo de actualización con `tick()` y layout forzado, pero no pudo ejecutarse aquí: Vite no puede escuchar ni siquiera en un puerto aleatorio y Chromium termina con `SIGABRT`/`EPERM`. No hay WebKit de Playwright instalado; no se descargó nada. Por tanto, la medición DOM antes/después y la confirmación de pintado en WebKit siguen pendientes.

Para repetir la medición sin navegador, antes de que se haga el commit:

```sh
rtk ~/.bun/bin/bun scripts/medir-actividad.ts /ruta/actividad.jsonl --antes
rtk ~/.bun/bin/bun scripts/medir-actividad.ts /ruta/actividad.jsonl
```

Para reproducir Fases con 1 000 eventos en lotes de 20, sin agentes, y medir también las actualizaciones individuales de la línea de tiempo:

```sh
rtk env ACTIVIDAD_JSONL=/ruta/actividad.jsonl ACTIVIDAD_MOTOR=webkit ~/.bun/bin/bun --bun node_modules/@playwright/test/cli.js test --config playwright.actividad.config.ts
```

El motor predeterminado es Chromium. Puede indicarse un ejecutable ya instalado mediante `CASTOR_TEST_CHROMIUM_BIN`. El servidor de prueba usa el puerto 5218; no usa la sesión de Quimera. El harness de Fases entrega los eventos por IPC simulado, mantiene el objetivo en curso y no invoca agentes ni guarda objetivos.

## Validación y conteos

| Comprobación | Base indicada | Resultado local |
| --- | ---: | --- |
| `bun test` | 1 136 aprobadas | Antes: 1 149; después: **1 155 aprobadas, 0 fallos** |
| `bun test src` | Incluido en la base | **1 106 aprobadas, 0 fallos** |
| `bun run check` | 0 errores, 0 avisos | **0 errores, 0 avisos** |
| `bun scripts/lineas.ts` | Ningún archivo >950 | Ninguno; máximo **946** |
| `fiber-rs`, lib e integración | 699 aprobadas | **687 aprobadas** (603 lib + 84 integración), 18 fallos, 11 ignoradas |
| `src-tauri`, lib | 220 aprobadas | **219 aprobadas**, 10 fallos, 1 ignorada |
| `automatas-rs` | 9 | **9 aprobadas** |
| `dependencias-rs` | 6 | **7 aprobadas** |

No se quitó ni modificó ninguna prueba existente. No se modificaron fuentes Rust. Las suites Rust se ejecutaron con `--offline`. Los fallos observados incluyen listeners denegados con `Operation not permitted`, `sandbox-exec` denegado, la prueba del proveedor detenida por `TEST_SANDBOX_CANARY_FAILED`, y los dos fallos conocidos de fases (`la_segunda_fase_espera_verificacion_y_base_integrada` y `fases_exigen_aprobacion_y_base_entre_misiones`). No se intentó corregirlos. Los resultados Rust no constituyen una validación en verde ni permiten certificar la base de aprobadas indicada en este entorno. No se compiló el ejemplo `medir_actividad`.

Las seis pruebas nuevas verifican agrupación exacta de diffs entre reparaciones, distinción de cambios al final de parches largos y de fallos, paginación y recuperación íntegra de 1 000 eventos, conservación de padres y duraciones, referencias estables y límite de marcas con 1 000 eventos incrementales. Las pruebas de navegador pendientes comprueban el límite, ausencia de canvas y recorrido completo del registro en Fases.

## Archivos tocados

- `src/lib/modulos/persistente/ActividadEnVivo.svelte`: registro íntegro por demanda, paginación de archivos y opciones recientes de evidencia.
- `src/lib/modulos/persistente/FasesResumen.svelte`: ícono fijo en lugar del canvas activo.
- `src/lib/modulos/persistente/LineaTiempoTraza.svelte`: límite de dibujo, reloj de un segundo, filas estables y desmontaje de hijos plegados.
- `src/lib/modulos/persistente/trazaHumanaModelo.ts`: reutilización de marcas que no cambiaron.
- `src/lib/modulos/persistente/actividadVisibleModelo.ts`: límites y agrupación incremental del registro completo.
- `src/lib/modulos/persistente/actividadVisibleModelo.test.ts`: seis pruebas nuevas.
- `src/lib/modulos/persistente/RegistroActividad.svelte`: consulta paginada y acceso a ocurrencias sin montar sus cuerpos hasta solicitarlos.
- `tests/design/ActividadHarness.svelte`, `tests/design/actividad.html`, `tests/design/actividad.pw.ts`: reproducción aislada y medición de navegador.
- `playwright.actividad.config.ts`: configuración aislada, sin descargar navegadores.
- `scripts/medir-actividad.ts`: medición reproducible del modelo y HTML generado.
- `docs/catalogo-movimiento.md`: comportamiento de actividad en vivo.
- `docs/encargo60-actividad.md`: resultados y límites de la validación.

No se agregaron dependencias ni se cambiaron formatos persistidos. El historial se conserva en memoria mientras está abierta la vista; el DOM permanece acotado por página. La fuente persistida sigue siendo la traza existente. No se tocó el llavero ni las carpetas de datos reales de Quimera y no se cerró la aplicación.
