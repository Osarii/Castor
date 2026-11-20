# Motor del chat de orquestación

## Hecho

- `fiber-rs/src/chat.rs`: clasificador por frases de control completas y planificador determinista de seis fases encadenadas. Cada manifiesto delimita los archivos exactos de su fase, incluye `test_command` y `max_repairs: 0`; la entrega exige revisión manual. `NuevoObjetivo::validar()` valida el resultado.
- `src-tauri/src/chat.rs`: comando `chat_castor`. Construir devuelve el plan sin crearlo; los controles delegan en `autonomia::comando` y usan el mismo cerrojo que `objetivos`.
- `fiber-rs/tests/chat_flujo.rs`: demuestra que la segunda fase espera la verificación de la primera y la confirmación de base integrada.

## Contrato para Gravity

`invoke('chat_castor', { mensaje: string, contexto: { proyecto_id: string, repo: string, base_commit: string, archivos_codigo?: string[], archivos_pruebas?: string[], carpeta_docs?: string, test_command?: string, objetivo_id?: string } })`

Devuelve `{ intencion: "construir" | "estado" | "informe" | "pausar" | "continuar" | "cancelar" | "ayuda", respuesta: string, plan: NuevoObjetivo | null, objetivo_id: string | null }`. Para construir, `plan` queda disponible para revisión y creación posterior mediante el comando `objetivos`; `objetivo_id` es nulo. Para controles, `objetivo_id` debe identificar un objetivo persistente existente. Sin él se responde que no hay objetivo seleccionado. Los errores de almacenamiento o de objetivo desconocido se devuelven como error Tauri.

Para construir, la interfaz debe enviar `archivos_codigo` y `archivos_pruebas` con las rutas exactas, relativas al repositorio, de todos los archivos que podrán modificarse. Si falta alguna lista o está vacía, el chat devuelve un error que pide las rutas; no presupone `src/main.rs` ni `tests/aceptacion.rs`. `carpeta_docs` es opcional y vale `docs/fases` por defecto; debe estar dentro de `docs/`. Las fases documentales autorizan únicamente `analisis.md`, `plan.md`, `auditoria.md` o `entrega.md` dentro de esa carpeta, según corresponda. Implementación autoriza solo `archivos_codigo`, pruebas solo `archivos_pruebas`. En implementación, `archivos_aceptacion` contiene las rutas de pruebas y la validación del objetivo impide escribirlas. El plan usa `cargo test` si no se proporciona `test_command`; la interfaz debe enviar el comando propio del proyecto cuando sea distinto. Los campos nuevos son opcionales en la deserialización para mantener compatible la llamada de control, pero obligatorios para construir.

**Alcance en Fiber:** `scope_audit.rs` acepta coincidencia exacta, `dir/*` y `dir/**` en `write_scope`. `validar_manifiesto` exige que `authorized_files` sea la unión exacta de los elementos de `write_scope`, y limita las raíces a `src/`, `tests/`, `workflows/` y `docs/`. La verificación final en `objetivo_resultado.rs` y `autonomia.rs` compara cada archivo modificado con `authorized_files` mediante `contains`, es decir, coincidencia exacta, sin expandir patrones. Por eso el chat usa listas de rutas de archivos, también para los documentos, aunque la auditoría intermedia acepte prefijos. La interfaz debe conocer los archivos que autoriza antes de crear el objetivo.

Cada prompt incluye la petición original, el artefacto que debe leerse, los archivos de salida, límites de la fase y la indicación de que Fiber ejecuta pruebas y auditoría. Ningún prompt supera 1200 caracteres.

## Verificación

Con `CARGO_TARGET_DIR=/Users/osariii/Documents/ORCHESTOR_F8/.target-persistente`:

- `cargo test --lib chat::tests` en `fiber-rs`: 2 aprobadas.
- `cargo test --test chat_flujo` en `fiber-rs`: 1 aprobada.
- `cargo clippy --all-targets` en `fiber-rs`: aprobado.
- `cargo test` en `src-tauri`: 17 aprobadas.
- `cargo clippy --all-targets` en `src-tauri`: aprobado.
- `cargo test` completo en `fiber-rs`: 110 aprobadas, 12 fallidas, 1 ignorada. Los fallos ajenos al chat provienen de restricciones del entorno: `sandbox-exec` y enlace local denegados, y caché de usuario de Darwin inaccesible.

Verificación repetida tras este cambio: las 2 pruebas unitarias del chat y `chat_flujo` pasan; `cargo test` de `src-tauri` pasa (17 pruebas); `cargo clippy --all-targets` pasa en ambos crates. La suite completa de `fiber-rs` mantiene 110 aprobadas, 12 fallidas y 1 ignorada por las restricciones del entorno descritas arriba.

No se lanzaron misiones reales ni agentes. No se hizo push.

El commit local quedó bloqueado: el índice Git de este worktree apunta a `castor-app-diseno/.git/worktrees/castor-chat-codex`, fuera de las rutas con permiso de escritura. `git add` devuelve `index.lock: Operation not permitted`. Los cambios están en el árbol de trabajo, sin preparar.

## Verificación fuera del sandbox
Revisor: suite completa de `fiber-rs` 122 aprobadas, 0 fallidas (los 12 fallos eran del sandbox de Codex); `src-tauri` 17 aprobadas; clippy limpio en ambos.
