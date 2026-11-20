# Trabajo persistente en Castor: contrato

Referencia (solo lectura): rama `amigo/feat-yubran`, `orchestor/docs/roadmap/autonomia-persistente.md` y `orchestor/fiber/src/{autonomia,objetivos,objetivos_store,objetivo_*,misiones_activas,safe_git}.rs`. Es el Fiber de Weir (otro código): aquí se REESCRIBE sobre `prototipo/fiber-rs` (trait `EjecutorMision` en `runner.rs`, `ManifiestoMision` en `mission.rs`, plantillas en `plantillas.rs`). No se copia su `FiberBackend`.

## Decisiones
- Almacén: JSON atómico (temporal + fsync + renombrar) detrás del trait `ObjetivosStore`; cambiar a SQLite después debe ser trivial. Bloqueo de archivo exclusivo por carpeta de datos (un solo trabajador). Fuente de verdad local; el espejo a Supabase es una fase posterior.
- Los objetivos se crean en pausa; solo el operador los autoriza. Ninguna IA puede declarar una tarea verificada ni cambiar límites. Solo VERIFIED con pruebas ejecutadas, alcance limpio, auditoría PASS y terminación confirmada marca una tarea verificada.
- Se registra el intento (id de misión, presupuesto, evento) ANTES de entregarlo al ejecutor, en una sola escritura atómica.
- Cada intento es una misión con `budget.max_repairs = 0`; el ciclo exterior administra reintentos.

## Comando Tauri y API
`invoke('objetivos', { accion: string, datos: object })` devuelve JSON. Acciones: `listar`, `previsualizar`, `crear`, `eventos`, `reporte`, `continuar`, `pausar`, `cancelar`, `aprobar_tarea`, `descartar_tarea`, `revisar_recuperacion`, `confirmar_integracion` (tarea, base_commit), `reordenar_plan` (revision, orden), `memoria` (proyecto, base_commit), `proponer_division` (id, tarea, revision, grupos), `aplicar_division` (+ huella), `comprobar_proveedores`, `comprobar_plan_host`, `registrar_validacion_host`. Las acciones sobre un objetivo reciben `datos.id`.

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
