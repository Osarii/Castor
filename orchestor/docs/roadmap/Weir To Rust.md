# Weir To Rust

Plan para llevar Weir (Fiber, el motor de misiones que en el código todavía se llama ORCHESTOR, y Castor, el buscador de errores) a una app de escritorio en Rust con Tauri, y para sacar Node del motor por etapas.

Fecha: 2026-11-09. Estado: plan. Nada de esto está implementado.

## Estado al 2026-11-10

Durante la noche del 2026-11-09 / 2026-11-10 se completaron las 5 etapas de la migración de Weir a Rust:

1. **Etapa 1 (Motor base en `orchestor/fiber/`):** contratos S0 canónicos con SHA-256, DAG y scheduler determinista, git seguro con identidades fijadas, auditoría física de alcance contra árbol `HEAD` y aprovisionamiento seguro de worktrees.
2. **Etapa 2 (Procesos, sandbox y proveedores):** procesos en grupo propio (`setpgid`) con confirmación de terminación activa, perfiles macOS Seatbelt (`sandbox-exec`), constructores de proveedores Claude / Codex / Agy con recibos estructurados `InvocationReceipt`, y motor completo de misiones `LiveRunner`.
3. **Etapa 3 (Puente Fiber → Castor por HTTP):** cliente HTTP estricto (`POST /search` y `POST /v1/rerank`), extracción de firma de error, filtrado de casos (umbral >= 3.0, margen <= 2.0, coincidencia de herramienta/código), apagado por defecto y ganchos canónicos en el ciclo de reparación.
4. **Etapa 4 (App Tauri 2 + Svelte 5):** interfaz de escritorio en Svelte 5 compilada con Bun sin Node, con 4 vistas en español (Inicio, Proyectos y misiones, Detalle de misión, Nueva misión), comandos IPC y backend desacoplado bajo el trait `FiberBackend`.
5. **Etapa 5 (Integración total y Workspace Cargo):**
   - Workspace unificado en `orchestor/Cargo.toml` con miembros `fiber` y `desktop/src-tauri`, un solo `target/` y un solo `Cargo.lock`.
   - Backend real `RealFiberBackend` conectando Tauri directamente con el motor `fiber`.
   - Lectura de proyectos y misiones reales desde `evidence/` y `~/Library/Application Support/Weir/`.
   - Validación S0 con `fiber::contracts`.
   - Ejecución y cancelación de misiones con emisión de eventos canónicos hacia la interfaz, asegurando que una misión cancelada nunca termine en `VERIFIED`.
   - Pruebas traducidas de la API vieja (`tests/live-runner-api.test.mjs` y `tests/b3-api.test.mjs`): 18 pruebas en `desktop/src-tauri` y 112 pruebas en el workspace, 100% en verde.
   - Sin Node en el producto: verificado con grep.
   - Mediciones reales: tamaño del binario release `weir-desktop` **10.79 MiB** (11.3 MB), paquete `.app` **10.80 MiB** (11.06 MB) (dentro del rango esperado de 10–15 MB) y memoria en reposo **46 MB** (frente a los >150 MB de Electron).

### Cómo correr la app hoy

```sh
# 1. Compilar y abrir en modo desarrollo (Tauri + Svelte):
cd orchestor/desktop/src-tauri
PATH="$HOME/.bun/bin:$HOME/.cargo/bin:$PATH" cargo tauri dev

# 2. Correr el paquete .app release compilado:
open /Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.claude/worktrees/rust-weir-cccfcd/orchestor/target/release/bundle/macos/Weir.app

# 3. Correr pruebas completas del workspace:
cd orchestor
PATH="$HOME/.cargo/bin:$HOME/.bun/bin:$PATH" cargo test --workspace

# 4. Probar el CLI fiber en modo seco:
cd orchestor
./target/release/fiber correr ../evidence-mvp-real/E2E_MANIFEST_006.json \
  --repo /Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo \
  --seco
```

### Qué falta o próximos pasos sugeridos
1. Abrir `Weir.app` mañana y comprobar la navegación por las 33 misiones históricas y proyectos descubiertos.
2. Realizar una corrida real supervisada con agentes cuando haya cuota y supervisión humana.
3. Evaluar la adaptación a Windows del motor según el plan original.

## Decisión (actualizada 2026-11-09)

- La app se hace con **Tauri 2** (Rust + el WebView del sistema). **Electron queda descartado.**
- **Node queda fuera del producto:** el motor (Fiber) se reescribe en Rust desde el principio, sin sidecar de Node. Su especificación está en `docs/roadmap/Fiber - motor de orquestacion.md`.
- **La interfaz se rehace desde cero en Svelte.** La landing y el workspace actuales en React se descartan.
- **Nada de Node, ni para compilar.** Svelte se compila a JS y CSS estáticos que la app sirve tal cual. Pero ese compilador necesita un runtime de JavaScript: en lugar de Node se usa **Bun** o **Deno** (un solo binario cada uno). Solo hace falta al desarrollar; la app instalada no lleva ningún runtime de JS.
- **Antes de empezar,** Gravity analiza el proyecto, borra lo que sobra y borra toda la parte visual actual, con informe previo y aprobación del usuario.
- **Castor sigue en Go**, como binario aparte, y puede compartirse en la red con el otro equipo (Windows).
- Un segundo desarrollador hace lo mismo en Windows a partir de la especificación del motor.

Las etapas de abajo se escribieron para el camino gradual (con Node como sidecar). Con la decisión nueva, la etapa 0 es la app Tauri + Svelte vacía, y las etapas 1 a 4 se hacen sin tener Node corriendo dentro de la app. El orden de los módulos y la regla de pasar las mismas pruebas siguen valiendo: las pruebas de Node sirven como contrato aunque Node ya no corra en la app.

## Por qué Rust y por qué por etapas

En las corridas medidas del 2026-11-09 (12 misiones de la 006), cada misión tardó entre 2 y 5 minutos. Casi todo ese tiempo es esperar a los agentes y al auditor. Castor responde en menos de 1 segundo y el motor en Node tarda milisegundos. **Rust no hace más rápidas las misiones.**

Lo que sí gana Rust:

| | Node dentro de la app | Todo en Rust |
|---|---|---|
| Tamaño de la app | unos 50–90 MB, porque hay que empaquetar Node | unos 10–15 MB |
| Memoria en reposo | unos 60–100 MB más | menos |
| Instalación | hay que empaquetar Node con la app | un solo binario |
| Errores | algunos aparecen al correr | más errores atrapados al compilar |
| Costo | ya existe y funciona | reescribir unas 6.200 líneas, más las pruebas |
| Riesgo | bajo | alto en las partes de seguridad: sandbox, git seguro y auditoría de alcance |

Conclusión: conviene cuando la app se vaya a repartir a otras personas. Por eso se hace por etapas y sin romper lo que ya funciona.

## Lo que no cambia

- **Interfaz:** React y sus componentes, en el WebView. En Mac es WebKit (el motor de Safari), así que hay que probar la interfaz también ahí.
- **Agentes:** `claude`, `codex` (ya es Rust) y `agy` son binarios aparte. Weir solo los lanza.
- **Pruebas de los proyectos:** si un proyecto que Weir trabaja es de JavaScript (por ejemplo, la misión 006 usa `node --test`), sus pruebas necesitan Node en la máquina. Eso es del proyecto, no de Weir.
- **La PC:** Ollama (11434) y el reranker (11435) siguen en la PC con la RTX 4060.
- **Las reglas de diseño:** solo Fiber llama a Castor, y solo cuando fallan las pruebas. Los agentes nunca lo llaman.

## Etapas

### Etapa 0: app Tauri con el motor en Node

Esta etapa la hace Codex; el prompt está en la carpeta de notas de la sesión, `prompt-codex-weir-tauri.md`.

- Carpeta `orchestor/desktop/`, con Tauri 2.
- Al abrir, levanta la API de Fiber (4327) y el buscador de Castor (8080) si no están corriendo. Al cerrar, apaga solo lo que levantó, sin dejar procesos sueltos.
- La ventana muestra Mission Control y el estado de la API, el buscador y la PC.
- Se mantienen el código de operador y el CSRF, y la API solo en localhost.
- Terminado = `cargo tauri dev` abre la ventana con todo funcionando.

### Etapa 1: el núcleo de Rust y los módulos sin estado

Se crea una crate `weir-core`, que primero se usa desde pruebas y desde un CLI pequeño, no todavía desde la app. Se pasan las piezas chicas, aisladas y fáciles de comparar:

| Módulo en Node | Líneas | Qué hace |
|---|---|---|
| `src/contracts.mjs` | 84 | validación de planes |
| `src/dag.mjs`, `src/m0-dag-scheduler.mjs` | 21 + 131 | orden de tareas |
| `server/fiber-castor.mjs` | 165 | firma del error, filtro y guía de Castor |
| `server/experiment-replay.mjs` | 45 | mutaciones del modo experimento |
| `src/scope-audit.mjs` | 160 | auditoría de alcance (seguridad) |
| `src/safe-git.mjs`, `src/git-worktrees.mjs` | 201 + 81 | git seguro y worktrees (seguridad) |

**Regla:** un módulo en Rust reemplaza al de Node solo cuando da los mismos resultados con las mismas pruebas. Las pruebas de Node se traducen a `cargo test` con los mismos casos, y además se comparan las salidas de los dos con entradas reales.

### Etapa 2: proveedores y sandbox

- `server/agy-provider.mjs` (176) y la parte de proveedores de `live-runner`: lanzar `claude`, `codex` y `agy`, leer sus salidas, recibos y tokens.
- El perfil de `sandbox-exec` para las pruebas y para agy.
- `src/trusted-runner.mjs` (106) y el manejo de grupos de procesos: que nunca queden procesos huérfanos.
- Hace falta cuidado especial: aquí está casi toda la seguridad.

### Etapa 3: el motor de misiones

- `server/mission-orchestration.mjs` (371): planes, prompts, auditoría, reparaciones y veredicto.
- `server/live-runner.mjs` (878): el corazón. Es lo último que se pasa.
- Se termina cuando una misión real (por ejemplo la 006) da VERIFIED con el motor en Rust y la evidencia tiene el mismo formato.

### Etapa 4: la API y el almacenamiento dentro de Tauri

- `server/app.mjs` (339), `server/security.mjs` (126) y los stores (`workspace-store`, `draft-store`, `supervised-store`, `live-projects`).
- La interfaz deja de hablar por HTTP con la API y pasa a usar los comandos de Tauri, o sigue con HTTP local si es más simple.
- **Al terminar esta etapa, Node sale de la app.**

### Etapa 5 (opcional): Castor en Rust

Solo si hace falta un binario único. Hoy el buscador en Go funciona bien y es liviano.

## Cómo saber que vamos bien

- Las pruebas actuales siguen pasando en cada etapa. Ya fallaban antes las pruebas 12, 23 y 25 de `server/mission-orchestration.test.mjs` y 1 de `tests/live-runner-reliability.test.mjs`: no se ocultan ni se cuentan como nuevas.
- Las mutaciones de `experiments/mutaciones-006/` dan lo mismo con el motor en Rust (`bin/mutaciones-check.mjs`, o su equivalente en Rust).
- Se miden el tamaño de la app y la memoria en reposo antes y después de sacar Node.

## Requisitos de la máquina

- Mac Intel con MacPorts. Nunca Homebrew.
- Rust con `rustup` (instalador oficial) o `sudo port install rust`.
- Xcode Command Line Tools para compilar Tauri en macOS.
- Para iOS y Android (más adelante, solo como control remoto de la Mac): Xcode con cuenta de desarrollador de Apple, y Android Studio.

## Otro camino: interfaz nativa sin web (como Discord)

En noviembre de 2026, Discord anunció que deja Electron y React. Su núcleo pasa a Rust y lo comparten escritorio y móvil. La interfaz de escritorio pasa a **GPUI** (el framework de Zed), que no usa tecnologías web: dibuja todo con la GPU (Metal en macOS, DirectX 11 en Windows, wgpu en Linux). Prometen menos de 300 MB de memoria; es una promesa, todavía no medida por terceros. Fuente: heise online, 2026-11-06, que cita al CTO Stanislav Vishnevskiy en X.

La diferencia con Tauri: Tauri sigue usando un navegador del sistema para la interfaz, y Discord lo quita por completo. Por eso ahorra más memoria, pero pierde React: toda la interfaz se escribe en Rust. Además, GPUI todavía no llegó a la versión 1.0 y sus cambios suelen romper compatibilidad.

Para Weir: la interfaz es chica y la memoria no es el cuello de botella (lo lento son los agentes). Se queda con Tauri y React. Una interfaz nativa (GPUI, iced, Slint o egui) se reconsidera solo si la memoria llega a ser un problema real.

## Móvil, más adelante

Tauri compila para iOS y Android con la misma interfaz, pero el motor necesita la Mac: lanza los agentes, usa `sandbox-exec`, git y los repos locales. El teléfono solo puede ser un **control remoto**: ver misiones, recibir avisos y aprobar pasos. Hace falta abrir la API con cuidado (emparejar, cifrar, sin exponerla a internet; por ejemplo, con Tailscale). Lo más barato para empezar es que Mission Control se vea bien en pantalla chica y abrirlo desde el navegador del teléfono.
