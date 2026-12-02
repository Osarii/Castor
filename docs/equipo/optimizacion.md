# Optimización · Persona A · 1 de diciembre de 2026

Se continuó el árbol limpio recibido en `09698f33`, con A1–A8 y L1–L5 ya
implementados parcialmente según `cerebro.md`. No se tocaron carpetas B ni
enganches compartidos, contratos, dependencias o configuración del build.

## Medición de `bun run build`

Se ejecutó el mismo comando, con las dependencias locales existentes y sin
instalar nada, en el árbol recibido, en la base `integrado`
(`0a600648ee7487dd46dcbd61ea0320d639dc1649`) y en el resultado. La base se
extrajo con `git archive` a una carpeta temporal, sin cambiar ramas ni escribir
en Git. El commit `05bab7bb` del plan es una referencia histórica; la comparación
con la rama base usa el `integrado` local disponible, sin consultar GitHub.

Valores exactos en bytes. Gzip es la suma de `Bun.gzipSync` por archivo; no es
el tamaño del instalador Tauri ni una medición de memoria. La tabla de código
cuenta `.js` y `.css` dentro de `dist/assets`, incluido el worker.

| Salida | Base `integrado` | Recibido `09698f33` | Resultado |
| --- | ---: | ---: | ---: |
| JS + CSS de assets | 1 827 328 | 2 121 229 | 2 118 004 |
| Gzip de esos archivos | 578 247 | 650 935 | 651 284 |
| JS principal de escritorio | 114 247 | 114 204 | 114 204 |
| CSS principal de escritorio | 48 010 | 48 010 | 48 010 |
| Cerebro: entrada JS | 274 (panel vacío) | 27 178 | 5 293 |
| Cerebro: entrada CSS | 110 | 7 497 | 2 758 |
| Vistas de Cerebro diferidas juntas, JS | — | Incluidas en la entrada salvo Cupos | 33 763 |
| Veredicto JS | — | 4 620 | 5 522 |
| Veredicto CSS | — | 1 612 | 2 299 |
| Skills JS | 11 871 | 195 752 | 195 780 |
| Skills CSS | 1 673 | 53 872 | 53 872 |

El grupo `vistas` se carga al abrir la primera sección de Cerebro; solo se
monta la sección solicitada. Esta agrupación cuesta menos que seis fragmentos
independientes y mantiene las consultas condicionadas al uso.

Frente al árbol recibido, los assets de código **bajan 3 225 bytes**; el gzip
por archivo **sube 349 bytes**. Frente a `integrado`, el crecimiento acumulado
de A/L es **290 676 bytes sin comprimir y 73 037 bytes gzip**. No se presenta
ese crecimiento heredado como una mejora ni se declara cumplido el objetivo de
no aumentar ningún tamaño. Queda pendiente reducir el costo acumulado de la
Biblioteca conservando sus funciones y pruebas; dividir todas sus vistas en
fragmentos aumentó ambos totales y se descartó tras medirlo.

La suma de los recursos iniciales de `index.html`, sus preloads y sus imports
estáticos transitivos de JS/CSS da **404 330 bytes** en `integrado` y
**404 321 bytes** en el resultado; gzip **128 843 → 128 855 bytes**.
Se siguieron solo imports estáticos con `Bun.Transpiler.scanImports`, sin
contar imports dinámicos. No se agregaron vistas al grafo inicial. Variaciones
de pocos bytes en gzip incluyen los nombres hash del build; no prueban una
mejora de arranque. El `dist` completo final mide **2 638 126 bytes** y
**1 164 899 bytes** como suma gzip de todos sus archivos; la base completa
mide **2 347 450 / 1 091 863 bytes** respectivamente. Incluye recursos públicos,
fuentes, imágenes y las tres entradas HTML del build habitual.

Para repetir: ejecutar `bun run build` en ambos árboles con el mismo
`node_modules` local; recorrer `dist/assets`, sumar el tamaño de cada `.js`
y `.css` y `Bun.gzipSync(await Bun.file(ruta).bytes()).length`. No comparar
solo el fragmento `main` ni sumar valores redondeados de la consola.

## Trabajo y verificación

- Cerebro cerrado no se importa desde el registro. Abierto con secciones
  cerradas, no monta ninguna de sus seis vistas ni hace sus consultas.
  Sin temporizadores nuevos, análisis automáticos o recursos al arranque.
- Se comparten controles, tipografía, errores y espaciado bajo un selector
  local. El veredicto conserva aprobación por huella y aceptación de `rompe`.
  Las escrituras autorizadas pueden terminar tras cerrar la vista; no se
  lanzan las lecturas posteriores de Preguntas/Impacto si ya se desmontaron.
- Biblioteca evita repetir la carga de listas al cambiar entre secciones que
  ya las tienen. Sigue teniendo actualización explícita y lectura tras mutar.
- `bun test src`: **643 correctas, 0 fallos**.
- `bun run check`: **0 errores, 0 avisos**; 792 archivos revisados, máximo
  **902 líneas** (preexistente). Todos los archivos de código modificados o
  agregados quedan bajo 400 líneas.
- `bun run build` y `bun run build:movil`: correctos.
- Contraste: **94 pares, 0 fallos**. Detector de diseño: sin hallazgos.
- Motor, `cargo test --offline --manifest-path fiber-rs/Cargo.toml cerebro`:
  **66 correctas**. Filtro `biblioteca`: **29 correctas**. Son suites filtradas,
  no la ejecución completa del crate.
- Tauri, `cargo test --offline --manifest-path src-tauri/Cargo.toml cerebro`:
  **4 correctas**. Filtro `biblioteca`: **7 correctas y 5 fallos** por
  `PermissionDenied: Operation not permitted` al abrir listeners locales en
  pruebas de `red`, `instalacion` y `reforzado`. Es la restricción previamente
  documentada; no se alteraron ni omitieron esas pruebas para hacerlas pasar.
- `git diff --check`: correcto. No se modificó Rust en esta ronda; no se
  repitieron suites completas ni clippy. Se conservó `CARGO_TARGET_DIR`.

## Lo que sigue pendiente

No hubo inspección renderizada: el servicio de escritorio/navegador devolvió
que no estaba disponible. Quedan por probar ambos temas, ventana angosta,
teclado, lector de pantalla y movimiento reducido en WebKit/Tauri y Android.
Las pruebas de frontera diferida usan el AST del componente, no un navegador.
No se midieron FPS, memoria, latencia, tiempo real de arranque ni binarios
nativos. Los controles de accesibilidad y tokens existentes se conservaron;
eso no reemplaza las comprobaciones en hardware.

Se mantienen los límites de A8 (estimación monetaria de Claude, sin garantía
de tope de factura), L4 (sin sesiones reales de los tres agentes) y L5 (MCP
solo en el implementador Claude, pendiente CLI real). No se usaron servicios
reales, credenciales, instalaciones, descargas, Node, Playwright, Chromium ni
Electron; tampoco operaciones Git de escritura.
