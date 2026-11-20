# Informe de Entrega: Git y Host Persistente (safe_git, objetivo_reversion, objetivo_proveedores)

## Resumen de Cambios

Se portaron a `prototipo/fiber-rs` los componentes de operaciones Git seguras, preparación de reversión y diagnóstico de proveedores requeridos para el trabajo persistente de Castor, reescritos en español neutro sin dependencias externas innecesarias ni uso de SQLite/FiberBackend:

1. **`prototipo/fiber-rs/src/safe_git.rs`**:
   - Se preservaron intactas las funciones y pruebas existentes.
   - Se agregaron funciones acotadas para `merge_base` y comprobación de ancestros respecto a HEAD (`es_ancestro`, `es_ancestro_de_head`).
   - Se implementaron `commit_tree` y `update_ref` con validación estricta de nombres de referencia (`validar_nombre_referencia`).
   - Se implementó `comprobar_repo_limpio_y_head`, verificando que HEAD coincida con el SHA esperado y que no existan modificaciones locales.
   - Se agregaron utilidades de diagnóstico de bloqueo y host (`comprobar_bloqueo_host`, `interpretar_error_git`, `comprobar_git_del_host`), identificando bloqueos activos (`index.lock`), propiedad dudosa de Git (`safe.directory`) y permisos insuficientes.

2. **`prototipo/fiber-rs/src/objetivo_reversion.rs`**:
   - Implementación de `preparar` / `preparar_reversion`: valida que el repositorio esté limpio, que HEAD sea exactamente el commit candidato verificado, y que dicho candidato cuente con un único padre igual a la base verificada.
   - Crea un commit hijo con el árbol de la base mediante `commit_tree` y lo guarda en `refs/castor/reversiones/<id-de-mision>` sin mover `HEAD` ni tocar los archivos del árbol de trabajo.
   - Garantiza idempotencia: si la referencia ya existe con el árbol y padre esperados, la reutiliza.

3. **`prototipo/fiber-rs/src/objetivo_proveedores.rs`**:
   - Diagnóstico acotado de disponibilidad para Claude, Codex y Antigravity (`agy`).
   - Verificación de ejecutables y permisos.
   - Comprobación de `--version` con tiempo límite acotado (2000 ms) y entorno mínimo controlado.
   - Comprobación acotada de estado de sesión para Claude (`auth status --json`) y Codex (`login status`).
   - **Privacidad estricta**: solo devuelve categorías diagnósticas (`sesion_activa`, `sin_sesion`, `no_comprobable`, `no_instalado`, `error_de_ejecucion`), sin extraer ni exponer correos, tokens ni identificadores de cuenta.
   - Soporta inyección mediante variables de entorno existentes (`ORCHESTOR_CLAUDE_BIN`, `ORCHESTOR_CODEX_BIN`, `ORCHESTOR_AGY_BIN`) y parámetros directos para pruebas con scripts dobles.

---

## API Pública Disponible

### Módulo `safe_git`
- `pub fn merge_base(repo: &Path, commit_a: &str, commit_b: &str) -> Result<String, String>`
- `pub fn es_ancestro(repo: &Path, posible_ancestro: &str, descendiente: &str) -> Result<bool, String>`
- `pub fn es_ancestro_de_head(repo: &Path, commit: &str) -> Result<bool, String>`
- `pub fn commit_tree(repo: &Path, tree_sha: &str, parent_sha: &str, mensaje: &str) -> Result<String, String>`
- `pub fn validar_nombre_referencia(referencia: &str) -> Result<(), String>`
- `pub fn update_ref(repo: &Path, referencia: &str, nuevo_sha: &str, sha_anterior_esperado: Option<&str>) -> Result<(), String>`
- `pub fn comprobar_bloqueo_host(repo: &Path) -> Result<(), String>`
- `pub fn interpretar_error_git(error_str: &str) -> String`
- `pub fn comprobar_repo_limpio_y_head(repo: &Path, head_esperado: &str) -> Result<(), String>`
- `pub fn comprobar_git_del_host() -> Result<(), String>`
- `pub fn motivo_git_no_confiable() -> &'static str`

### Módulo `objetivo_reversion`
- `pub fn preparar(repo: &Path, base: &str, candidato: &str, mision_id: &str) -> Result<CandidatoReversion, String>`
- `pub fn preparar_reversion(repo: &Path, base: &str, candidato: &str, mision_id: &str) -> Result<CandidatoReversion, String>`

### Módulo `objetivo_proveedores`
- Constantes de variables: `ENV_CLAUDE_BIN`, `ENV_CODEX_BIN`, `ENV_AGY_BIN`.
- Constantes de estado: `SESION_ACTIVA`, `SIN_SESION`, `NO_COMPROBABLE`, `NO_INSTALADO`, `ERROR_DE_EJECUCION`.
- `pub struct DiagnosticoProveedor`: `{ id, disponible, binario, version_ok, estado_sesion }`
- `pub struct DiagnosticoProveedores`: `{ claude, codex, antigravity }`
- `pub fn sesion(id: &str, binario: Option<&Path>) -> &'static str`
- `pub fn diagnosticar_proveedor(id: &str, binario_inyectado: Option<&Path>, env: Option<&HashMap<String, String>>) -> DiagnosticoProveedor`
- `pub fn diagnosticar_proveedores(env: Option<&HashMap<String, String>>) -> DiagnosticoProveedores`
- `pub fn comprobar_proveedores_json(env: Option<&HashMap<String, String>>) -> serde_json::Value`
- `pub fn resolver_binario(id: &str, env: Option<&HashMap<String, String>>) -> Option<PathBuf>`
- `pub fn verificar_version(ejecutable: &Path, timeout_ms: u64) -> bool`

---

## Verificación

- `cargo test --offline` en `prototipo/fiber-rs`: **116 pruebas en verde** (8 en safe_git, 5 en objetivo_reversion, 6 en objetivo_proveedores, 87 en resto de módulos, 1 en main, 10 en objetivos_persistentes).
- `cargo clippy --offline --all-targets -- -D warnings`: **0 errores, 0 advertencias**.
- Pruebas reales de reversión ejecutadas sobre repositorios Git temporales en disco comprobando integridad de árboles, punteros de referencia y estado limpio de trabajo.
- Pruebas de proveedores ejecutadas con scripts falsos inyectados para simular sesiones activas, sin sesión, tiempos límite y binarios faltantes.

---

## Lo que NO se Pudo Verificar

1. **Invocación contra agentes reales en producción**: por diseño y reglas de seguridad/cuota, todo se verificó exclusivamente mediante dobles y scripts de prueba.
2. **Entorno Windows nativo**: las pruebas se ejecutaron en macOS; las rutas y comandos contemplan `USERPROFILE`, `.exe` y `NUL` para compatibilidad con Windows, pero la verificación en la máquina física Windows queda pendiente.
