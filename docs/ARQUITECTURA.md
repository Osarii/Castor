# Quimera: arquitectura y componentes (contexto para el agente)

Léelo antes de tocar código. Estado vivo y pendientes: `docs/ESTADO.md`. Cómo correr: `docs/EMPEZAR.md`. Reglas del equipo: **todo Rust y Svelte (sin Node)**, español neutro, sin simulación (datos y pruebas reales), un commit pequeño por cambio.

## Qué es Quimera
App de escritorio (**Tauri 2 + Svelte 5**, bun) para un **FDE** (consultor) que atiende a empresarios: recibe reuniones y reportes, los convierte en **trabajos** y orquesta **agentes de código** (Claude, Codex, Antigravity) que construyen el producto por **fases verificadas**. El motor que ejecuta las misiones se llama **Fiber** y está en Rust.

```
Svelte (src/)  ──invoke──▶  Tauri (src-tauri/)  ──▶  fiber-rs (motor)  ──▶  agentes (CLIs) en worktrees aislados
      │                          │
      └────── Supabase (auth, trabajos, reportes, lanzamientos) ◀────┘
```

## Carpetas (todo bajo `prototipo/` salvo `docs/`)
| Ruta | Qué contiene |
|---|---|
| `src/` | Interfaz Svelte 5. `main.ts`/`App.svelte` arrancan; `app.css` estilos globales. |
| `src/lib/modulos/` | Una carpeta por pantalla: `lienzo` (proyectos como canvas y traza de agentes), `trabajos` (lista y detalle, botón «Lanzar»), `persistente` (objetivos de largo plazo), `chat` (chat de orquestación), `escucha` (portal de reportes) y `escucha-publico` (formulario público), `panel`, `reuniones`, `transcripciones`, `propuesta`, `quimera` (biblioteca de casos). `registro.ts` mapea pantallas. |
| `src/lib/estado/` | Estado global con runas de Svelte 5 (`*.svelte.ts`): navegación, proyectos, trabajos, chats, auth, tema, Fiber. |
| `src/lib/servicios/` | Capa de acceso: `invoke` a Tauri o Supabase. `objetivos.ts` (trabajo persistente), `chatQuimera.ts`, `fiberLanzamiento.ts`, `escucha.ts`, `plantillas.ts`. Cada servicio tiene su `.test.ts`. |
| `src/lib/layout/` | Barra lateral (`Barras.svelte`, `ListaProyectos`, `ListaChats`) y barra superior. |
| `src/movil/` | App móvil (empresarios) en el mismo proyecto: `movil.html`, `AppMovil.svelte`. |
| `src-tauri/` | Capa nativa (Rust). `src/lib.rs` registra los comandos; `fiber.rs` (misiones, corridas, evidencias), `objetivos.rs` (comando de objetivos persistentes), `chat.rs` (`chat_quimera`), `escucha.rs`, `quimera/` (cliente y token de Supabase). |
| `fiber-rs/` | **Motor Fiber** (crate de Rust). Ver abajo. |
| `supabase/` | SQL del esquema (`esquema.sql`, `cambios-NN.sql`) y funciones (`functions/`, p. ej. `recibir-reporte`). El Supabase real es el de Osarii. |
| `plantillas/` | Plantillas de proyecto (zip + fuentes): `crm-basico.zip` y `construir.sh`. |
| `puente/` | Servicio Bun/TypeScript **heredado** (puente Quimera→Fiber por Supabase). Se está reemplazando por Rust; no ampliar. |
| `puente-windows/` | Prueba en Rust del aislamiento de agentes con AppContainer (Windows). |
| `scripts/lineas.ts` | Límite de 950 líneas por archivo (`bun run lineas`). |

## Fiber (`fiber-rs/src`)
- **Misiones:** `mission.rs` (manifiesto), `mission_orchestration.rs` (Supervisor → implementadores → Auditor), `runner.rs`, `executor.rs`, `execution_coordinator.rs`, `proveedor_real.rs` (CLIs reales), `agents.rs`, `broker.rs`.
- **Seguridad y aislamiento:** `isolation/` (macOS `sandbox-exec`, Windows AppContainer), `git_worktrees.rs` (candidato aislado), `safe_git.rs`, `scope_audit.rs` (alcance de archivos por invocación), `security.rs`, `trusted_runner.rs`.
- **Evidencia:** `evidence.rs`, `state_store.rs`, `stores.rs`: cada corrida deja evidencia en disco (`VERIFIED` solo con pruebas + auditor `PASS`).
- **Trabajo persistente (objetivos de largo plazo):** `objetivos.rs` (modelo, política de intentos, sustitución de agente), `objetivos_store.rs` (almacén JSON atómico con bloqueo), `autonomia.rs` (acciones y bucle del trabajador), `objetivo_horario.rs`, `objetivo_division.rs`, `objetivo_reversion.rs`, `objetivo_validacion.rs`, `objetivo_proveedores.rs`, `objetivo_reinicio.rs`, `objetivo_resultado.rs`, `misiones_activas.rs`. Contrato: `docs/objetivos-contrato.md`.
- **Chat de orquestación:** `chat.rs` clasifica el mensaje (frases de control exactas: estado, informe, pausa, sigue, cancela, ayuda) y, si es una petición, genera un **plan de seis fases encadenadas** (análisis, plan, implementación, pruebas, auditoría, entrega). Cada fase es una tarea del objetivo persistente que depende de la anterior: **no avanza si Fiber no la verifica**. Las pruebas las ejecuta Fiber (`test_command`), nunca el agente. El chat solo propone: el usuario confirma antes de crear el objetivo, y «Continuar» es lo que gasta cuota.
- **Otros:** `director.rs`/`generative_director.rs` (compilar briefs a planes), `plantillas.rs`, `dag.rs`, `contracts.rs`, `api.rs`, `live_projects.rs`.

## Flujos principales
1. **Lanzar una misión:** detalle del trabajo → «Lanzar» → `iniciar_mision_fiber` (valida sesión FDE y el lanzamiento en Supabase) → misión en worktree aislado → traza en vivo (`progreso_fiber`) → evidencia.
2. **Trabajo persistente:** `persistente/` → comando `objetivos` (`crear`, `continuar`, `pausar`, `reporte`, …). Nace pausado. Cada comando abre el almacén con bloqueo exclusivo: se ejecuta en `spawn_blocking` con cerrojo.
3. **Chat:** barra lateral «Chats» (uno por proyecto) → `chat_quimera` → plan por fases → «Enviar al orquestador» crea el objetivo (pausado). Exige rutas **exactas** de archivos de código y pruebas (Fiber compara por igualdad).
4. **Escucha:** formulario público → función `recibir-reporte` (Supabase) → reporte → trabajo → «Lanzar».

## Convenciones y trampas conocidas
- Verifica siempre: `cargo test` y `cargo clippy --all-targets` en `fiber-rs` y `src-tauri`; `bun test`; `bunx --bun svelte-check --tsconfig ./tsconfig.json`.
- `bun run check` verifica el límite de 950 líneas y los tipos de Svelte/TypeScript. La revisión de noviembre pasa sin errores ni advertencias; no omitir el control de líneas.
- `tauri dev` con el plugin de Cloudflare de `vite.config.ts` deja colgada la ruta `/`: usa `vite.tauri.config.ts` (`--config '{"build":{"beforeDevCommand":"bun --bun vite --config vite.tauri.config.ts"}}'`).
- Un comando Tauri síncrono bloquea la ventana: los que lanzan procesos o tocan disco deben ser `async` con `spawn_blocking`.
- Windows: el aislamiento (AppContainer) está portado, pero falta probarlo de punta a punta con misiones reales. Las pruebas de `fiber-rs` pasan en Windows con Git instalado.
- No subas secretos: la llave `anon` de Supabase va en `.env.local` y nunca al repositorio.

## Evidencia de fase (ronda 3)

Los resultados persistentes de `objetivos-resultados/<run_id>.json` agregan `file_diffs` (`path`, `added_lines`, `removed_lines`, `patch`, `truncated`) y referencias opcionales `before_capture_id`/`after_capture_id`. El parche se limita a 32 KiB por archivo; las capturas viven en el almacén SQLite de Diseño. Los campos nuevos usan valores predeterminados al leer resultados antiguos.

`fase_evidencia` es un comando Tauri asíncrono que lee un resultado por UUID en `objetivos-resultados`, valida su ruta física dentro del almacén y consulta capturas de Lodge por proyecto. Con `capture_id` y `momento` (`antes`/`despues`) valida la captura y guarda su ID en el resultado. Las operaciones de disco se ejecutan en `spawn_blocking`.

## Módulos del escritorio (revisión noche/panda)

Cada función de producto vive en `src/lib/modulos/<nombre>/`: componentes Svelte para interfaz y estado de interacción; `modelo.ts` y otros `.ts` puros para transformación/validación; `servicio.ts` para IPC, almacenamiento o red. El shell compone ventanas y navegación. No colocar lógica de producto en el shell ni importar componentes desde un modelo o servicio.

| Módulo | Separación y carga |
|---|---|
| `asistente/` | `EntradaAsistente.svelte` es el acceso del shell; `Asistente.svelte` se importa al abrir. `modelo.ts` y `orbe.ts` validan respuestas y reacciones. `coordinador/` separa editor, modelo y servicio de planificación; se carga desde `herramientasAsistente`. |
| `notas/` | `Notas.svelte`, `modelo.ts` (tipos, límites, validación y selección), `servicio.ts` (apuntes, portapapeles y descarga), `notasVersiones.ts` (persistencia del historial). Se conservan las claves v1 y los bytes del texto. |
| `terminal/` | `TerminalPanel.svelte` configura una sesión por ventana; `TerminalSesion.svelte` presenta su estado. `sesion.ts` adapta xterm y controla eventos y recursos; `servicio.ts` concentra IPC y apertura humana; `modelo.ts` valida la entrada. xterm se carga con el panel. |
| `inspector/` | Vistas de carpeta/archivo y panel de proyecto, con IPC en `servicio.ts`. Lectura bajo demanda, sin sondeo. |
| `cuotas/` | Vista por cuenta, `modelo.ts` con tipos y presentación de ventanas; `servicio.ts` consulta cuentas explícitas. No se consultan cuotas desde el dock. |
| `automatizaciones/` | Interfaz, modelo de fechas/historial, servicio con almacenamiento exclusivo y estado de aplicación. Un temporizador hasta el próximo vencimiento; no ejecuta agentes sin aprobación. |
| `skills/` | Interfaz, validación y construcción de consultas en el modelo, servicio con caché acotada, plazos y cancelación. Sin consultas periódicas. |

`registro.ts` contiene los metadatos de los paneles nuevos y `cargadoresPaneles`, sus fábricas de importación dinámica. `PanelesEscritorio.svelte` decide cuándo montar y presenta estados de carga/error, sin repetir rutas de estos módulos. Importar el registro no monta componentes ni inicia servicios. Mantener el listado de acciones permitidas del asistente separado: es una lista de permisos, no el catálogo completo de paneles.

Los módulos pueden consumir contratos/modelos o componentes públicos de otro módulo (por ejemplo, Cuotas desde el coordinador). Los imports estáticos deben permanecer acíclicos; los tipos se importan con `import type`. Las referencias de composición diferida desde el registro al módulo no deben convertirse en imports estáticos. No agregar barriles que arrastren vistas o servicios al arranque.

En Rust, `lib.rs` registra comandos y cada responsabilidad tiene su módulo:

- `asistente.rs`: turnos, cancelación y comandos; `asistente/cli.rs`: entorno aislado, compatibilidad y sesión del CLI; `asistente_acciones.rs`: contrato y validación; `asistente_proceso.rs`: ejecución acotada.
- `cuotas.rs`: cuentas, caché y consulta; `cuotas/codex.rs`: protocolo y tipos del proveedor. `limites_codex.rs` conserva el comando de compatibilidad y depende de Cuotas; Cuotas no depende de ese adaptador.
- `terminal/mod.rs`: comandos y almacén de sesiones; `terminal/sesion.rs`: PTY y búfer acotado; `entorno.rs`: entorno de cuenta; `procesos.rs`: cierre de procesos; `tests.rs`: pruebas nativas.
- `inspector/`: rutas, lectura segura, listado de directorios y Git separados; `coordinador.rs` solo compila el borrador confirmado.

Los recursos deben tener dueño y limpieza al desmontar. Reutilizar `util/sondeo.ts` para consultas sin solapamiento y con pausa al ocultarse el documento. Las sesiones de terminal ocultas o minimizadas no sondean; conservan el proceso manual y el búfer nativo acotado, que aplica contrapresión. Las automatizaciones suspenden su temporizador con el documento oculto y revisan vencimientos al volver. No cancelar una operación explícita ya autorizada únicamente por cambiar el foco.

Objetivo de tamaño: menos de 400 líneas cuando la responsabilidad lo permita; techo obligatorio de 950. En archivos heredados grandes, extraer responsabilidades si la ampliación lo requiere, sin reescribir partes ajenas a la tanda. Evidencias y límites de esta revisión: `docs/noche/modularidad.md`.

## Modos de permisos (p43)

`fiber-rs/src/permisos.rs` compila la política humana y `src/lib/modulos/permisos/` separa modelo, servicio y selectores. Las tareas guardadas conservan su política; nuevas entradas sin elección usan Completo y los valores desconocidos se rechazan. `autonomia/intento.rs` transmite el modo al ejecutor mediante `TurnoOperador`. `permisos_proceso.rs` adapta los procesos y `isolation/privado.rs` genera el bloqueo Seatbelt de mejor esfuerzo para Claude en macOS, sin recorridos al arrancar. Codex mantiene su sandbox nativo y Antigravity las herramientas restringidas existentes: no se les da libertad sin protección equivalente. Estricto e heredadas conservan sus reglas. Capacidades, límites y pruebas: [p43](noche/p43-permisos.md); estado histórico: [p42](noche/p42-permisos.md).

## Alcance de tareas (p41)

Nueva tarea, Crear objetivo y el coordinador usan `**` por defecto: todo el proyecto, incluidos archivos en su raíz. El inventario que propone el planificador describe entregables, no restringe ese permiso. En Avanzado se pueden indicar rutas o `dir/**`; el resumen presenta «Todo el proyecto» antes de aprobar. `scope_audit.rs` valida patrones y rutas sin normalizar escapes; excluye las rutas protegidas de `contracts.rs`. La resolución física compartida rechaza enlaces y se usa al copiar/verificar candidatos. No se recorre el proyecto al arrancar ni al validar un manifiesto.

`objetivo_alcance.rs` permite ampliar una fase limitada y pausada desde su resumen, con confirmación, incremento de revisión e invalidación de la aprobación previa. No inicia agentes. Conserva entregas, checkpoints y pruebas de aceptación inmutables: esas fases no ofrecen ampliación. El chat heredado mantiene sus fases con archivos exactos y pruebas de aceptación protegidas.
