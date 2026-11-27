# P01 — Línea base y presupuesto de memoria

Fecha: 20-11-2026. Rama `navegador/fase-1`, base `d22897f`. Este documento
separa **medido**, **verificado sin medición de rendimiento** y **pendiente**.

## Entorno y alcance

- PC Windows 11 Pro x64, versión 10.0.26300; Intel Core i5-11400, 6 núcleos /
  12 hilos; 16 GiB RAM física. Rust/Cargo 1.99.1; Bun 1.4.4.
- El host actual es Tauri 2 + Svelte 5. `src-tauri` depende de `tauri`, `wry`
  y `webview2-com`; el árbol de una instalación de Quimera observada en esta PC
  contiene `msedgewebview2.exe`. Esa instalación estaba abierta antes de P01 y
  **no se atribuye al commit `d22897f` ni se incluye en las cifras release**.
- `cargo tree -d --locked` muestra versiones simultáneas, entre ellas
  `base64` 0.22/0.23, `sha2` 0.10/0.11, `syn` 2/3 y `windows` 0.58/0.62.
  No se modificó el lock de Tauri en P01.
- El presupuesto original del plan, menos de 150 MB para una página ligera en
  un navegador independiente, es un **objetivo**, no un resultado. Para Quimera
  integrado se reportarán total del árbol y delta frente al host nativo base.

## Comprobaciones de la base

| Comprobación | Resultado observado |
| --- | --- |
| `git status --short --branch` | `navegador/fase-1`; antes de editar, solo `plans/` sin seguimiento, conservado. |
| `cargo test --locked` en `prototipo/src-tauri` | 17 pruebas de biblioteca y 0 de binario/doc: pasan. |
| `cargo clippy --locked --all-targets -- -D warnings` en `prototipo/src-tauri` | Pasa el paquete principal; hay 3 advertencias preexistentes en dependencia local `fiber-rs` (`objetivos_store.rs`, `agents.rs`, `misiones_activas.rs`). No equivale a un workspace limpio con `-D warnings`. |
| `cargo test --locked` en `prototipo/fiber-rs` | 133 pruebas pasan (107 biblioteca, 1 binario, 25 integración); 0 fallan. |
| `cargo clippy --locked --all-targets` en `prototipo/fiber-rs` | Sale 0 con 5 advertencias: las 3 anteriores y 2 en `isolation/windows.rs` (documentación y asignación posterior a `Default`). |
| `bun test` en `prototipo` | 168 pasan, 0 fallan, 28 archivos. |
| `bun x --bun svelte-check --tsconfig ./tsconfig.json` | 0 errores, 0 advertencias. `bunx` no está en PATH en este host. |
| `bun run check` | Falla en el límite preexistente de 950 líneas: `Escucha.svelte` tiene 1839 y `EscuchaPublico.svelte` 1442. No llega a ejecutar `bunx` por ese fallo. |
| `bun run build` | Pasa; Vite avisa de un chunk mayor de 500 kB. |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` en `navegador` | Pasan; crate de reserva sin lógica ni pruebas. Confirman solo que el scaffold compila. |
| `cargo build --release --locked` en `prototipo/src-tauri` | Pasa en 2 min 36 s. `castor.exe`: 7,615,488 bytes (7.26 MiB); SHA-256 `49D01BCCA73F15FDB75D2045B4023B60AA486E1491C1377D390F65E9C3D92F09`. |

## Método de medición Windows

El script `medir-base-windows.ps1` arranca el `castor.exe` release local cinco
veces con `WEBVIEW2_USER_DATA_FOLDER` distinto en `work/p01-webview/` para
impedir que comparta el proceso WebView2 de otra instalación. Comprueba que
WebView2 aparezca como hijo del nuevo proceso; si no, rechaza la corrida.
Detecta el primer `MainWindowHandle` como tiempo de arranque, espera
60 s desde lanzamiento, obtiene árbol de procesos por PID padre y registra
`PrivateMemorySize64`, Working Set y hilos por proceso. Tras 10 s calcula CPU
de reposo como diferencia de tiempo de procesador / (10 s × 12 procesadores
lógicos) × 100. Cada corrida termina **solo** el proceso lanzado y sus hijos.
La suma de Private Bytes evita contar páginas compartidas como si fueran
privadas; la suma de Working Set es auxiliar y puede duplicar páginas
compartidas. Se conserva el desglose por PID, hash SHA-256 y JSON bruto.

```powershell
cd prototipo/src-tauri
cargo build --release --locked
cd ../..
pwsh -File docs/navegador/medir-base-windows.ps1
```

Escenario: host Quimera en su pantalla inicial, sin iniciar sesión ni abrir el
navegador; ventana configurada a 1440×900. La instalación anterior de Quimera
seguía abierta, pero su perfil WebView2 era distinto y sus procesos no entran
en las sumas. Un ensayo preliminar sin perfil aislado se descartó porque
WebView2 reutilizó procesos de esa instalación. No se presupone que el primer HWND
sea una pantalla lista para interactuar. Se anota si otra instancia de Quimera
seguía abierta, la caché del sistema no se purga y la carga de otros procesos
no se controla. Por eso los resultados describen **esta PC y este escenario**.

## Resultados release Windows

**Medido:** cinco corridas del release `d22897f` con 7 procesos en cada una
(Quimera + 6 WebView2). JSON bruto: `mediciones-base-windows.json`. La mediana
es el tercer valor ordenado; dispersión es mínimo–máximo, sin descartar
ninguna corrida.

| Métrica | Corridas 1–5 | Mediana | Mín–máx |
| --- | --- | ---: | ---: |
| Arranque hasta primera ventana (ms) | 163, 121, 122, 118, 128 | 122 | 118–163 |
| Private Bytes, árbol (MiB) a 60 s | 151.46, 150.00, 154.74, 157.33, 152.89 | 152.89 | 150.00–157.33 |
| Working Set sumado, árbol (MiB) a 60 s | 329.05, 326.81, 333.08, 340.64, 339.59 | 333.08 | 326.81–340.64 |
| CPU reposo, % de capacidad total durante 10 s | 0.09, 0.08, 0.13, 0.12, 0.20 | 0.12 | 0.08–0.20 |
| Hilos, árbol a 60 s | 178, 178, 177, 185, 189 | 178 | 177–189 |
| Tamaño `castor.exe` release | Una compilación: 7.26 MiB | No aplica | No aplica |

**Interpretación limitada:** el host Tauri vacío ya supera 150 MiB de
Private Bytes en la mediana. La meta de menos de 150 MB se formuló para un
navegador independiente con artículo ligero, de modo que esta cifra no mide
el navegador futuro ni prueba que la meta sea imposible para el host nativo.
La suma de Working Set no representa RAM física exclusiva. No se midió
"tiempo listo para usar" ni latencia hasta que Svelte termina de renderizar.

No medido en P01: macOS, host nativo, feature `navegador` apagada/encendida,
una página cargada, pico de memoria, 100 recargas e instalador. Esas etapas
requieren el host y el motor posteriores; P01 no las simula.

## Presupuestos para pasos siguientes

**Objetivos de diseño, no resultados:** se expresan en Private Bytes a 60 s,
mediana de cinco corridas bajo el mismo escenario. La referencia de 150 MB
decimales equivale a 143.05 MiB. Este reparto se revisa con la línea base
nativa de P01N antes de empezar el motor; un incumplimiento exige medida y
decisión, no cambiar retrospectivamente las cifras de P01.

| Escenario futuro | Objetivo provisional | Estado |
| --- | ---: | --- |
| Quimera nativo sin feature | ≤100 MiB | No medido; deja margen para el navegador. |
| Feature compilada, sin pestaña | ≤5 MiB de incremento sobre base nativa | No medido; inicialización perezosa obligatoria. |
| Artículo ligero cargado, una pestaña | ≤35 MiB de incremento sobre feature sin pestaña; total ≤140 MiB | No medido; conserva ~3 MiB bajo 150 MB decimales. |

La feature desactivada no debe crear tareas, temporizadores ni hilos del motor.
Ningún componente nuevo puede mantener cachés/colas sin tamaño máximo. P01N
medirá el delta de arranque y CPU del host nativo antes de fijar umbrales para
ellos. Estos objetivos pueden resultar demasiado estrictos para Quimera
integrado y se reportará el resultado real aunque no se cumplan.
