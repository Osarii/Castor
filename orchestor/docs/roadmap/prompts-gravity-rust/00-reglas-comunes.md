# Reglas comunes para todas las etapas (Gravity, noche del 2026-11-09)

El script `correr-noche.sh` agrega este texto al final de cada prompt. Valen para todas las etapas.

## Nadie te va a responder

- **El usuario está durmiendo. No puede darte indicaciones, aprobar nada ni contestar preguntas hasta mañana.** Esta corrida es totalmente autónoma.
- No uses `ask_question`, `ask_permission` ni `ask_custom_permission`, y no termines tu turno para preguntar. Si algo es ambiguo, **decidí vos** la opción más simple y segura que respete la especificación, anotá la decisión en tu informe (sección «Decisiones que tomé») y seguí.
- No te detengas a la mitad para pedir confirmación ni para «mostrar un avance». Trabajá hasta terminar la etapa o hasta que de verdad no puedas seguir.
- Si algo te bloquea (falta una herramienta, un test que no logras arreglar), dejalo documentado en el informe, hacé commit de lo que sí funciona y terminá. La siguiente etapa lee tu informe.

## Dónde estás

- El directorio actual es la raíz de un worktree de git, en la rama `claude/rust-weir-cccfcd`. El proyecto está en `orchestor/` (rutas de abajo, relativas a esa carpeta salvo que diga otra cosa).
- Weir es el ecosistema. **Fiber** es el motor de orquestación (en el código Node todavía se llama ORCHESTOR: `server/` y `src/`). **Castor** es el buscador de errores, en Go, un servicio aparte en `http://127.0.0.1:8080` (`GET /health`, `POST /search`).
- Leé primero: `docs/roadmap/Weir To Rust.md` y `docs/roadmap/Fiber - motor de orquestacion.md` (la especificación del motor; es la fuente de verdad), y los informes previos en `docs/roadmap/prompts-gravity-rust/informes/`.
- La decisión: app de escritorio **Tauri 2 (Rust) + Svelte**, **sin Node en el producto**. Fiber se reescribe en Rust. Castor queda en Go y Fiber lo llama por HTTP solo cuando fallan las pruebas (los agentes nunca llaman a Castor).
- El código Node (`server/`, `src/`, `tests/`, `bin/`) **no se borra esta noche**: sus pruebas son el contrato que el código Rust tiene que cumplir. Podés leerlo y correr sus pruebas con `node --test` para comparar, pero no lo modifiques.

## Máquina

- Mac Intel, macOS 14. Paquetes del sistema con **MacPorts** (`/opt/local`). **Nunca Homebrew. Nunca `sudo`.**
- Ya instalados: `cargo`/`rustc` 1.99 (rustup, en `~/.cargo/bin`), `cargo tauri` 2.12, `go` (MacPorts), `git`, `node` (solo para correr las pruebas viejas como referencia).
- Para compilar Svelte no se usa Node ni npm: se usa **Bun**. Si `~/.bun/bin/bun` no existe, instalalo con el instalador oficial, sin sudo: `curl -fsSL https://bun.sh/install | bash`. Si Bun no se puede instalar, usá Deno con su instalador oficial (`curl -fsSL https://deno.land/install.sh | sh`). Exportá el PATH en cada comando que lo necesite.
- Crates: preferí crates conocidas y mantenidas (serde, serde_json, sha2, hex, thiserror, tokio, reqwest con rustls, axum o tiny_http para pruebas, tempfile, uuid, time/chrono). Nada de crates exóticas.

## Límites (no negociables)

- **Nunca `git push`, nunca merge, nunca rebase, nunca cambiar de rama, nunca `git reset --hard`, nunca reescribir commits ajenos.**
- Commits locales en esta rama, uno o varios por etapa, con mensajes en español con prefijo de etapa, por ejemplo `feat(fiber-rust): etapa 1 - validación de planes`. Agregá solo tus archivos (`git add <rutas de tu etapa>`), **nunca `git add -A` ni `git add .`**: puede haber otra etapa trabajando en paralelo en el mismo worktree. Si `git` dice que `index.lock` existe, esperá unos segundos y reintentá (no lo borres salvo que tenga más de 10 minutos).
- No escribas fuera de este worktree, salvo `~/.cargo`, `~/.bun` (o `~/.deno`) y las carpetas temporales del sistema.
- No toques `~/castor-buscador`, `~/.codex`, `~/.claude`, `~/.gemini`, ni otros repos o worktrees de `~/Documents`. Única excepción: si el prompt de tu etapa nombra una ruta de otro repo para **leerla** (por ejemplo el repo de la misión 006), podés leerla, nunca escribir en ella.
- No lances agentes reales (`claude`, `codex`, `agy`) ni gastes cuota de modelos desde el código ni desde las pruebas: en las pruebas usá binarios falsos (scripts en `tests/fixtures` o generados en un tmp) que imitan su salida.
- No abras puertos fuera de `127.0.0.1`. No borres datos. No instales servicios ni LaunchAgents.
- `cargo test` y `cargo build` pueden tardar varios minutos en esta Mac: esperalos, no los cortes. Si usás `run_command` en segundo plano, revisá su estado con `command_status` hasta que termine.

## Calidad

- Las pruebas son obligatorias: cada módulo en Rust con `cargo test` que cubra los mismos casos que las pruebas de Node equivalentes (traducí los casos; no inventes otros más fáciles). Ninguna prueba se marca `#[ignore]` para «pasar». Ya fallaban antes en Node: 12, 23 y 25 de `server/mission-orchestration.test.mjs` y 1 de `tests/live-runner-reliability.test.mjs`; no las cuentes como regresiones.
- `cargo clippy` sin errores (las advertencias se pueden dejar anotadas). `cargo fmt`.
- Nada de `unwrap()` en código de producción que procese entradas externas; errores con tipos (`thiserror`).
- Seguridad: lo de la sección 6 de la especificación (git seguro con lista cerrada de subcomandos, grupos de procesos que se matan y se confirma que murieron, nunca heredar el entorno completo, API solo en localhost) se respeta igual que en Node.

## Informe obligatorio

Al terminar (o al bloquearte), escribí `docs/roadmap/prompts-gravity-rust/informes/etapa-<N>.md`, en español, corto (máximo ~80 líneas):

1. Qué quedó hecho (archivos y módulos).
2. Pruebas: comando exacto y resultado (cuántas pasan y fallan), pegado de la salida resumida.
3. Qué falta o quedó a medias, y por qué.
4. Decisiones que tomé (lo que decidí solo porque nadie podía responder).
5. Commits hechos (hash corto y mensaje).

Hacé commit del informe también. La última línea de tu respuesta final debe ser `ETAPA <N>: TERMINADA` o `ETAPA <N>: INCOMPLETA - <motivo corto>`.
