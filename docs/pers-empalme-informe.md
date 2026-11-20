# Informe de Entrega: Empalme de Trabajo Persistente en Castor

## Resumen de Cambios

Se completó la integración y conexión de los componentes de trabajo persistente en Castor (`prototipo/fiber-rs`, `prototipo/src-tauri` y la interfaz Svelte en `prototipo/src/lib/`), eliminando valores simulados, stubs y marcadores provisionales, reemplazándolos por llamadas reales según el contrato definido en `docs/objetivos-contrato.md`.

---

## 1. Qué se Enchufó

### En el Motor (`prototipo/fiber-rs/src/autonomia.rs`, `objetivos.rs`, `objetivo_proveedores.rs`):
1. **División de Objetivos y Tareas (`proponer_division` y `aplicar_division`)**:
   - Reemplazo del hash ficticio `sha256_hex("division-vacia")` por llamadas reales a `crate::objetivo_division::proponer_division` y `aplicar_division`.
   - Comprobaciones estrictas: la tarea debe ser pendiente, sin intentos previos ni base integrada; no permite división en manifiestos de plantilla (`plantilla` / `template`).
   - `proponer_division` calcula la huella SHA-256 vinculada a la revisión del plan, organiza las rutas de forma determinista y balanceada, y valida que el presupuesto restante cubra las subtareas y el cierre.
   - `aplicar_division` valida que la revisión del plan y la huella coincidan exactamente con la propuesta vigente, genera las subtareas con dependencias consecutivas, ajusta la tarea original como etapa de cierre y aumenta atómicamente `o.revision_plan`.

2. **Diagnóstico de Proveedores y Host (`comprobar_proveedores` y `comprobar_plan_host`)**:
   - `comprobar_proveedores` delega en `crate::objetivo_proveedores::comprobar_proveedores_json(None)` evaluando ejecutables reales y estado de sesión acotado para Claude, Codex y Antigravity.
   - `comprobar_plan_host` evalúa la confiabilidad de Git en el host (`safe_git::comprobar_git_del_host()`), la compatibilidad de aislamiento (detección de `sandbox-exec` en macOS), la disponibilidad de los proveedores requeridos por el plan o los generales, si existen otros proyectos activos para determinar `espera_turno`, y la cobertura de observaciones registradas en `o.validaciones_host`.

3. **Control Horario y Ventanas UTC (`objetivo_horario`)**:
   - Se unificó el tipo `VentanaUtc` importando `crate::objetivo_horario::VentanaUtc`.
   - `Objetivo::vencio` y `Objetivo::en_horario` delegan en `crate::objetivo_horario::esta_vencido` y `puede_iniciar_con_vencimiento`.
   - Si la hora actual se encuentra fuera de la ventana UTC configurada, el objetivo espera en estado pendiente/pausa sin invocar al ejecutor y **sin marcar error ni fallar**.

4. **Validaciones del Host (`registrar_validacion_host`)**:
   - Implementación de la acción en `comando()`, permitiendo registrar aprobaciones y observaciones del host validadas mediante `ObservacionInput::registrar` o `registrar_con_fecha`.
   - Saneamiento estricto contra caracteres de control y fechas RFC3339.

5. **Reversión Quirúrgica e Integración Segura (`objetivo_reversion` y `confirmar_integracion`)**:
   - Se añadió la acción `preparar_reversion` a `comando()`, invocando `crate::objetivo_reversion::preparar(repo, base, candidato, mision)` y persistiendo el resultado en `tarea.candidato_reversion`.
   - En `confirmar_integracion`, se incorporó la comprobación preventiva mediante `safe_git::es_ancestro` para verificar que la base propuesta no incluya la reversión de una dependencia previa no deseada.

6. **Memoria de Soluciones Históricas (`memoria`)**:
   - Reemplazo del resultado vacío por búsqueda real en el almacén de objetivos persistentes finalizados, recuperando soluciones aprobadas que coincidan con `project.id` y `base_commit`.

7. **Ajuste de Robustez en `objetivo_proveedores`**:
   - Ampliación del timeout acotado por defecto a 5000 ms y fallback seguro de `PATH` para evitar falsos positivos de timeout bajo alta concurrencia de pruebas en macOS.

### En la Interfaz Svelte y Capa de Servicios (`prototipo/src/lib/`):
1. **Servicio (`servicios/objetivos.ts`)**:
   - Incorporación del campo `candidato_reversion?: { commit: string; referencia: string } | null` en el tipo `TareaObjetivo`.
   - Implementación del método `prepararReversion(id: string, tarea: string, candidato: string)` con validación de formato SHA-1 de 40 caracteres.
2. **Componente de Detalle (`modulos/persistente/DetalleObjetivo.svelte`)**:
   - Renderizado de la reversión preparada cuando existe (`t.candidato_reversion`).
   - Formulario interactivo para ingresar el commit candidato y botón `Preparar reversión` disponible para tareas verificadas cuando el objetivo está pausado.
3. **Módulo Principal (`modulos/persistente/TrabajoPersistente.svelte`)**:
   - Conexión del método `prepararReversionTarea` entre el servicio y el componente `DetalleObjetivo`.

---

## 2. Pruebas y Verificación

### Pruebas de Integración Nuevas en Rust (`prototipo/fiber-rs/tests/objetivos_persistentes.rs`):
- `empalme_proponer_y_aplicar_division_real`: prueba el ciclo completo de propuesta con huella ligada a revisión, rechazo de huellas inválidas y aplicación con inserción de subtareas y cierre.
- `empalme_comprobar_proveedores_y_plan_host`: verifica el diagnóstico seguro de proveedores y la evaluación del plan de host.
- `empalme_registrar_validacion_host`: valida el registro de observaciones y el rechazo de notas con caracteres de control.
- `empalme_objetivo_horario_ventanas_utc_y_espera_sin_fallar`: valida que fuera de ventana el objetivo espere sin invocar el ejecutor y sin fallar.
- `empalme_preparar_reversion_y_confirmar_integracion`: comprueba la preparación de reversión con `safe_git` y el rechazo de integración si la base incluye la reversión.
- `empalme_memoria_soluciones_integradas`: valida la recuperación de soluciones históricas coincidentes en proyecto y commit base.

### Pruebas en Frontend (`prototipo/src/lib/servicios/objetivos.test.ts`):
- Pruebas unitarias para validación de formato SHA-1 y llamadas a `prepararReversion` y `confirmarIntegracion`.

### Resultados de Ejecución:
- **`prototipo/fiber-rs`**:
  - `cargo test --offline`: 121 pruebas unitarias lib + 1 prueba main + 16 pruebas de integración (`tests/objetivos_persistentes.rs`), **todas en verde** (0 fallos).
  - `cargo clippy --offline --all-targets -- -D warnings`: **0 advertencias**.
- **`prototipo/src-tauri`**:
  - `cargo test --lib --offline`: 17 pruebas unitarias, **todas en verde** (0 fallos).
  - `cargo clippy --offline --all-targets -- -D warnings`: **0 advertencias**.
- **`prototipo` (Frontend)**:
  - `bun test`: 151 pruebas en 26 archivos, **todas en verde** (0 fallos).
  - `bunx --bun svelte-check --tsconfig ./tsconfig.json`: 982 archivos analizados, **0 errores, 0 advertencias**.

---

## 3. Qué No Se Pudo Verificar

1. **Proveedores de IA reales con cuentas de pago en línea**:
   - No se invocaron agentes reales de Claude, Codex ni Antigravity en servidores remotos ni se consumieron tokens; las comprobaciones se validaron rigurosamente mediante ejecutables de prueba y esquemas deterministas según lo exigido.
2. **Entorno Windows nativo**:
   - La suite fue ejecutada y validada en entorno macOS. Los paths y comportamiento específico de Job Objects de Windows deben validarse en la máquina física con Windows.

---

## 4. Qué Queda

1. Validación visual interactiva en la interfaz de usuario con Tauri corriendo en modo de desarrollo (`bun run tauri dev`) cuando se disponga de la sesión gráfica completa.
2. Comprobación cruzada de compilación y pruebas en el entorno de integración continua para Windows y Linux.
