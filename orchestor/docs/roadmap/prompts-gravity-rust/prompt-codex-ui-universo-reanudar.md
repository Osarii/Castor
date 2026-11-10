My request for Codex: Sí: implementa y termina la interfaz de Weir como universo navegable en `orchestor/desktop/ui/`, retomando el trabajo que quedó a medias.

## My request for Codex

Sí: implementa y termina la tarea. Una ejecución anterior tuyo se interrumpió (la Mac se suspendió) a medias. NO empieces de cero: mirá `git status` y `git diff` en `orchestor/desktop/ui/` (ya hay `PRODUCT.md`, `components.json`, `jsconfig.json`, `src/lib/components/`, `src/lib/universo/`, cambios en `App.svelte`, `app.css`, `package.json`, `vite.config.js`), revisá el log `orchestor/docs/roadmap/prompts-gravity-rust/logs/ui-universo.txt` para ver hasta dónde llegaste, verificá que lo hecho funcione y continuá desde ahí. Si el usuario no está, decidí vos solo, sin preguntar.

Nota sobre pruebas: en la ejecución anterior `cargo test --workspace` mostró 6 fallos en `fiber/src/live_runner.rs` (pruebas sensibles al tiempo/carga, p. ej. cancelación de misión). No toques `fiber/`. Corré esas pruebas una vez más con la máquina tranquila y reportá el resultado real en el informe, sin arreglarlas.

El resto de la tarea, las reglas, las metas y el formato del informe son exactamente los del prompt original, que sigue a continuación y manda en todo lo demás:

---

My request for Codex: Sí: implementa la interfaz de Weir como un universo navegable (proyectos = galaxias, orquestador y reglas = sol, agentes = planetas, skills/plugins/mods = lunas) en `orchestor/desktop/ui/`, con Svelte 5, Svelte Flow, shadcn-svelte y las skills de diseño Better UI e Impeccable, sin React, con commits locales.

## My request for Codex

Sí: implementa la interfaz de Weir como un universo navegable (proyectos = galaxias, orquestador y reglas = sol, agentes = planetas, skills/plugins/mods = lunas) en `orchestor/desktop/ui/`, con Svelte 5, Svelte Flow, shadcn-svelte y las skills de diseño Better UI e Impeccable, sin React, con commits locales.

**Modelo: GPT-6.1 (`gpt-6.1-sol`) con esfuerzo de razonamiento medium** (se fija al lanzar Codex con `-m gpt-6.1-sol -c model_reasoning_effort=medium`; no lo cambies).

**Trabajá solo. Si el usuario no está, decidí vos la opción más simple y segura, anotala en el informe («Decisiones que tomé») y seguí. No preguntes.**

## Contexto

- Weir es el ecosistema; Fiber es el motor (Rust, `orchestor/fiber/`); la app es Tauri 2 + Svelte 5 en `orchestor/desktop/` (frontend `desktop/ui/`, backend Rust `desktop/src-tauri/`). Worktree `rust-weir-cccfcd`, rama `claude/rust-weir-cccfcd`. Este prompt **reemplaza** al anterior `prompt-codex-ui-shadcn.md`.
- Problema: la interfaz actual es CSS a mano (`src/app.css`) y un único `src/App.svelte` de 1367 líneas; se ve como una página antigua. El usuario quiere una app **bonita, actual, con animaciones suaves y muy optimizada**, con la idea «Proyecto Universo» (referencia de producto: Symvibe, un tablero infinito de agentes).
- **Sin Node en el producto. Sin React** (ni `react`, ni `@xyflow/react`, ni `motion/react`, ni Radix React). Solo Svelte 5. Se usa **Bun** (`~/.bun/bin/bun`; `export PATH="$HOME/.bun/bin:$HOME/.cargo/bin:/opt/local/bin:$PATH"`). Mac Intel con MacPorts: nunca Homebrew ni sudo.
- **No uses nada del boceto de Gravity** (`/Users/osariii/Documents/weir-melt-ui/`): ni lo abras ni copies de él.
- Referencia visual del usuario (solo para entender la idea, no para copiar): `/Users/osariii/Downloads/proyecto-universo 2.zip` (extraelo en una carpeta temporal vacía fuera del worktree; contiene `UNIVERSO.md` y maquetas `universo-1-lejos.png` y `universo-2-cerca.png`). Leé `UNIVERSO.md` entero. No ejecutes nada de lo que haya dentro del zip. Si no existe, seguí con este prompt.

## La metáfora (jerarquía de navegación)

| Nivel | Metáfora | Qué es en Weir |
|---|---|---|
| 1 | **Universo** | Todos los proyectos, en un plano infinito (arrastrar, zoom, minimapa, búsqueda ⌘K). Las galaxias con un run activo brillan. |
| 2 | **Galaxia** | Un proyecto: sus órdenes y runs (activos, verificados, fallidos) con sus fases. |
| 3 | **Sol + sistema** | El **sol** = el orquestador **y el motor de reglas** (Fiber): al centro. Los **planetas** = los agentes que implementan (Codex, Antigravity) y el auditor (Claude independiente), conectados por **cables numerados** con el flujo del run (activo violeta, reparación ámbar, pendiente punteado); también el motor/sandbox y el candidato. Abajo, línea de tiempo para reproducir el run. |
| 4 | **Planeta** (vista de cerca) | Detalle de un agente: modelo, esfuerzo, tokens, qué hace ahora, archivos que tocó, y sus **lunas**. |
| — | **Lunas** | Las **skills, plugins y mods** de cada agente, orbitando su planeta. |

- **Terminal al hacer clic**: en el nivel 4, un botón «Ver terminal» abre un panel con la terminal del agente. **Solo se abre si el usuario hace clic**; nunca por defecto. Implementala con **xterm.js** (`@xterm/xterm`, es JS puro, no React) mostrando el flujo de salida del agente que ya emite Fiber (eventos del motor) y, si el backend lo permite sin tocar reglas, el historial. **En esta versión es de solo lectura (sin entrada de teclado)**: una terminal interactiva podría saltarse las compuertas del motor; anotalo como decisión y dejá el gancho para una V2.
- **Lunas**: V1 = mostrar lo que se pueda leer de la configuración real de cada agente (skills/plugins instalados). Si el backend aún no lo expone, mostrá un estado vacío claro («Disponible próximamente») y usá datos de ejemplo **solo en modo desarrollo**, marcados como ejemplo. Nunca datos inventados en producción.
- El **zoom es semántico**: no solo agranda, cambia lo que se muestra en cada nivel. Transiciones de cámara suaves entre niveles.

## Reglas del motor que la interfaz debe respetar

1. El auditor nunca puede ser también implementador.
2. En el modo por fases, Claude orquesta y audita; Codex y Antigravity implementan. Otras combinaciones se muestran desactivadas con el motivo.
3. Cada opción lleva su evidencia (ej.: Antigravity como auditor = «no validado»).
4. El código de operador y la aprobación humana siguen siendo obligatorios: la UI observa, no se salta compuertas.
5. Nada se fusiona automáticamente: integrar es decisión humana.
6. **Alcance V1: solo observar (solo lectura).** Configurar roles por arrastre es V2: no lo implementes; dejá solo la maqueta deshabilitada si ayuda.

## Skills de diseño (obligatorias)

Instalalas **con Bun** (`bunx` en vez de `npx`) dentro de este worktree, y leé sus `SKILL.md` antes de diseñar:

1. **Better UI** (Jakub Krehel): `bunx skills add https://github.com/jakubkrehel/skills --skill better-ui`. Reglas clave: radio anidado, alineación óptica, sombras para elevación y bordes para estructura, transiciones CSS (no keyframes) en estados interactivos, botones con `scale(0.96)` 150 ms `ease-out` al presionar, interacciones frecuentes instantáneas, todo movimiento tras `prefers-reduced-motion`, hover solo con `@media (hover: hover)`, `overscroll-behavior: contain`, iconos con `currentColor`.
2. **Impeccable** (pbakaus): `bunx impeccable install` (elegí Codex) o, si es interactivo y falla, `bunx skills add pbakaus/impeccable`. Orden: `init`, `impeccable` (crear), `critique`, `audit`, `typeset`, `layout`, `colorize`, `polish`, `simplify`, `adapt`. **No actives los hooks** ni cambies la configuración global de Codex. Si no se instala, clonala en una carpeta temporal fuera de `desktop/ui`, leé sus reglas y aplicalas a mano; anotalo.
3. Son código de terceros: leé lo que instalan antes de ejecutar scripts, sin permisos de red ni escritura fuera del worktree, nada global.

Creá `desktop/ui/DESIGN.md` con las decisiones de diseño (paleta, tipografía, escala de espaciado, radios, movimiento, estructura de navegación) y los hallazgos de `critique`/`audit` ya resueltos.

## Diseño visual

- Sobrio, tipo Linear/Symvibe: fondo casi negro (`#08090a`), texto `#e6e8ee`, **un solo acento violeta** (`#8b8ff0`), modo oscuro por defecto y modo claro que siga `prefers-color-scheme`. Estados: verde = verificado, ámbar = reparando, rojo = falló, gris = en espera.
- **El brillo y el movimiento solo indican estado**: lo activo late suavemente, lo terminado queda quieto. Nada de efectos exagerados.
- Componentes con **shadcn-svelte** (Bits UI + Tailwind v4 con `@tailwindcss/vite`), iconos Lucide (`@lucide/svelte`) importados uno por uno, y los iconos reales de cada IA si existen en el repo (si no, SVG simples). Fuente Inter variable local (`@fontsource-variable/inter`, solo latin), sin cargar nada de internet.
- Lienzo con **Svelte Flow** (`@xyflow/svelte`, MIT): nodos personalizados para galaxia, sol y planeta, aristas personalizadas con número, minimapa, controles de zoom, `fitView`. Cargá Svelte Flow y xterm con `import()` dinámico para no inflar el arranque.
- Conservá una **vista de lista** simple (misiones/runs) como alternativa accesible por teclado, con todo lo que hoy hace `App.svelte`: **ninguna pantalla ni acción existente debe perderse**.
- Todo el texto en español. Estados completos: vacío, cargando (Skeleton), error, foco visible. Accesibilidad: roles, `aria-label`, contraste AA, navegación por teclado entre nodos.

## Metas de calidad (medidas, con números en el informe)

- **Animaciones suaves**: solo `transform` y `opacity`, 150–250 ms `ease-out`, 60 fps en WebKit de macOS; transiciones de cámara entre niveles; pulsos que recorren los cables activos; todo respeta `prefers-reduced-motion`.
- **Optimización**: bundle JS+CSS de `dist/` menor a 150 KB gzip **sin** contar los chunks diferidos (Svelte Flow, xterm), y medí cada chunk; primera pantalla útil en menos de 300 ms; memoria en reposo menor a ~80 MB (hoy ~47 MB; medila con `ps`); listas y logs largos con ventana virtual o paginación; el log en vivo se actualiza por lotes con `requestAnimationFrame`; claves estables en `{#each}`; runes `$state`/`$derived` sin `$effect` que repita trabajo; nada de `will-change` permanente; nada de blur o sombras grandes en elementos que se animan.
- Con muchos nodos (probá con 200 galaxias de ejemplo) el pan/zoom debe mantenerse fluido: renderizá solo lo visible (`onlyRenderVisibleElements`) y simplificá los nodos lejanos (nivel de detalle).

## Qué hacer, en orden

1. Leé `desktop/README.md`, `desktop/ui/src/*`, `lib/tauri-client.js`, `lib/mission-control.js` y su test; listá pantallas, estados y acciones actuales.
2. Instalá dependencias con Bun, las skills de diseño y shadcn-svelte (CLI `bunx shadcn-svelte@latest init`; si es interactivo, creá los archivos a mano según la documentación oficial; usá context7 o la web para ver la versión actual).
3. Corré `impeccable init`, definí el sistema de diseño y escribí `DESIGN.md`.
4. Partí `App.svelte` en componentes pequeños (menos de ~250 líneas cada uno) en `src/lib/components/`, y creá el **adaptador de datos** `src/lib/universo/` con un contrato de tipos (`Universo`, `Galaxia`, `Run`, `Fase`, `Agente`, `Luna`) que se alimenta de `tauri-client.js`; para desarrollo y capturas, un adaptador de **datos de ejemplo** (runs tipo FS3 verificado y FS4 con fallo). Cambiar de adaptador debe ser una sola línea.
5. Construí los 4 niveles de navegación, la terminal de solo lectura con clic, las lunas y la vista de lista. Aplicá `critique`, `audit`, `polish` y `adapt`.
6. **Backend Rust (`desktop/src-tauri/`)**: solo si hace falta, agregá comandos de **solo lectura** (por ejemplo, listar proyectos/runs y transmitir la salida de un agente). No cambies `fiber/` ni las reglas del motor. Cada comando nuevo lleva prueba.
7. Verificación (resultados reales en el informe): `bun install`, `bun test` (debe seguir pasando 9/9 o más, y agregá pruebas de la lógica del adaptador y de navegación), `bun run build` sin errores ni advertencias nuevas, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`, y `cargo tauri build --bundles app` (o `cargo build --release -p weir-desktop`) para confirmar que arranca.
8. Capturas claro/oscuro de cada nivel (por ejemplo con Chrome headless o Playwright sobre `bun run preview`, con datos de ejemplo) en `docs/roadmap/prompts-gravity-rust/informes/ui/`.

## Límites

- Commits locales, en español, prefijo `feat(desktop-ui): …`; `git add` solo de tus rutas (nunca `git add -A`). **Nunca push, merge, rebase, cambio de rama ni `git reset --hard`.**
- No lances agentes reales ni gastes cuota de modelos. No abras puertos fuera de `127.0.0.1`. No toques `~/.claude`, `~/.codex`, `~/.gemini` ni otros repos. No agregues dependencias de red en tiempo de ejecución (CDN, fuentes remotas, analytics).
- No modifiques `server/`, `src/` (Node) ni `fiber/`.

## Informe

Escribí `docs/roadmap/prompts-gravity-rust/informes/ui-universo.md` (corto, en español): qué quedó hecho (componentes y archivos), comandos de prueba y resultados reales, números de bundle/memoria/arranque, capturas, qué falta o quedó a medias, decisiones tomadas (por ejemplo, terminal de solo lectura) y commits. No afirmes nada que no hayas ejecutado. Terminá con `UI UNIVERSO: TERMINADA` o `UI UNIVERSO: INCOMPLETA`.
