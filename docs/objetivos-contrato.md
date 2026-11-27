# Trabajo persistente en Quimera: contrato

Referencia (solo lectura): rama `amigo/feat-yubran`, `orchestor/docs/roadmap/autonomia-persistente.md` y `orchestor/fiber/src/{autonomia,objetivos,objetivos_store,objetivo_*,misiones_activas,safe_git}.rs`. Es el Fiber de Weir (otro código): aquí se REESCRIBE sobre `prototipo/fiber-rs` (trait `EjecutorMision` en `runner.rs`, `ManifiestoMision` en `mission.rs`, plantillas en `plantillas.rs`). No se copia su `FiberBackend`.

## Decisiones
- Almacén: JSON atómico (temporal + fsync + renombrar) detrás del trait `ObjetivosStore`; cambiar a SQLite después debe ser trivial. Bloqueo de archivo exclusivo por carpeta de datos (un solo trabajador). Fuente de verdad local; el espejo a Supabase es una fase posterior.
- Los objetivos se crean en pausa; solo el operador los autoriza. Ninguna IA puede declarar una tarea verificada ni cambiar límites. Solo VERIFIED con pruebas ejecutadas, alcance limpio, auditoría PASS y terminación confirmada marca una tarea verificada.
- Se registra el intento (id de misión, presupuesto, evento) ANTES de entregarlo al ejecutor, en una sola escritura atómica.
- Cada intento es una misión con `budget.max_repairs = 0`; el ciclo exterior administra reintentos.

## Comando Tauri y API
`invoke('objetivos', { accion: string, datos: object })` devuelve JSON. Acciones: `listar`, `previsualizar`, `crear`, `eventos`, `reporte`, `continuar`, `pausar`, `cancelar`, `aprobar_tarea`, `descartar_tarea`, `revisar_recuperacion`, `confirmar_integracion` (tarea, base_commit), `reordenar_plan` (revision, orden), `memoria` (proyecto, base_commit), `proponer_division` (id, tarea, revision, grupos), `aplicar_division` (+ huella), `comprobar_proveedores`, `comprobar_plan_host`, `registrar_validacion_host`. Las acciones sobre un objetivo reciben `datos.id`.

`invoke('crear_objetivo_por_fases', { prompt, repo, plantilla, max_fases_por_corrida? })` crea un objetivo pausado con una tarea por cada fase guardada por `planificar_fases` para ese prompt, repositorio y HEAD actual. El límite opcional debe ser un entero positivo y se aplica por corrida. `plantilla` tiene el contrato de `crear` y exactamente una tarea, que sirve de base para política, agente, proyecto y comando de pruebas. Cada fase reemplaza el criterio y el alcance de escritura de esa tarea; se limpian los archivos de aceptación de la plantilla porque pueden solaparse con el alcance específico de fase. Rechaza fases sin archivos, alcances inválidos, más de una asignación por variante y planes ausentes u obsoletos; nunca ejecuta una misión. Devuelve el mismo JSON que `objetivos('crear')`. La UI debe llamar `objetivos('continuar', { id, confirmado: true })`, luego `objetivos('aprobar_tarea', { id, tarea: 'fase-1', confirmado: true, origen: 'interfaz' })`. Entre fases, después de verificar e integrar la anterior, debe llamar `objetivos('confirmar_integracion', { id, tarea: 'fase-2', base_commit: '<SHA integrado>' })` y aprobar la nueva tarea. La dependencia bloquea la fase siguiente hasta que la anterior esté verificada y su base integrada. Los objetivos existentes de una sola tarea conservan su flujo.

Creación (`previsualizar` y `crear` reciben lo mismo):
```json
{
  "solicitud_id": "UUID",
  "titulo": "Objetivo verificable",
  "politica": {
    "modo": "supervisado | semiautonomo | autonomo_controlado",
    "concurrencia_maxima_fases": 1,
    "repartir_cuentas": false,
    "intentos_por_agente": 3, "intentos_totales": 6, "sustituciones": 1, "estancamiento": 2,
    "max_invocaciones": 18,
    "ventanas_utc": [{"dias":[1,2,3,4,5],"inicio":480,"fin":1080}]
  },
  "tareas": [{
    "id": "principal", "criterio": "…", "depende_de": [], "revision_manual": true, "cuenta": "id-cuenta-opcional",
    "archivos_aceptacion": ["tests/aceptacion.test.js"],
    "variantes": [{"agente":"codex","manifiesto":{ "...ManifiestoMision válido (objeto)..." }}]
  }]
}
```

`concurrencia_maxima_fases` acepta un entero entre 1 y 4; 1 conserva el límite
actual. `repartir_cuentas` está reservado para cuando el objetivo guarde varias
cuentas elegibles por proveedor. `cuenta` aplica al proveedor implementador de
la tarea y aparece en `listar`. El ajuste global local usa
`concurrencia_fases.json`, también entre 1 y 4 y con valor predeterminado 1.

Para habilitar concurrencia segura en el mismo proyecto, cada fase debe usar una
rama `castor/fase/<run_id>` y su worktree, creada desde `base_commit`. Solo se
pueden ejecutar a la vez fases independientes en el DAG y con `write_scope`
disjuntos. La integración debe seguir la compuerta única
`confirmar_integracion`: nunca se integran dos fases a la vez. Si la integración
mueve `base_commit`, las fases aún no iniciadas deben revalidar su manifiesto
contra la nueva base antes de ejecutarse.
Implementación: con `concurrencia_maxima_fases` > 1, límite global > 1 y modo no supervisado, `continuar` ejecuta
fases independientes a la vez, cada una en `castor/fase/<run_id>`; `listar` incluye `rama_fase`, `commit_fase` e
`integrada_en`. `confirmar_integracion { id, tarea }` (sin `base_commit`) integra la rama de una fase verificada, serializada
y con detección de conflictos; `cancelar_fase { id, tarea }` cancela solo esa fase. Detalle en `informe_concurrencia_real.md`.

Estados de objetivo: `pausado`, `en_curso`, `esperando_operador`, `verificado`, `cancelado`, `bloqueado`. Estados de tarea: `pendiente`, `esperando_aprobacion`, `en_curso`, `verificada`, `fallida`, `descartada`, `bloqueada`. Cada fila de `listar` incluye id, titulo, estado, politica, tareas (con intentos por agente y totales) y avisos.

### Actividad por archivo

`objetivos-actividad/<run>.jsonl` y `actividad_corrida(mision, desde)` conservan `salida` y `fin`. Durante cada invocación se consulta el diff contra la base cada 500 ms y una vez al terminar. Cada patch distinto agrega un `PasoActividad` con `tipo: "archivo"`, `ruta` relativa al repositorio, `cuerpo_tipo: "diff"` y `cuerpo` con el patch Git. `id` es único en la corrida; `en_curso` indica si el agente seguía ejecutándose al observarlo. La UI debe actualizar el diff por `ruta` con el último evento y avanzar `desde` usando `total`.

Un `cuerpo` vacío indica que el archivo volvió a la base y permite limpiar su diff en la UI. Los patches incluyen archivos nuevos y eliminados, omiten `.DS_Store` y no modifican el índice del usuario. Se limitan a 32 KiB por archivo (UTF-8); `subtitulo` anuncia truncamiento. Son instantáneas acumuladas contra la base, no incrementos para concatenar. Los eventos de texto conservan su límite de 4096 bytes. Los cambios fugaces entre muestras pueden no observarse; errores de lectura se registran en stderr sin interrumpir al agente.

### Inicio de sesión de Antigravity (`agy`)

`invoke('agy_iniciar_sesion')` abre una Terminal interactiva y ejecuta `agy`; Antigravity presenta allí su flujo de Google. El CLI no ofrece un subcomando de login. Tras completar el acceso, las credenciales quedan en el perfil normal del usuario y los siguientes objetivos reutilizan esa sesión. `invoke('agy_estado_sesion')` no inicia una tarea ni consulta el modelo: como el CLI no expone una consulta de sesión, devuelve `sesion_iniciada: false` y detalle de estado no comprobable (o instalación ausente).

En macOS, Seatbelt permite escribir al usuario de `/private/var/folders` derivado de `TMPDIR` para que `agy -p` pueda autenticar mediante el Llavero; es el mismo permiso que usa Claude. Codex no lo recibe. `ORCHESTOR_AGY_KEYCHAIN_CLI=1` sigue siendo necesario para permitir ejecutar `/usr/bin/security` desde el sandbox.

Si una ejecución de supervisor, implementador o auditor detecta el aviso de autenticación más la URL de callback o la solicitud de código, cancela inmediatamente el proceso y devuelve `AGY_AUTH_REQUIRED: Antigravity no tiene sesión iniciada; inicia sesión una vez y vuelve a lanzar`. No reintenta. La línea con la URL OAuth no se guarda en el JSONL. La interfaz debe conectar `agy_iniciar_sesion`, mostrar el resultado de `agy_estado_sesion` como no comprobable, y presentar el error de la tarea con una acción para abrir Terminal y volver a lanzarla manualmente.

Las sesiones sin pantalla reciben `--settings` con permisos `command(...)` limitados a `ls`, `pwd`, `cat`, `head`, `tail`, `grep`, `find`, `git status`, `git diff`, `git log` y `sleep`; no se habilita `--dangerously-skip-permissions`.
