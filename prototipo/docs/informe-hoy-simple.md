# Informe: Hoy simple, proyectos y cuotas

## Resumen

1. Se implementó en `fiber-rs` (`hoy_resumen.rs` y `hoy_resumen/razon.rs`) la razón concreta y determinista por proyecto a partir de los datos ya guardados en cada fase (cantidad de pruebas fallidas, error de compilación, dependencias faltantes, auditoría incompleta, pausa por cuota con hora de regreso y respaldo «Revisá la fase para ver el detalle»), junto con su única acción recomendada (`Ir a la fase`, `Reanudar`, `Volver a auditar`, `Abrir` o `Ver recorrido`).
2. Se agregó en `src-tauri/src/cuotas/resumen.rs` el resumen de cuotas por cuenta reutilizando `src-tauri/src/cuotas.rs` y su caché, entregando proveedor, cuenta, porcentaje disponible de sesión, hora de reinicio, porcentaje semanal cuando existe y tono de color (`rojo` < 15 %, `ámbar` < 40 %, `verde` resto), expuesto mediante los comandos Tauri de solo lectura `resumen_hoy_proyectos` y `cuotas_resumen_hoy`.
3. Se simplificó `Hoy.svelte` a un encabezado (`<Orbe>`, saludo y línea de estado con `brilloLinea`) y dos secciones: cuadrícula bento de 3 columnas para **Proyectos** (con `TarjetaPlanVivo` quieta en 2×2 cuando hay fase en curso, o «Qué sigue» en 2 columnas con Nuevo proyecto) y **Cuotas** (`CuotasHoySimple.svelte`, tarjetas con `anilloProgreso`, `contar` y consumo del día en dos decimales: «hoy ≈ USD 7,42»).
4. Se eliminó todo border glow fuera del Lienzo: se retiró `<HazBorde>` de `TarjetaPlanVivo.svelte`, se convirtió `BotonBrillo.svelte` a su versión quieta con tokens de Quimera, se agregó la prueba de regresión `sinBordeBrillo.test.ts` y se documentó en `docs/catalogo-movimiento.md` la nota «No usar en pantallas nuevas: decisión de Jared, 2026-12-16».
5. Todas las fases quedaron verificadas y con su commit individual en `gravity/hoy-plan-vivo` sin push, sin dependencias JS nuevas, sin tocar el Lienzo ni la barra inferior, y aumentando el conteo total de pruebas en todas las suites.

## Conteos de pruebas antes y después

| Suite | Línea base | Fase A | Fase B | Fase C (Final) | Delta vs base |
| --- | ---: | ---: | ---: | ---: | ---: |
| `bun test` | 1215 pass · 12 fail | 1215 pass · 12 fail | 1221 pass · 12 fail | **1222 pass** · 12 fail | **+7 pass** |
| `svelte-check` | 0 errores · 0 avisos | 0 errores · 0 avisos | 0 errores · 0 avisos | **0 errores · 0 avisos** | = |
| `bun scripts/lineas.ts` (>950 líneas) | 3 preexistentes | 3 preexistentes | 3 preexistentes | **3 preexistentes** (0 nuevos) | = |
| `fiber-rs` (`--lib`) | 754 pass · 0 fail · 16 ign | **761 pass** · 0 fail · 16 ign | 761 pass · 0 fail · 16 ign | **761 pass** · 0 fail · 16 ign | **+7 pass** |
| `src-tauri` (`cargo test --offline`) | 262 pass · 1 fail · 2 ign | **265 pass** · 1 fail · 2 ign | 265 pass · 1 fail · 2 ign | **265 pass** · 1 fail · 2 ign | **+3 pass** |
| `bun run build` (Vite) | — | — | OK (1,57 s) | **OK (1,51 s)** | verificado |

### Fallos preexistentes observados (no tocados)

- **`bun test` (12 fail):** `patronColor.test.ts` (2 — al convertir `BotonBrillo.svelte` a tokens, en la prueba de literales quedó únicamente `CargadorTetris.svelte`, más la tabla histórica de tokens de superficies), `glass.test.ts` (2), `paleta.test.ts` (7), `rankings.test.ts` (1, formato `a. m.`).
- **`bun scripts/lineas.ts` (3 archivos preexistentes de `fiber-rs`, `bun run check` falla por ellos):** `fiber-rs/src/arranque_proyecto.rs` (961), `fiber-rs/src/proveedor_real.rs` (960), `fiber-rs/src/mission_orchestration.rs` (952). Ningún archivo nuevo o editado supera las 950 líneas.
- **`src-tauri` (1 fail):** `coordinador_alcance::tests::no_propone_node_ni_comandos_vacios`.

## Archivos tocados

### Fase A — Datos en Rust (`9ab9c596`)
- `prototipo/fiber-rs/src/hoy_resumen.rs` (nuevo)
- `prototipo/fiber-rs/src/hoy_resumen/razon.rs` (nuevo)
- `prototipo/fiber-rs/src/hoy_resumen/tests.rs` (nuevo)
- `prototipo/fiber-rs/src/lib.rs`
- `prototipo/fiber-rs/src/cuota_espera.rs`
- `prototipo/src-tauri/src/cuotas/codex.rs`
- `prototipo/src-tauri/src/cuotas/resumen.rs` (nuevo)
- `prototipo/src-tauri/src/cuotas.rs`
- `prototipo/src-tauri/src/plan_vivo.rs`
- `prototipo/src-tauri/src/lib.rs`

### Fase B — Hoy simple en Svelte (`ee6db3b3`)
- `prototipo/src/lib/servicios/planVivo.ts`
- `prototipo/src/lib/modulos/hoy/resumenHoy.svelte.ts` (nuevo)
- `prototipo/src/lib/modulos/hoy/hoySimpleModelo.ts` (nuevo)
- `prototipo/src/lib/modulos/hoy/hoySimpleModelo.test.ts` (nuevo)
- `prototipo/src/lib/modulos/hoy/CuotasHoySimple.svelte` (nuevo)
- `prototipo/src/lib/modulos/hoy/TarjetaPlanVivo.svelte`
- `prototipo/src/lib/modulos/hoy/Hoy.svelte`

### Fase C — Sin border glow e informe
- `prototipo/src/lib/ui/BotonBrillo.svelte`
- `prototipo/src/lib/ui/movimiento/bordeBrillo.ts`
- `prototipo/src/lib/ui/sinBordeBrillo.test.ts` (nuevo)
- `prototipo/docs/catalogo-movimiento.md`
- `prototipo/docs/informe-hoy-simple.md` (nuevo)

## Qué se sacó de Hoy y dónde sigue disponible

No se borró ningún módulo compartido ni utilizado por otras vistas o pruebas (`ProyectosHoy.svelte`, `RecursosHoy.svelte`, `AvanceHoy.svelte` y `planVivoHoyModelo.ts` se conservan intactos; simplemente dejaron de mostrarse en `Hoy.svelte`):

| Retirado de Hoy | Dónde sigue disponible |
| --- | --- |
| Tres tarjetas de cifras del encabezado | La barra inferior conserva verificadas hoy, consumo y cuota más baja; el detalle sigue en **Consumo** y **Cuotas**. |
| Lista aparte «Necesita de vos» | Ahora vive integrada en cada tarjeta de **Proyectos** (ordenadas primero, con razón concreta, píldora y acción única) y en el contador a la derecha del título. |
| «Tu día» (línea de tiempo agrupada) | En la vista **Actividad** (desde la barra lateral / navegación). |
| «Próximo» (reinicios y automatizaciones) | Los reinicios de cuota aparecen directamente en cada tarjeta de **Cuotas** en Hoy; el calendario completo sigue en **Automatizaciones** y **Cuotas**. |
| Gráfico de consumo por hora | En **Consumo** (accesible con un clic desde la línea «hoy ≈ USD …» en la cabecera de Cuotas o desde la barra lateral). |
| «Verificadas hace poco» | En la vista de **Actividad**, en la barra inferior y dentro de **Fases** de cada proyecto. |
| «Proyectos terminados» | Cada proyecto terminado aparece en la cuadrícula **Proyectos** con píldora verde «Terminado» y su acción «Ver recorrido». |
| Fila de botones de acceso rápido | «Nuevo proyecto» quedó en la tarjeta **Qué sigue** y con el atajo `⇧⌘N`; **Conversar**, **Navegador** e importar desde GitHub siguen en la barra lateral y en la paleta de comandos. |

## Lo que no se pudo probar y por qué

- **Inspección visual interactiva en WebKit / `tauri dev`:** la instancia de prueba abierta por Jared se recarga sola con los cambios, pero desde esta sesión de terminal no hay acceso visual a la ventana de escritorio para comprobar píxel a píxel el bento en distintos anchos, el hover de `superficieHover`, los anillos `anilloProgreso` ni el modo de movimiento reducido en WebKit real.
- **Consulta en vivo contra los CLIs de Codex, Claude y Gravity desde `cuotas_resumen_hoy`:** depende de sesiones locales activas en cada proveedor; se verificó la lógica de resumen, ventanas vigentes/vencidas, 0 %, sin dato, sesión + semana y umbrales de color con pruebas unitarias deterministas en `src-tauri/src/cuotas/resumen.rs` y `hoySimpleModelo.test.ts`.
- **Pruebas ignoradas por entorno/sandbox en `fiber-rs` (16) y `src-tauri` (2):** requieren Seatbelt no anidado, red o almacén real y permanecieron intactas.

## Actualización: íconos de agentes en las cuotas de Hoy

Se agregó el componente reutilizable `prototipo/src/lib/ui/IconoAgente.svelte` (junto con `prototipo/src/lib/ui/iconoAgenteModelo.ts` y `prototipo/src/lib/ui/IconoAgente.test.ts`) y se integró únicamente en `prototipo/src/lib/modulos/hoy/CuotasHoySimple.svelte` junto al nombre del agente en cada tarjeta de cuota, usando `currentColor` sobre `--txt2`, tamaño 16 px y `aria-hidden="true"`.

- **Marcas incluidas (SVG en línea, un solo color `currentColor`, sin degradados ni sombras):**
  - **Codex:** flor hexagonal de OpenAI (`viewBox="-1.6 -1.6 27.2 27.2"`).
  - **Claude:** destello/estrella de Claude (Anthropic) (`viewBox="-2.45 -3.35 40 40"`).
  - **Gravity / Antigravity:** arco abierto en «A» sin barra horizontal de Google Antigravity (`viewBox="0 0 24 24"`, redibujado a mano en monocromo para 16 px; conviene que Jared lo revise visualmente en la ventana abierta de `tauri dev` para confirmar las proporciones).
  - **Genérico:** silueta neutra de agente con trazo de `1.75` acorde al set de `Icono.svelte` (`viewBox="0 0 24 24"`) para proveedores desconocidos.

### Conteos de verificación (íconos de agentes)

| Suite | Base previa (Fase C) | Después de íconos de agentes | Delta |
| --- | ---: | ---: | ---: |
| `bun test` | 1222 pass · 12 fail | **1225 pass** · 12 fail | **+3 pass** |
| `svelte-check` | 0 errores · 0 avisos | **0 errores · 0 avisos** | = |
| `bun scripts/lineas.ts` (>950 líneas) | 3 preexistentes | **3 preexistentes** (0 nuevos) | = |
| `bun run build` (Vite) | OK (1,51 s) | **OK (1,54 s)** | verificado |

