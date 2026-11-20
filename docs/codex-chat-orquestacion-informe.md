# Motor del chat de orquestación

## Hecho

- `fiber-rs/src/chat.rs`: clasificador de siete intenciones y planificador determinista de seis fases encadenadas. Cada manifiesto delimita un archivo, incluye `test_command` y `max_repairs: 0`; la entrega exige revisión manual. `NuevoObjetivo::validar()` valida el resultado.
- `src-tauri/src/chat.rs`: comando `chat_castor`. Construir devuelve el plan sin crearlo; los controles delegan en `autonomia::comando` y usan el mismo cerrojo que `objetivos`.
- `fiber-rs/tests/chat_flujo.rs`: demuestra que la segunda fase espera la verificación de la primera y la confirmación de base integrada.

## Contrato para Gravity

`invoke('chat_castor', { mensaje: string, contexto: { proyecto_id: string, repo: string, base_commit: string, test_command?: string, objetivo_id?: string } })`

Devuelve `{ intencion: "construir" | "estado" | "informe" | "pausar" | "continuar" | "cancelar" | "ayuda", respuesta: string, plan: NuevoObjetivo | null, objetivo_id: string | null }`. Para construir, `plan` queda disponible para revisión y creación posterior mediante el comando `objetivos`; `objetivo_id` es nulo. Para controles, `objetivo_id` debe identificar un objetivo persistente existente. Sin él se responde que no hay objetivo seleccionado. Los errores de almacenamiento o de objetivo desconocido se devuelven como error Tauri.

El plan usa `cargo test` si no se proporciona `test_command`. Gravity debe enviar el comando de pruebas propio del proyecto cuando sea distinto.
El alcance de código y pruebas usa rutas convencionales fijas (`src/main.rs` y `tests/aceptacion.rs`); Gravity debe permitir ajustarlas antes de crear el objetivo si el repositorio usa otras rutas.

## Verificación

Con `CARGO_TARGET_DIR=/Users/osariii/Documents/ORCHESTOR_F8/.target-persistente`:

- `cargo test --lib chat::tests` en `fiber-rs`: 2 aprobadas.
- `cargo test --test chat_flujo` en `fiber-rs`: 1 aprobada.
- `cargo clippy --all-targets` en `fiber-rs`: aprobado.
- `cargo test` en `src-tauri`: 17 aprobadas.
- `cargo clippy --all-targets` en `src-tauri`: aprobado.
- `cargo test` completo en `fiber-rs`: 110 aprobadas, 12 fallidas, 1 ignorada. Los fallos ajenos al chat provienen de restricciones del entorno: `sandbox-exec` y enlace local denegados, y caché de usuario de Darwin inaccesible.

No se lanzaron misiones reales ni agentes. No se hizo push.

El commit local quedó bloqueado: el índice Git de este worktree apunta a `castor-app-diseno/.git/worktrees/castor-chat-codex`, fuera de las rutas con permiso de escritura. `git add` devuelve `index.lock: Operation not permitted`. Los cambios están en el árbol de trabajo, sin preparar.
