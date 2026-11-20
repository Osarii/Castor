# Informe: Port de la Interfaz de Trabajo Persistente a Castor

**Rama:** `gravity/pers-ui`  
**Fecha:** 2026-11-20  
**Alcance:** Interfaz de usuario Svelte 5 y servicios cliente (`prototipo/src/lib/modulos/persistente/**`, `prototipo/src/lib/servicios/objetivos.ts`, `prototipo/src/lib/servicios/objetivos.test.ts`, y cableado en `DetalleTrabajo.svelte`).

---

## 1. Qué se hizo

Se implementó la interfaz de usuario completa y el servicio cliente para el trabajo persistente en Castor, respetando de manera estricta el contrato formal definido en `docs/objetivos-contrato.md`, la dirección de diseño **«Taller»** y los tokens de estilo de `prototipo/src/app.css` (clases `.tablero`, `.blq`, `.badge-est`, `.mono`, paleta semántica `--lima`, `--ambar`, `--azul`, etc.).

### Componentes y Servicios Desarrollados:

1. **Servicio y tipos del contrato (`prototipo/src/lib/servicios/objetivos.ts`):**
   - Tipos de datos alineados con el backend Rust: `ModoObjetivo` (`supervisado`, `semiautonomo`, `autonomo_controlado`), `EstadoObjetivo` (`pausado`, `en_curso`, `esperando_operador`, `verificado`, `cancelado`, `bloqueado`), `EstadoTarea` (`pendiente`, `esperando_aprobacion`, `en_curso`, `verificada`, `fallida`, `descartada`, `bloqueada`), `VentanaUtc`, `PoliticaObjetivo`, `TareaInput`, `NuevoObjetivoInput`, `TareaObjetivo`, `ObjetivoPersistente`, `EventoObjetivo`, `PropuestaDivision`, `DiagnosticoProveedores`, `DiagnosticoPlanHost`, `CasoMemoria`.
   - **Validaciones puras en cliente:**
     - Validación rigurosa de `solicitud_id` (formato UUID).
     - Validación de longitud y contenido de títulos y criterios.
     - Detección de ciclos de dependencias entre tareas mediante ordenación topológica (algoritmo de Kahn).
     - Validación del manifiesto S0 (`orchestor.mission/v1`, asignaciones, alcance).
     - Exclusión obligatoria de archivos de aceptación (`archivos_aceptacion`) del alcance de escritura (`authorized_files` y `write_scope`).
     - Validación de formato SHA-1 hexadecimal de 40 caracteres para base commits de Git (`validarShaGit`).
   - Mapeo de estados y etiquetas en español neutro (`etiquetaEstadoObjetivo`, `etiquetaEstadoTarea`, `etiquetaModo`).
   - Detección y señalización para el operador humano (`requiereAtencionOperador`, `siguientePasoTarea`).
   - Cliente unificado hacia Tauri: todas las operaciones despachan exclusivamente al comando `invoke('objetivos', { accion, datos })`.

2. **Módulo de Interfaz Svelte 5 (`prototipo/src/lib/modulos/persistente/**`):**
   - **`TrabajoPersistente.svelte`:** Tablero maestro con la clase `.tablero`.
     - Resumen general y estadísticas de objetivos (en ejecución, esperando operador, en pausa, verificados).
     - **Avisos prominentes de operador:** Banner reactivo cuando algún objetivo o tarea requiere intervención humana (`esperando_operador`, `esperando_aprobacion`, `bloqueada`).
     - Lista maestro con búsqueda y filtros por estado.
     - Estados vacíos claros para cuando no hay objetivos guardados o no hay coincidencias.
     - Errores mostrados tal cual provienen del comando Tauri sin ocultamiento ni datos inventados.
   - **`DetalleObjetivo.svelte`:** Panel de detalle para el objetivo seleccionado.
     - Información de política (modo, intentos por agente, intentos totales, estancamiento, vencimiento UTC, invocaciones reservadas).
     - Controles de ciclo de vida del objetivo: `Autorizar y continuar`, `Pausar nuevos intentos`, `Cancelar objetivo`, `Ver eventos e historial`.
     - Reordenación segura de tareas en el plan (cuando el objetivo está en pausa) respetando dependencias y revisión.
     - Guardado de configuración como plantilla reutilizable.
     - Lista de tareas con desglose de intentos por agente y totales, motivos, guías de siguiente paso y uso de invocaciones/duración.
     - Acciones por tarea: autorizar intento, descartar tarea, revisión de recuperación tras reinicio (`revisar_recuperacion`), y confirmación de integración de commit base de dependencias (`confirmar_integracion`).
   - **`CrearObjetivo.svelte`:** Asistente de creación de objetivos persistentes.
     - Generación automática de `solicitud_id` (UUID).
     - Configuración de políticas de autonomía, límites de reintentos, estancamiento y ventanas horarias UTC.
     - Formulario guiado o entrada directa de plan JSON.
     - Selección de implementadores (`codex`, `antigravity`) con manifiestos S0 validados.
     - Botón de **Validar y previsualizar** (`accion: 'previsualizar'`) y guardado en pausa (`accion: 'crear'`).
   - **`ModalDivision.svelte`:** Diálogo para proponer y aplicar división de tareas por alcance de archivos en N grupos (2–8), mostrando huella SHA-256 criptográfica y subtareas calculadas.
   - **`ModalEventos.svelte`:** Historial cronológico de eventos del objetivo y reporte consolidado de auditoría.
   - **`DiagnosticoProveedores.svelte`:** Comprobación en vivo del estado de los proveedores (`codex`, `antigravity`, `claude`), compatibilidad del host y formulario para registrar observaciones de validación del operador humano.
   - **`MemoriaSemantica.svelte`:** Consulta de soluciones integradas y verificadas por identificador de proyecto y commit base.

3. **Cableado en `DetalleTrabajo.svelte`:**
   - Botón minimalista «Trabajo persistente» en el encabezado del detalle del trabajo (`.meta-top`).
   - Apertura de la vista de trabajo persistente en contexto (pasando `trabajoId` y `trabajoTitulo`), con botón de retorno para volver al trabajo.

4. **Batería de pruebas unitarias (`prototipo/src/lib/servicios/objetivos.test.ts`):**
   - 20 pruebas unitarias con `bun:test` que cubren:
     - Validación de SHA-1.
     - Detección de ciclos en dependencias de tareas (auto-dependencia, ciclo A->B->A, referencias inválidas).
     - Validación de contratos de manifiesto S0 y exclusión de archivos de aceptación.
     - Validación completa de entrada de objetivo (límites, políticas, agentes soportados).
     - Mapeo de etiquetas y estados en español neutro.
     - Detección de estados que requieren operador y guía contextual de siguiente paso.

---

## 2. API pública que se deja para integrarse con los demás

El servicio expone las siguientes funciones y tipos desde `prototipo/src/lib/servicios/objetivos.ts`:

### Métodos del servicio (`servicioObjetivos`):
- `listar(): Promise<ObjetivoPersistente[]>`
- `previsualizar(datos: NuevoObjetivoInput): Promise<VistaPreviaObjetivo>`
- `crear(datos: NuevoObjetivoInput): Promise<ObjetivoPersistente>`
- `continuar(id: string): Promise<ObjetivoPersistente>`
- `pausar(id: string): Promise<ObjetivoPersistente>`
- `cancelar(id: string): Promise<ObjetivoPersistente>`
- `aprobarTarea(id: string, tarea: string): Promise<ObjetivoPersistente>`
- `descartarTarea(id: string, tarea: string): Promise<ObjetivoPersistente>`
- `revisarRecuperacion(id: string, tarea: string): Promise<ObjetivoPersistente>`
- `confirmarIntegracion(id: string, tarea: string, base_commit: string): Promise<ObjetivoPersistente>`
- `reordenarPlan(id: string, revision: number, orden: string[]): Promise<ObjetivoPersistente>`
- `proponerDivision(id: string, tarea: string, revision: number, grupos: number): Promise<PropuestaDivision>`
- `aplicarDivision(id: string, tarea: string, revision: number, huella: string, subtareas?: unknown[]): Promise<unknown>`
- `eventos(id: string): Promise<EventoObjetivo[]>`
- `reporte(id: string): Promise<Record<string, unknown>>`
- `memoria(proyecto: string, base_commit: string): Promise<CasoMemoria[]>`
- `comprobarProveedores(): Promise<DiagnosticoProveedores>`
- `comprobarPlanHost(id?: string): Promise<DiagnosticoPlanHost>`
- `registrarValidacionHost(id: string, observacion: Record<string, unknown>): Promise<unknown>`
- `listarPlantillas(): Promise<unknown>`
- `guardarPlantilla(id: string, nombre: string): Promise<unknown>`

### Funciones puras de validación y utilidades:
- `validarNuevoObjetivo(nuevo: NuevoObjetivoInput): { ok: boolean; error?: string }`
- `validarManifiestoMision(manifiesto: unknown): { ok: boolean; error?: string }`
- `validarShaGit(sha: string): boolean`
- `detectarCicloDependencias(tareas: Array<{ id: string; depende_de?: string[] }>): { hayCiclo: boolean; error?: string }`
- `etiquetaEstadoObjetivo(estado: EstadoObjetivo | string): string`
- `etiquetaEstadoTarea(estado: EstadoTarea | string): string`
- `etiquetaModo(modo: ModoObjetivo | string): string`
- `requiereAtencionOperador(obj: ObjetivoPersistente): boolean`
- `siguientePasoTarea(t: TareaObjetivo, limiteTotales: number): string`

### Componente Svelte exportado:
- `<TrabajoPersistente {trabajoId} {trabajoTitulo} {alCerrar} />` desde `$lib/modulos/persistente/TrabajoPersistente.svelte`.

---

## 3. Estado de verificación

### Verificado:
- **`bun test` en `prototipo/`:** 149 pruebas en verde (incluyendo las 20 nuevas de `objetivos.test.ts`), 0 fallos.
- **`bunx --bun svelte-check --tsconfig ./tsconfig.json` en `prototipo/`:** **0 errores, 0 advertencias** en 982 archivos analizados.
- **`bun scripts/lineas.ts`:** Todos los archivos nuevos (`persistente/**` y `objetivos*`) se encuentran por debajo de 850 líneas, cumpliendo el límite del proyecto (950 líneas).
- **`cargo test --offline` en `prototipo/fiber-rs`:** 132 pruebas en verde (121 unitarias de `lib.rs`, 1 de `main.rs`, 10 de integración en `tests/objetivos_persistentes.rs`, 0 fallos).
- **`cargo clippy --offline --all-targets -- -D warnings` en `prototipo/fiber-rs`:** 0 advertencias, 0 errores.
- **Alcance git limpio:** Modificaciones estrictamente limitadas a `prototipo/src/lib/modulos/trabajos/DetalleTrabajo.svelte` (wiring) y los archivos nuevos en `persistente/` y `servicios/`.

### NO verificado:
- **Ejecución visual de la ventana Tauri:** Al tratarse de un entorno headless sin display activo ni sesión interactiva del operador, no se interactuó con la ventana nativa de Tauri.
- **Llamadas a agentes reales con consumo de cuota:** No se invocaron agentes reales de pago (Claude Code, Codex o Antigravity externos); todas las validaciones se apoyaron en la especificación formal del contrato y pruebas automatizadas offline.
