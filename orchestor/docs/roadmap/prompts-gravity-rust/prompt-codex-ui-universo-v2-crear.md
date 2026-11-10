My request for Codex: Sí: implementa en la UI Universo de Weir (`orchestor/desktop/ui/` y `orchestor/desktop/src-tauri/`) la creación de proyectos con clic derecho, la asignación de agentes por arrastre, subagentes, y la gestión de skills/plugins/scripts/mods con biblioteca e importación por link, y cierra las correcciones pendientes de la auditoría.

## My request for Codex

Sí: implementa y termina la tarea. Si el usuario no está, decidí vos solo, sin preguntar. Corré con acceso completo (`-s danger-full-access`) para poder usar Chrome, Playwright y el índice de Git.

### Contexto
La UI Universo (universo = proyectos, galaxia = proyecto, sol = orquestador + motor de reglas, planetas = agentes, lunas = skills/plugins/mods, terminal de solo lectura al hacer clic) ya existe, pasa `bun test` 18/18, `cargo test --workspace` 145/145 y pesa ~71 KB gzip de entrada. Al usuario le gustó. Leé `orchestor/docs/roadmap/prompts-gravity-rust/informes/auditoria-ui.md`, `informes/ui-universo.md`, `orchestor/desktop/ui/DESIGN.md` y `PRODUCT.md`. Reglas comunes: `00-reglas-comunes.md` (las del prompt anterior `prompt-codex-ui-universo.md` siguen vigentes salvo lo que este documento cambie). Skills de diseño: Better UI e Impeccable, sin React, Svelte 5 + Svelte Flow + shadcn-svelte.

### Paso 0 · Cerrar lo pendiente de la auditoría (antes de las funciones nuevas)
1. Commit local de todo lo ya hecho de la UI (rutas explícitas, nunca `git add -A`). Rama `claude/rust-weir-cccfcd`; nunca push, merge ni rebase.
2. `bun run test:ui` (Playwright) y capturas PNG reales en `informes/ui/` (universo, galaxia, sistema, agente con terminal, Mission Control, claro/oscuro, 200 proyectos). Mirá las capturas y corregí lo que se vea mal.
3. Medí con la app real (`cargo tauri build --bundles app`): memoria en reposo sumando proceso principal y WebKit (meta < ~80 MB), primera pantalla útil (< 300 ms). Números reales en `informes/ui/medidas.json`.
4. En Mission Control, la tarjeta de la PC mostraba «Sin respuesta» junto a una latencia («715 ms», «0 ms»): ocultá la latencia cuando no hay respuesta.

### Funciones nuevas
**A. Crear proyecto con clic derecho.** Clic derecho sobre el espacio vacío del universo abre un menú contextual (accesible por teclado: tecla Menú / Shift+F10 / botón visible equivalente) con «Crear proyecto». Abre un asistente en modal o panel: nombre, carpeta del repo (selector nativo de Tauri) y la configuración de agentes (B). Al confirmar, nace una galaxia nueva con animación breve y se persiste.

**B. Roles de agentes por arrastre.** Dentro del asistente hay una paleta con las IAs disponibles (claude, codex, antigravity/gemini, y las que ya conozca el adaptador; lista configurable) y tres zonas de destino: **Orquestador** (exactamente 1), **Auditor** (exactamente 1) e **Implementadores** (1 o más). Se asignan arrastrando; también por teclado y con botones «Asignar como…» (alternativa sin arrastre obligatoria). Validá: no se puede crear sin 1 orquestador y 1 auditor; avisá si el auditor es el mismo agente que implementa (permitido solo con confirmación explícita y una nota: «auditor independiente recomendado»). En la galaxia: el orquestador es el sol, los demás son planetas con su rol visible.

**C. Subagentes por IA.** Cada IA asignada puede tener subagentes (nombre, descripción corta, modelo opcional). Se agregan desde el asistente y desde el menú contextual del planeta («Agregar subagente»). Se dibujan como satélites pequeños distinguibles de las lunas de skills; se pueden quitar.

**D. Skills / plugins / scripts / mods por IA.** Desde el planeta (clic derecho → «Agregar…», o arrastrando desde un panel «Biblioteca» al planeta) se agregan lunas. Tipos: skill, plugin, script, mod. Orígenes:
  1. **Biblioteca de Weir**: carpeta `orchestor/biblioteca/` en el repo con `index.json` (id, tipo, nombre, descripción, versión, compatibilidad con IAs, archivo) y archivos de ejemplo reales y pequeños (3 a 5 skills en markdown). La app también lee `<datos de la app>/biblioteca-usuario/` si existe. Búsqueda y filtro por tipo e IA.
  2. **Importar por link**: campo para pegar una URL `https://` (y rutas `github.com/.../blob/...` convertidas a `raw`). Descarga la hace un comando de Tauri (Rust), solo `https`, tamaño máximo 256 KB, tipo de contenido de texto, sin seguir redirecciones a otros esquemas, tiempo máximo 10 s.
  **Seguridad (obligatorio):** lo importado es contenido NO confiable. La app nunca lo ejecuta. Antes de agregar, mostrá vista previa del contenido completo, origen, tamaño y SHA-256, y exigí confirmación explícita. Scripts y mods se guardan como **deshabilitados** con una etiqueta clara («requiere aprobación»); en esta entrega solo se registran, no se ejecutan. Rechazá nombres de archivo con `..`, rutas absolutas o barras. Guardá en la carpeta de datos de la app, nunca en `~/.claude`, `~/.codex` ni `~/.gemini`. Texto importado se escapa al mostrarlo (nada de `{@html}`).

**E. Persistencia.** Comandos de Tauri para guardar/leer/borrar proyectos en un JSON versionado dentro de la carpeta de datos de la app (escritura atómica: archivo temporal + rename). El esquema describe proyecto, roles, subagentes y lunas. Agregá además «Exportar manifiesto» que genere el JSON compatible con el manifiesto que ya consume Mission Control/Fiber (revisá `components/control/Manifiesto.svelte` y los tipos en `lib/universo/types.ts`); si algún campo no mapea, documentalo en `DESIGN.md` en vez de inventar. No modifiques `fiber/`, `server/` ni `src/`. Esta entrega NO lanza agentes reales ni misiones; solo configura.

**F. Lo que no cambia.** La terminal sigue siendo de solo lectura y se abre solo con clic. Sin React. Mission Control y todas las pantallas anteriores se conservan. Rendimiento: meta de entrada < 150 KB gzip (sin chunks diferidos de Svelte Flow y xterm), memoria en reposo < ~80 MB, 200 proyectos fluidos; el asistente y la biblioteca se cargan diferidos.

### Pruebas y calidad
Pruebas unitarias (bun) para validación de roles, esquema, saneado de nombres, SHA-256 y conversión de links; pruebas de Rust para los comandos nuevos (límites de tamaño, esquemas rechazados, escritura atómica). E2E Playwright para: crear proyecto con clic derecho, asignar roles por arrastre y por teclado, agregar subagente, agregar skill de la biblioteca y rechazo de un link `http://`. Al final deben pasar `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`, `bun test` y `bun run build`. Actualizá `DESIGN.md` con los patrones nuevos.

### Commits e informe
Commits locales pequeños, solo de tus archivos (rutas explícitas). Escribí `docs/roadmap/prompts-gravity-rust/informes/ui-universo-v2.md` (corto, en español): qué hiciste, comandos y resultados reales, medidas, capturas, qué falta, decisiones. No afirmes nada que no ejecutaste. Terminá con `UI UNIVERSO V2: TERMINADA` o `UI UNIVERSO V2: INCOMPLETA`.
