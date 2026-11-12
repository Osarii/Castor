# Informe: Soporte de Contexto de Solo Lectura (`context_files`) y Listado Real del Repositorio en Fiber

Fecha: 12 de noviembre de 2026  
Rama de trabajo: `gravity/contexto-solo-lectura`  
Worktree: `/Users/osariii/Documents/ORCHESTOR_GRAVITY_CONTEXTO`  
Entorno probado: macOS x86_64 (Darwin). **Windows sin probar**.  

---

## 1. Diagnóstico y Problema Resuelto

1. **Falta de lectura de plantillas en implementadores:**  
   Los agentes implementadores (Codex, Antigravity) operan bajo aislamiento estricto y tienen prohibida la ejecución de comandos arbitrarios en la terminal. En corridas previas (como la Run B de copia de plantilla), los agentes fallaban al intentar acceder a archivos de referencia como `plantilla/index.html`, ya que no tenían forma de leerlos y estaban fuera del alcance de escritura (`write_scope`).
2. **Listado de archivos vacío en el supervisor:**  
   El prompt del supervisor mostraba de forma fija `Existing repository files: []`, a pesar de que el repositorio en el commit base contenía archivos existentes (`package.json`, `.gitignore`, `README.md`, etc.).

---

## 2. Solución Implementada

### 2.1 Validación del Campo Opcional `context_files` en Manifiesto S0
- Se introdujo el campo opcional `context_files: Option<Vec<String>>` en `S0Contract`, `StartRunInput` y `DryRunPlan`.
- Se implementaron las funciones de validación `valid_context_path`, `validate_context_file_paths` y `validate_context_files` en `orchestor/fiber/src/contracts.rs`:
  - **Raíces permitidas:** `src/`, `tests/`, `workflows/`, `docs/` y `plantilla/` (raíz dedicada de solo lectura).
  - **Restricciones estrictas:** Rutas relativas canónicas, sin comodines (`*`, `?`), sin secuencias de escape de directorio (`..`), sin rutas absolutas ni barras iniciales/finales.
  - **Límites dimensionales:** Máximo 8 archivos (`MAX_CONTEXT_FILES = 8`) y un tope acumulado de 24 KB (`MAX_CONTEXT_TOTAL_BYTES = 24 * 1024 = 24576` bytes).
  - **Código de error:** Cualquier incumplimiento estructural o dimensional es rechazado inmediatamente con `MISSION_CONTEXT_FILES_INVALID`.

### 2.2 Lectura Segura desde el Commit Base con Git (`SafeGit`)
- En `orchestor/fiber/src/live_runner.rs`, se implementó el método `LiveRunner::load_context_files(&self, git: &SafeGit, base_sha: &str, paths: &[String])`:
  - Los archivos se leen directamente desde el árbol del commit base de git utilizando `git ls-tree <base_sha> <path>` y `git cat-file blob <object_sha>`, garantizando que se toma el contenido inmutable del commit base y nunca el estado sucio del disco de trabajo.
  - **Control de enlaces simbólicos:** Se verifica el modo del objeto en `ls-tree`. Si el modo es `120000` (enlace simbólico de git) o `040000` (directorio), se rechaza con `MISSION_CONTEXT_FILES_INVALID`.
  - **Control de tamaño y codificación:** Se suma el tamaño real de los bytes leídos comprobando el límite de 24 KB y se valida que el contenido sea UTF-8 válido.
  - Se calcula el hash SHA-256 de cada archivo (`sha256_hex`).

### 2.3 Listado Real de Archivos del Repositorio en el Prompt del Supervisor
- En `LiveRunner::execute_mission`, se consultan los archivos del repositorio en `base_sha` mediante `git ls-tree -r --name-only <base_sha>`.
- Las rutas se filtran, ordenan alfabéticamente y se limitan a un máximo de 200 rutas (`repo_files.truncate(200)`).
- La lista se pasa a `SupervisorPromptOptions`, de modo que el prompt del supervisor incluye las rutas reales en formato JSON en `Existing repository files: [...]`, reemplazando el valor anterior `[]`.

### 2.4 Inyección Delimitada en los Prompts de Supervisor e Implementadores
- En `orchestor/fiber/src/mission.rs`, se implementó `format_context_files_block`:
  ```text
  Read-only reference material from repository base commit:
  --- BEGIN READ-ONLY FILE: <path> (sha256: <hash>) ---
  <contenido>
  --- END READ-ONLY FILE: <path> ---
  ```
- Este bloque se inyecta de forma delimitada en:
  - El prompt del supervisor (`supervisor_prompt`).
  - El prompt inicial de cada implementador (`implementer_prompt`).
  - El prompt de reparación ante fallos (`repair_prompt`).
  - El prompt del modo individual (`execute_single`).
- Si `context_files` está vacío, no se inyecta ningún bloque de material de solo lectura.

### 2.5 Registro de Evidencia y Recibos de Invocación
- En `RunEvidence`, se añadieron los campos opcionales `context_files: Option<BTreeMap<String, String>>` y `context_file_paths: Option<Vec<String>>`.
- En `InvocationReceipt` (`orchestor/fiber/src/providers.rs`), se añadió `context_files: Option<BTreeMap<String, String>>`.
- Cada recibo generado durante la misión (supervisor, implementador, auditor, reparación) registra el mapa asociativo `{ ruta_relativa: sha256 }` del material de referencia proporcionado.

### 2.6 Mantenimiento Estricto de Permisos y Sandbox
- Ningún permiso ni perfil de sandbox (`sandbox-exec`, `--permission-mode plan`, `--sandbox workspace-only`) fue relajado ni modificado.
- Los agentes siguen sin poder ejecutar comandos arbitrarios ni acceder a rutas fuera de su espacio asignado.

---

## 3. Pruebas Realizadas

### 3.1 Pruebas Unitarias
- `contracts::tests::context_path_validation_and_allowed_roots`: Valida raíces permitidas (`src/`, `tests/`, `workflows/`, `docs/`, `plantilla/`), rechazo de comodines, secuencias `..` y rutas absolutas.
- `contracts::tests::validate_context_files_handles_optional_bounds_and_duplicates`: Valida límite de 8 archivos, detección de duplicados y ordenamiento.
- `contracts::tests::s0_from_manifest_parses_and_validates_context_files`: Valida deserialización e integración en manifiestos S0.
- `mission::tests::context_files_block_formatting_and_prompt_injection`: Valida el formato delimitado de los bloques con su sha256, su inclusión en `supervisor_prompt`, `implementer_prompt` y `repair_prompt`, así como la presencia de archivos reales en el listado del supervisor.

### 3.2 Pruebas de Integración End-to-End (`tests/mission_e2e.rs`)
Se añadieron 4 pruebas completas con dobles de prueba (sin consumo de cuota de proveedores LLM):
1. `test_e2e_mission_with_context_files_and_repo_file_listing`:
   - Repositorio con `plantilla/index.html` comprometido en el commit base.
   - Ejecuta misión completa alcanzando estado `VERIFIED`.
   - Comprueba que `evidence.context_files` contiene el SHA256 exacto de la plantilla.
   - Comprueba que todos los recibos de invocación registran dicho mapa de SHA256.
   - Comprueba que el prompt del supervisor contiene los archivos reales del repositorio y no `[]`.
   - Comprueba que tanto el supervisor como el implementador reciben el bloque delimitado con el SHA256 y contenido de la plantilla.
2. `test_e2e_mission_rejects_missing_context_file`:
   - Manifiesto solicita un archivo inexistente en el commit base.
   - Se rechaza la corrida con código `MISSION_CONTEXT_FILES_INVALID`.
3. `test_e2e_mission_rejects_symlink_context_file`:
   - Se crea y compromete un enlace simbólico en git.
   - Se rechaza la corrida con código `MISSION_CONTEXT_FILES_INVALID`.
4. `test_e2e_mission_rejects_context_files_over_size_limit`:
   - Archivo de 25 KB (> 24 KB).
   - Se rechaza la corrida con código `MISSION_CONTEXT_FILES_INVALID`.

---

## 4. Resultados de Verificación

1. **Formato Rust (`cargo fmt`):**
   ```bash
   cd orchestor && cargo fmt --check -p fiber
   # Salida: código 0 (sin diferencias)
   ```

2. **Linter Rust (`cargo clippy`):**
   ```bash
   cd orchestor && cargo clippy -p fiber --all-targets
   # Salida: código 0 (0 advertencias)
   ```

3. **Pruebas de Fiber (`cargo test`):**
   ```bash
   cd orchestor && cargo test -p fiber
   # Resultado:
   # unittests src/lib.rs: 181 pasados, 0 fallidos
   # tests/mission_e2e.rs: 10 pasados, 0 fallidos
   # tests/weir_liverunner_tests.rs: 4 pasados, 0 fallidos
   # Total: 195 pruebas pasadas, 0 fallidas
   ```

4. **Pruebas de la Interfaz UI (`bun test`):**
   ```bash
   cd orchestor/desktop/ui && bun test
   # Resultado:
   # 75 pasados, 0 fallidos (312 expect() calls) en 9 archivos
   ```

---

## 5. Historial de Commits Locales

- `f12664b` `feat(fiber): validar campo opcional context_files en manifiesto S0`
- `641fcc3` `feat(fiber): inyectar context_files y listar repo files en supervisor`
- `8e2d851` `test(fiber): pruebas e2e para context_files, listado repo supervisor y limites`
- `2357502` `style(fiber): formatear tests/mission_e2e.rs con cargo fmt`

---

## 6. Estado y Compatibilidad

- **Entorno probado:** macOS (Darwin x86_64).
- **Windows sin probar**.

LISTO
