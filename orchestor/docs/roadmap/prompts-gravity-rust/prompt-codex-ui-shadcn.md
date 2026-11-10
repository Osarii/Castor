My request for Codex: Sí: implementa el rediseño completo de la interfaz de Weir en `orchestor/desktop/ui/` usando las skills de diseño Better UI e Impeccable, con shadcn-svelte, Tailwind y Lucide (Svelte 5, sin React), dividiendo `App.svelte` en componentes, sin cambiar la lógica ni la API con Tauri, con commits locales.

## My request for Codex

Sí: implementa el rediseño completo de la interfaz de Weir en `orchestor/desktop/ui/` usando las skills de diseño Better UI e Impeccable, con shadcn-svelte, Tailwind y Lucide (Svelte 5, sin React), dividiendo `App.svelte` en componentes, sin cambiar la lógica ni la API con Tauri, con commits locales.

**Trabajá solo. Si el usuario no está, decidí vos la opción más simple y segura, anotala en el informe («Decisiones que tomé») y seguí. No preguntes.**

## Contexto

- Weir es el ecosistema; Fiber es el motor (Rust, `orchestor/fiber/`); la app es Tauri 2 + Svelte 5 en `orchestor/desktop/` (frontend en `desktop/ui/`, backend Rust en `desktop/src-tauri/`). Estás en el worktree `rust-weir-cccfcd`, rama `claude/rust-weir-cccfcd`.
- Problema: la interfaz actual es CSS a mano (`src/app.css`, 557 líneas) y un único `src/App.svelte` de 1367 líneas; se ve como una página antigua. Hay que modernizarla.
- **Sin Node en el producto.** Se usa **Bun** (`~/.bun/bin/bun`; exportá `PATH="$HOME/.bun/bin:$HOME/.cargo/bin:/opt/local/bin:$PATH"`). Mac Intel con MacPorts: nunca Homebrew ni sudo.
- **No uses nada del boceto de Gravity** (`/Users/osariii/Documents/weir-melt-ui/`): ni lo abras ni copies de él (ni estructura, ni colores, ni Melt UI). El diseño lo creás vos de cero, guiado por las dos skills de diseño de abajo.
- **Sin React** ni ninguna dependencia de React (ni `react`, ni `motion/react`, ni Radix React). Solo Svelte 5. Para animaciones usá CSS (transiciones) o `svelte/transition`/`svelte/motion`.

## Skills de diseño (el usuario las eligió; son obligatorias)

Instalalas **con Bun** (`bunx` en lugar de `npx`), dentro de este worktree, y leé sus archivos `SKILL.md` y referencias antes de diseñar:

1. **Better UI** (Jakub Krehel): `bunx skills add https://github.com/jakubkrehel/skills --skill better-ui`. Reglas clave: radio anidado (externo = interno + padding + borde), alineación óptica, sombras para elevación y bordes para estructura, outline de 1px en imágenes, transiciones CSS (no keyframes) en estados interactivos, botones con `scale(0.96)` en 150 ms `ease-out` al presionar (los deshabilitados no escalan), interacciones frecuentes instantáneas, todo movimiento tras `prefers-reduced-motion`, hover solo con `@media (hover: hover)`, `overscroll-behavior: contain` en overlays, iconos con `currentColor` y trazo acorde al texto.
2. **Impeccable** (pbakaus): `bunx impeccable install` (elegí Codex) o, si falla por ser interactivo, `bunx skills add pbakaus/impeccable`. Usala así, en este orden: `init` (contexto de diseño del proyecto), `impeccable` (crear/rediseñar la interfaz), `critique`, `audit`, `typeset`, `layout`, `colorize`, `polish`, `distill`/`simplify` y `adapt`. **No actives los hooks** (`hooks on`) ni cambies configuración global de Codex; usá las skills solo leyendo sus instrucciones. Si alguna skill no se puede instalar, descargá su repositorio (`git clone` en una carpeta temporal, no dentro de `desktop/ui`), leé sus reglas y aplicalas a mano; anotalo en el informe.
3. Las skills son código de terceros: leé lo que instalan antes de ejecutar scripts, no des permisos de red ni de escritura fuera del worktree, y no instales nada globalmente.

Creá en `desktop/ui/` un `DESIGN.md` corto con las decisiones de diseño (paleta, tipografía, escala de espaciado, radios, movimiento, estructura de navegación) y los hallazgos de `critique`/`audit` ya resueltos.

## Metas de calidad (el usuario las pidió expresamente)

El usuario quiere una interfaz **bonita, actual, con animaciones suaves y muy bien optimizada**. Esto es un requisito, no un adorno:

- **Animaciones suaves**: transiciones entre vistas (fade + desplazamiento corto), entrada escalonada de listas solo al cargar, tarjetas y botones con respuesta táctil, estados de carga con skeletons, cambios de estado de misión animados (por ejemplo, la insignia y la barra de progreso). Solo animá `transform` y `opacity` (nunca `width`, `height`, `top`, `left`); duraciones 150–250 ms con `ease-out`; interacciones frecuentes instantáneas; todo respeta `prefers-reduced-motion`. Usá `svelte/transition`, `svelte/animate` (flip) y `svelte/motion`; si hace falta, View Transitions API con fallback. Objetivo: 60 fps sin tirones en el WebKit de macOS.
- **Aspecto actual**: capas con sombras sutiles y bordes finos, radios anidados coherentes, buena jerarquía tipográfica, números tabulares en métricas, iconos Lucide coherentes, estados vacíos con ilustración sencilla en SVG inline. Nada de gradientes chillones ni «AI slop» (Impeccable lo detecta).
- **Optimización (con números, medidos y anotados en el informe)**:
  - Bundle JS+CSS de `dist/` comprimido (gzip) menor a 150 KB en total, sin contar la fuente. Medilo con `bun run build` y `gzip -c`.
  - Cero dependencias innecesarias; importá iconos uno por uno (sin importar el paquete entero); Tailwind purgado; sin librerías de animación externas.
  - Fuente variable Inter solo con los subconjuntos y pesos usados (latin), `font-display: swap`.
  - Listas largas (eventos, logs) con ventana virtual o paginación; el log en vivo no debe re-renderizar todo en cada evento (actualizaciones por lotes con `requestAnimationFrame`, claves estables en los `{#each}`).
  - Estado reactivo fino (runes `$state`/`$derived`), sin `$effect` que dispare trabajo repetido; sin timers ni listeners sin limpiar.
  - Carga diferida (`import()` dinámico) de las vistas pesadas; arranque de la app a primera pantalla útil en menos de 300 ms en esta Mac.
  - Sin layout thrash ni sombras/blur enormes en elementos grandes que se animan; `will-change` solo durante la animación.
  - Memoria: la app abierta y en reposo no debe pasar de ~80 MB (hoy usa ~47 MB); medila con `ps` y anotala.

## Qué hacer

1. Lee `desktop/README.md`, `desktop/ui/src/App.svelte`, `app.css`, `lib/tauri-client.js`, `lib/mission-control.js` y su test. Anotá qué pantallas, estados y acciones existen: **todas deben seguir existiendo y funcionando igual**.
2. Instalá con Bun, en `desktop/ui/`: Tailwind CSS (v4 con `@tailwindcss/vite`), `bits-ui`, `shadcn-svelte` (inicializá con su CLI vía `bunx shadcn-svelte@latest init`, y agregá los componentes que necesites: button, card, badge, tabs, dialog, input, textarea, select, scroll-area, separator, tooltip, table, skeleton, alert, sonner o toast si existe), `lucide-svelte` o `@lucide/svelte`, y `clsx`/`tailwind-merge`. Si el CLI interactivo no funciona sin terminal, creá los archivos de componentes a mano siguiendo la documentación oficial (usá context7 o la web para ver la versión actual).
3. Sistema de diseño en variables CSS de shadcn (`--background`, `--foreground`, `--primary`, `--muted`, `--border`, `--radius`, etc.), con **modo claro y oscuro** que siga `prefers-color-scheme`. Estilo: sobrio y moderno (neutros zinc/slate, un solo acento azul-índigo, radio 0.5rem, sombras sutiles, transiciones de 150 ms). Tipografía Inter o Geist **instalada como paquete local** (`@fontsource-variable/inter`), sin cargar nada de internet: la app es de escritorio y puede estar sin red.
4. Conservá los colores semánticos de estado que ya existen (éxito, error, alerta, bloqueo, en curso) pero como variantes de `Badge`/`Alert`, con modo oscuro.
5. Partí `App.svelte` en componentes dentro de `src/lib/components/` (por ejemplo: `Sidebar`, `MissionList`, `MissionCard`, `StatusBadge`, `RunPanel`, `EventLog`, `CastorStatus`, `EmptyState`, `ErrorBanner`), cada uno de menos de ~250 líneas. `App.svelte` queda como composición. Reemplazá los elementos HTML a mano por componentes shadcn. Eliminá el CSS que quede sin usar; `app.css` pasa a ser Tailwind + tokens.
6. Estados completos en cada vista: vacío, cargando (Skeleton), error, deshabilitado y foco visible por teclado. Todo el texto de la interfaz en español. Accesibilidad: roles, `aria-label`, contraste AA.
7. **No cambies**: `lib/tauri-client.js`, `lib/mission-control.js` (salvo imports), nada de `desktop/src-tauri/`, `fiber/` ni Node (`server/`, `src/`). Si algo de la lógica estorba, anotalo en el informe y no lo toques.
8. Verificación: `bun install`, `bun test` (debe seguir pasando 9/9 o más), `bun run build` sin errores ni advertencias nuevas, y `cargo build --release -p weir-desktop` (o el nombre real del crate; revisá `desktop/src-tauri/Cargo.toml`) para confirmar que Tauri empaqueta el `dist/` nuevo. Si podés, abrí la app con `cargo tauri build --bundles app` y verificá que arranca; si no, dejalo anotado.
9. Capturas: generá capturas de la interfaz en claro y oscuro (por ejemplo con el navegador headless de Chrome o Playwright sobre `bun run preview`, con datos de ejemplo si el backend no está) y guardalas en `docs/roadmap/prompts-gravity-rust/informes/ui/`.

## Límites

- Commits locales, en español, prefijo `feat(desktop-ui): …`; `git add` solo de tus rutas (nunca `git add -A`). **Nunca push, merge, rebase, cambio de rama ni `git reset --hard`.**
- No lances agentes reales ni gastes cuota de modelos. No abras puertos fuera de `127.0.0.1`. No toques `~/.claude`, `~/.codex`, `~/.gemini` ni otros repos.
- No agregues dependencias de red en tiempo de ejecución (CDN, fuentes remotas, analytics).

## Informe

Escribí `docs/roadmap/prompts-gravity-rust/informes/ui-shadcn.md` (corto, en español): qué quedó hecho (componentes y archivos), comandos de prueba y resultados reales, capturas, qué falta o quedó a medias, decisiones que tomaste, y los commits. No afirmes nada que no hayas ejecutado. Terminá con `UI SHADCN: TERMINADA` o `UI SHADCN: INCOMPLETA`.
