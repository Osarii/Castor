# Trabajo persistente: primera implementación y evolución

## Implementado

Fiber conserva objetivos y tareas en `WEIR_DATA_DIR/objetivos.sqlite3` mediante
SQLite WAL, sincronización FULL y transacciones que guardan estado y eventos juntos.
Los intentos y misiones anteriores sobreviven al reinicio. El UUID `solicitud_id`
evita que repetir la creación produzca otro objetivo; reutilizarlo con parámetros
modificados se rechaza. El diario incluye snapshots y avisos humanos consultables.

Un trabajador dentro de `weir-server` o Weir Desktop ejecuta las misiones existentes.
Un bloqueo de archivo del sistema operativo impide dos trabajadores para el mismo
directorio. No instala servicios ni inicia modelos o misiones durante la compilación.
Cerrar una ventana no garantiza continuidad si también termina el proceso Tauri;
para trabajo sin interfaz debe mantenerse `weir-server` activo.

### Contrato y controles

- Los objetivos se crean en pausa. Solo una acción del operador los autoriza.
- Supervisado: pausa tras una tarea verificada o un fallo.
- Semiautónomo: avanza por tareas autorizadas; un fallo requiere decisión humana.
- Autónomo controlado: reintenta fallos de implementación y sustituye agentes
  dentro de variantes previamente autorizadas. No modifica permisos ni el plan.
- Valores iniciales: 3 intentos por agente, 6 totales, 1 sustitución y pausa ante
  2 firmas de error iguales. El contador total nunca se reinicia al sustituir.
- Cada intento es una misión con `budget.max_repairs: 0`, evitando reparaciones
  adicionales fuera del contador del objetivo. Se conservan los presupuestos S0.
- Las variantes mantienen el mismo manifiesto salvo implementador y agente de
  asignaciones. Solo se soportan los implementadores existentes Codex/Antigravity.
- Dependencias en orden topológico. Una dependencia verificada aún requiere integrar
  su candidato: el trabajador bloquea la tarea dependiente sin gastar intentos hasta
  disponer de integración explícita y un nuevo manifiesto base. No confunde VERIFIED
  con APPLIED. Las tareas independientes pueden avanzar.
- Solo resultados con veredicto VERIFIED, pruebas ejecutadas, alcance limpio,
  auditoría PASS y terminación confirmada pueden marcar una tarea verificada.
- Fallos de permisos, infraestructura, seguridad y resultados desconocidos no
  generan sustituciones ciegas. La lista de fallos reparables es cerrada.
- Pausar impide nuevos despachos; no mata la misión activa. Cancelar solicita su
  cancelación y conserva la comprobación de terminación antes de liberar el motor.
- Fiber guarda el ID de misión antes de despachar. Al regresar el ejecutor, escribe
  el resultado final en `WEIR_DATA_DIR/objetivos-resultados/`. Tras reiniciar,
  Fiber reconcilia la reserva si el registro coincide con el ID y manifiesto y
  confirma la terminación. Una misión sin ese registro válido queda bloqueada
  sin repetirse, incluso si el operador cancela el objetivo.

El primer panel está en Avanzado → Trabajo persistente. Crea objetivos de una
sola tarea con un manifiesto S0 proporcionado por el operador y un reemplazo opcional.
La API admite varias tareas y dependencias. No interpreta lenguaje natural como
un plan ejecutable. Los criterios escritos deben estar cubiertos por las pruebas
y el auditor del manifiesto: el texto por sí mismo no demuestra aceptación.
Las misiones generan candidatos y evidencia; no aplican automáticamente cambios
al repositorio principal ni a las tareas dependientes.

### API compartida web/escritorio

`POST /api/objetivos` y comando Tauri `objetivos` comparten backend y argumentos:

```json
{"accion":"listar","datos":{}}
```

Acciones: `crear`, `listar`, `eventos`, `continuar`, `pausar`, `cancelar`,
`aprobar_tarea`. Las acciones de objetivo requieren `datos.id`; aprobar requiere
además `datos.tarea`. `crear` recibe:

```json
{
  "solicitud_id": "UUID generado una vez por solicitud",
  "titulo": "Objetivo verificable",
  "politica": {
    "modo": "supervisado",
    "intentos_por_agente": 3,
    "intentos_totales": 6,
    "sustituciones": 1,
    "estancamiento": 2
  },
  "tareas": [{
    "id": "principal",
    "criterio": "Criterio cubierto por las pruebas del manifiesto",
    "depende_de": [],
    "variantes": [{"agente":"codex","manifiesto":"OBJETO S0 válido, no string"}]
  }]
}
```

La API conserva la autenticación existente. El backend simulado no permite
continuar ni aprobar objetivos. El backend real exige `WEIR_EJECUTOR=real` para
habilitar despacho; cambiar esa configuración no invalida las protecciones S0.
No hay endpoint para que una IA declare una tarea verificada o cambie sus límites.

## Ejecución y comprobación

Desde `orchestor`:

```sh
cargo test --locked -p fiber --test objetivos_persistentes
cargo test --locked -p fiber --lib server::tests
cd desktop/ui
bun test
bun run build
```

Para desarrollo sin ejecutar proveedores: compilar `cargo build --locked -p fiber
--bin weir-server` y arrancar con un directorio de datos local, autenticación
configurada y `WEIR_UI_DIR` apuntando a `desktop/ui/dist`. No definir el ejecutor
real para inspeccionar objetivos. Para habilitar trabajo real se necesitan las
CLI autenticadas y un host que supere los controles de aislamiento de Fiber.

## Pendiente: no confundir con autonomía prolongada terminada

1. Resolver incompatibilidades del entorno Linux: propietario de `/usr/bin/git`
   y confirmación de terminación de grupos. No se relajan esas comprobaciones.
2. Reconciliar las ejecuciones cuyo proceso terminó antes de escribir el registro
   final. Hoy requieren diagnosticar el estado del host, incluidos los procesos
   y los cambios que pudieran quedar. Los resultados finales guardados se
   reconcilian al reiniciar.
3. Servicio administrado por el sistema operativo, horario, ventanas de trabajo,
   reinicio de servicio y límites acumulados de tiempo/consumo del objetivo.
4. Traspaso de diagnóstico al reemplazo y exigencia de nueva hipótesis por intento.
   Actualmente se conservan referencias a evidencia; el prompt no recibe todavía
   un paquete de traspaso adicional ni un cambio automático de estrategia.
5. Replanificación versionada con aprobaciones ligadas al alcance; clasificación
   de riesgo y verificación proporcional; diseño de criterios verificables.
6. Memoria de soluciones versionadas, consulta mediante Castor y comprobación de
   vigencia. No se almacena una respuesta del modelo como solución verificada.
7. Integración y reversión explícitas de candidatos, concurrencia sin conflictos,
   simulación previa del plan y edición de DAG desde la interfaz.
8. Avisos de aplicación enriquecidos usando los adaptadores existentes, sin correo
   ni servicios externos. Ya existe el evento durable `aviso_humano`.
9. Prueba sostenida de varios días con reinicios, fallos y proveedores reales;
   empaquetado y prueba de la interfaz nativa en un host compatible.

La primera implementación no programa sprints diarios, publica cambios, despliega,
modifica pruebas para obtener verde ni concede permisos nuevos a los agentes.

## Evidencia de esta entrega

- Pruebas de políticas/persistencia: 15 pasan, incluido cierre forzado de un proceso.
- API/auth del servidor: 7 pasan.
- Interfaz: 77 pasan y compilación Vite correcta.
- Comprobación HTTP real: creación, repetición idempotente, rechazo de cambios de
  solicitud, listado, eventos, UI y rechazo del ejecutor simulado correctos.
- Suite original Fiber: 155 pasan y 42 fallan, reproduciendo los problemas previos
  de validación del propietario de Git y confirmación de terminación.
- Comprobación de escritorio bloqueada por ausencia de glib-2.0 en el entorno.
- No se ejecutaron proveedores reales ni pruebas sostenidas de varios días.
