My request for Gravity: Sí: implementa la etapa 4 de la migración de Weir a Rust: rehacer la app de escritorio `orchestor/desktop/` con Tauri 2 (Rust) y una interfaz nueva en Svelte compilada con Bun, sin Node, con las pantallas básicas de Mission Control y un backend de comandos Tauri con datos de prueba, que compile y tenga pruebas, commit local y un informe.

## My request for Gravity

Sí: implementa la etapa 4 de la migración de Weir a Rust: rehacer la app de escritorio `orchestor/desktop/` con Tauri 2 (Rust) y una interfaz nueva en Svelte compilada con Bun, sin Node, con las pantallas básicas de Mission Control y un backend de comandos Tauri con datos de prueba, que compile y tenga pruebas, commit local y un informe.

**El usuario está durmiendo y no puede responderte ni darte indicaciones. Trabajá solo, de principio a fin, sin preguntar nada.** No podés abrir la ventana para que alguien la mire: verificá con compilación y pruebas. Las reglas comunes están al final de este prompt: cumplilas todas.

Contexto: **en paralelo con vos**, otro agente está creando el motor en Rust en `orchestor/fiber/` (etapas 1 a 3). **No toques `orchestor/fiber/`** ni dependas de él todavía: la etapa 5 conecta la app con el motor. Tu carpeta es solo `orchestor/desktop/` (más `orchestor/.gitignore` si hace falta). Hoy `desktop/` tiene una app Tauri que lanza la API de Node (`desktop/src-tauri/src/processes.rs`) y no tiene interfaz: la interfaz de React se borró en la limpieza.

## Decisiones ya tomadas

- Tauri 2 + Svelte (Svelte 5 con runes; Vite como empaquetador está bien) compilado con **Bun** (`~/.bun/bin/bun`; instalalo como dicen las reglas comunes si no está). **Ni Node ni npm** para compilar ni para correr. `bun install` genera `bun.lock`: hacé commit de ese archivo; `node_modules/` va al `.gitignore`.
- La app instalada **no lleva ningún runtime de JS** ni lanza Node. Quitá de la app el arranque de la API de Node (borrá o reemplazá `processes.rs` y su uso en `main.rs`). Castor es un servicio aparte: la app solo consulta su `/health`; no lo arranca ni lo apaga.
- La interfaz habla con Rust por **comandos de Tauri** (`invoke`), no por HTTP.
- Español en toda la interfaz. Diseño sobrio, oscuro y claro según el sistema, con variables CSS propias (sin librerías de componentes pesadas). Tiene que verse bien en WebKit (Safari) y en una ventana de 1000×700.

## Qué hacer

1. Leé `docs/roadmap/Weir To Rust.md`, la sección 4 y 8 de `docs/roadmap/Fiber - motor de orquestacion.md`, y `server/app.mjs` (las rutas `/api/*` de hoy te dicen qué datos muestra Mission Control: overview, providers, live-projects, mission/readiness, sesiones, recibos).
2. Estructura: `desktop/ui/` (proyecto Svelte + Vite con Bun, salida en `desktop/ui/dist`) y `desktop/src-tauri/` (configurá `frontendDist` y `beforeBuildCommand`/`beforeDevCommand` con Bun en `tauri.conf.json`).
3. Backend en Rust (`desktop/src-tauri/src/`): un módulo `backend` con un trait (por ejemplo `FiberBackend`) y una implementación **de prueba** con datos fijos realistas (tomá la forma de los datos de `evidence-mvp-real/` y de la sección 8: misiones, eventos, veredictos, recibos con tokens). Comandos Tauri: `estado_servicios` (Castor `/health` en `127.0.0.1:8080` con timeout corto, y el motor), `listar_proyectos`, `listar_misiones`, `detalle_mision` (eventos, ciclos, veredicto, recibos), `validar_manifiesto` (por ahora solo que sea JSON con las claves de S0), `crear_mision` (en la implementación de prueba, solo la agrega a memoria). La etapa 5 reemplaza la implementación de prueba por el motor real: dejá el trait listo para eso.
4. Pantallas básicas en Svelte:
   - **Inicio / estado:** motor, Castor (ok, degradado o caído) y la PC (Ollama, reranker) según lo que devuelva `/health` de Castor.
   - **Proyectos y misiones:** lista con estado y veredicto (`VERIFIED`, `FAILED`, `BLOCKED`, en curso).
   - **Detalle de misión:** línea de tiempo de eventos, ciclos (candidato, pruebas, auditoría), veredicto con motivo, recibos por invocación con tokens y duración, y si se consultó a Castor.
   - **Nueva misión:** pegar o elegir un manifiesto S0, validarlo y crearla (con el backend de prueba).
   - Estados vacíos, de carga y de error en cada pantalla.
5. Seguridad de Tauri: capacidades mínimas (solo los comandos propios; nada de shell ni fs abiertos), CSP estricta en `tauri.conf.json`.
6. Pruebas: `cargo test` en `desktop/src-tauri` para el backend de prueba y la validación; pruebas de los componentes o de la lógica de la interfaz con `bun test` (por lo menos el formato de veredictos, estados y la validación del lado de la interfaz). `bun run build` debe generar `dist/`.
7. Build: `cargo tauri build --debug` (o `cargo build` en `desktop/src-tauri` si el empaquetado falla por algo de la máquina; anotalo). Medí el tamaño del `.app` o del binario y anotalo en el informe.
8. Actualizá `desktop/README.md`: cómo preparar (Rust, Bun, sin Node), `cargo tauri dev` y `cargo tauri build`.
9. Commits locales a medida que avanzás (`git add orchestor/desktop orchestor/.gitignore` y el informe; nada más). Nunca subas `node_modules/`, `dist/` ni `target/`.
10. Informe `docs/roadmap/prompts-gravity-rust/informes/etapa-4.md` con el formato de las reglas comunes, incluyendo la lista de comandos Tauri y la firma del trait del backend (para la etapa 5).

Terminado = `desktop/` con Svelte + Tauri 2 sin Node, pantallas básicas, backend de prueba detrás de un trait, `cargo test` y `bun test` en verde, `bun run build` y el build de Tauri funcionando, commits y el informe.
