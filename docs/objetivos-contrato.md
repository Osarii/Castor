# Trabajo persistente en Castor: contrato

Referencia (solo lectura): rama `amigo/feat-yubran`, `orchestor/docs/roadmap/autonomia-persistente.md` y `orchestor/fiber/src/{autonomia,objetivos,objetivos_store,objetivo_*,misiones_activas,safe_git}.rs`. Es el Fiber de Weir (otro código): aquí se REESCRIBE sobre `prototipo/fiber-rs` (trait `EjecutorMision` en `runner.rs`, `ManifiestoMision` en `mission.rs`, plantillas en `plantillas.rs`). No se copia su `FiberBackend`.

## Decisiones
- Almacén: JSON atómico (temporal + fsync + renombrar) detrás del trait `ObjetivosStore`; cambiar a SQLite después debe ser trivial. Bloqueo de archivo exclusivo por carpeta de datos (un solo trabajador). Fuente de verdad local; el espejo a Supabase es una fase posterior.
- Los objetivos se crean en pausa; solo el operador los autoriza. Ninguna IA puede declarar una tarea verificada ni cambiar límites. Solo VERIFIED con pruebas ejecutadas, alcance limpio, auditoría PASS y terminación confirmada marca una tarea verificada.
- Se registra el intento (id de misión, presupuesto, evento) ANTES de entregarlo al ejecutor, en una sola escritura atómica.
- Cada intento es una misión con `budget.max_repairs = 0`; el ciclo exterior administra reintentos.

## Comando Tauri y API
`invoke('objetivos', { accion: string, datos: object })` devuelve JSON. Acciones: `listar`, `previsualizar`, `crear`, `eventos`, `reporte`, `continuar`, `pausar`, `cancelar`, `aprobar_tarea`, `descartar_tarea`, `revisar_recuperacion`, `confirmar_integracion` (tarea, base_commit), `reordenar_plan` (revision, orden), `memoria` (proyecto, base_commit), `proponer_division` (id, tarea, revision, grupos), `aplicar_division` (+ huella), `comprobar_proveedores`, `comprobar_plan_host`, `registrar_validacion_host`. Las acciones sobre un objetivo reciben `datos.id`.

`invoke('crear_objetivo_por_fases', { prompt, repo, plantilla })` crea un objetivo pausado con una tarea por cada fase guardada por `planificar_fases` para ese prompt, repositorio y HEAD actual. `plantilla` tiene el contrato de `crear` y exactamente una tarea, que sirve de base para política, agente, proyecto y comando de pruebas. Cada fase reemplaza el criterio y el alcance de escritura de esa tarea; se limpian los archivos de aceptación de la plantilla porque pueden solaparse con el alcance específico de fase. Rechaza fases sin archivos, alcances inválidos, más de una asignación por variante y planes ausentes u obsoletos; nunca ejecuta una misión. Devuelve el mismo JSON que `objetivos('crear')`. La UI debe llamar `objetivos('continuar', { id, confirmado: true })`, luego `objetivos('aprobar_tarea', { id, tarea: 'fase-1', confirmado: true, origen: 'interfaz' })`. Entre fases, después de verificar e integrar la anterior, debe llamar `objetivos('confirmar_integracion', { id, tarea: 'fase-2', base_commit: '<SHA integrado>' })` y aprobar la nueva tarea. La dependencia bloquea la fase siguiente hasta que la anterior esté verificada y su base integrada. Los objetivos existentes de una sola tarea conservan su flujo.

Creación (`previsualizar` y `crear` reciben lo mismo):
```json
{
  "solicitud_id": "UUID",
  "titulo": "Objetivo verificable",
  "politica": {
    "modo": "supervisado | semiautonomo | autonomo_controlado",
    "intentos_por_agente": 3, "intentos_totales": 6, "sustituciones": 1, "estancamiento": 2,
    "max_invocaciones": 18,
    "ventanas_utc": [{"dias":[1,2,3,4,5],"inicio":480,"fin":1080}]
  },
  "tareas": [{
    "id": "principal", "criterio": "…", "depende_de": [], "revision_manual": true,
    "archivos_aceptacion": ["tests/aceptacion.test.js"],
    "variantes": [{"agente":"codex","manifiesto":{ "...ManifiestoMision válido (objeto)..." }}]
  }]
}
```
Estados de objetivo: `pausado`, `en_curso`, `esperando_operador`, `verificado`, `cancelado`, `bloqueado`. Estados de tarea: `pendiente`, `esperando_aprobacion`, `en_curso`, `verificada`, `fallida`, `descartada`, `bloqueada`. Cada fila de `listar` incluye id, titulo, estado, politica, tareas (con intentos por agente y totales) y avisos.

### Actividad por archivo

`objetivos-actividad/<run>.jsonl` y `actividad_corrida(mision, desde)` conservan `salida` y `fin`. Durante cada invocación se consulta el diff contra la base cada 500 ms y una vez al terminar. Cada patch distinto agrega un `PasoActividad` con `tipo: "archivo"`, `ruta` relativa al repositorio, `cuerpo_tipo: "diff"` y `cuerpo` con el patch Git. `id` es único en la corrida; `en_curso` indica si el agente seguía ejecutándose al observarlo. La UI debe actualizar el diff por `ruta` con el último evento y avanzar `desde` usando `total`.

Un `cuerpo` vacío indica que el archivo volvió a la base y permite limpiar su diff en la UI. Los patches incluyen archivos nuevos y eliminados, omiten `.DS_Store` y no modifican el índice del usuario. Se limitan a 32 KiB por archivo (UTF-8); `subtitulo` anuncia truncamiento. Son instantáneas acumuladas contra la base, no incrementos para concatenar. Los eventos de texto conservan su límite de 4096 bytes. Los cambios fugaces entre muestras pueden no observarse; errores de lectura se registran en stderr sin interrumpir al agente.
