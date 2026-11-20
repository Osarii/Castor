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
- Dependencias en orden topológico. El operador integra los candidatos y presenta
  el nuevo HEAD. Fiber comprueba que se trata del proyecto registrado, que está
  limpio y que todos los candidatos verificados son ancestros de ese HEAD. Después
  autoriza la nueva base en los manifiestos de la tarea sin ampliar su alcance.
- Solo resultados con veredicto VERIFIED, pruebas ejecutadas, alcance limpio,
  auditoría PASS y terminación confirmada pueden marcar una tarea verificada.
- La comprobación previa de proveedores, aislamiento y base Git puede dejar una
  tarea esperando intervención sin gastar intentos. La lista de fallos
  reparables es cerrada.
- El operador puede descartar una tarea pendiente o fallida sin borrar su
  evidencia ni detener las independientes. Las tareas dependientes esperan.
- Pausar impide nuevos despachos; no mata la misión activa. Cancelar solicita su
  cancelación y conserva la comprobación de terminación antes de liberar el motor.
- Fiber guarda el ID de misión antes de despachar. Al regresar el ejecutor, escribe
  el resultado final en `WEIR_DATA_DIR/objetivos-resultados/`. Tras reiniciar,
  Fiber reconcilia la reserva si el registro coincide con el ID y manifiesto y
  confirma la terminación. Una misión sin ese registro válido queda bloqueada
  sin repetirse, incluso si el operador cancela el objetivo.

Avanzado → Trabajo persistente permite crear una tarea con un manifiesto S0 o
cargar varias mediante JSON. La vista previa valida los manifiestos y muestra las
pruebas, permisos, dependencias y costo de cada intento. Los criterios escritos
deben quedar cubiertos por el contrato de pruebas y el auditor.

Las ventanas UTC controlan cuándo puede iniciarse cada intento. Un vencimiento
opcional pausa el objetivo y solicita cancelación a la misión activa. Un límite
opcional reserva el máximo S0 de invocaciones al despachar y conserva la reserva
tras reiniciar. Las reservas miden capacidad autorizada, no tokens ni cobros.

Al aprobar una tarea de revisión manual se habilita un solo intento. Una tarea
puede proteger archivos de aceptación excluyéndolos del alcance de escritura.
Con el objetivo en pausa se puede cambiar el orden, respetando dependencias y
la revisión vigente. La reordenación mantiene historial y contadores y anula
las aprobaciones pendientes. Los reintentos reciben diagnóstico y referencia
a la misión anterior. El historial incluye informes diarios por fecha UTC.

Con el objetivo en pausa, **Dividir por archivos** genera de dos a ocho grupos
a partir del alcance S0 de una tarea pendiente sin intentos. Fiber ordena las
rutas y propone etapas consecutivas con un subconjunto del alcance para cada
una. La tarea original queda como cierre, con su criterio, manifiestos y
alcance completos. Cada etapa conserva el proyecto, las pruebas, los agentes
permitidos y las protecciones de aceptación. El operador debe integrar cada
candidato y confirmar la base para habilitar la siguiente etapa.

La vista previa indica qué archivos se dejan para el cierre y el mínimo de
invocaciones adicionales. El motor exige confirmar la propuesta con su huella
y la revisión vigente del plan. La división mantiene el objetivo en pausa y
revoca las aprobaciones por intento que estuvieran pendientes. Funciona mejor
cuando una entrega parcial puede superar las pruebas S0. Si todos los cambios
ya están presentes, la misión de cierre sigue sujeta a la regla S0 que exige
un candidato con cambios.

La consulta de memoria devuelve soluciones verificadas del proyecto cuyo
candidato está integrado en el HEAD registrado y cuyos archivos conservan el
contenido del candidato. Así se omiten, por ejemplo, soluciones revertidas.
Los resultados sirven como referencias revisables desde Mission Control.

### API compartida web/escritorio

`POST /api/objetivos` y comando Tauri `objetivos` comparten backend y argumentos:

```json
{"accion":"listar","datos":{}}
```

`previsualizar` y `crear` reciben el mismo objeto. Las acciones sobre un objetivo
reciben `datos.id`. `eventos` y `reporte` consultan el historial. `continuar`,
`pausar` y `cancelar` modifican el estado. `aprobar_tarea`, `descartar_tarea`
y `revisar_recuperacion` reciben también `tarea`. `confirmar_integracion` recibe
`tarea` y `base_commit`. `reordenar_plan` recibe `revision` y `orden` (lista de
identificadores). `memoria` recibe `proyecto` y `base_commit`.
`proponer_division` recibe `id`, `tarea`, `revision` y `grupos`.
`aplicar_division` requiere los mismos campos y la `huella` de la propuesta.

Ejemplo de estructura de creación:

```json
{
  "solicitud_id": "UUID generado una vez por solicitud",
  "titulo": "Objetivo verificable",
  "politica": {
    "modo": "supervisado",
    "intentos_por_agente": 3,
    "intentos_totales": 6,
    "sustituciones": 1,
    "estancamiento": 2,
    "max_invocaciones": 18,
    "ventanas_utc": [{"dias":[1,2,3,4,5],"inicio":480,"fin":1080}]
  },
  "tareas": [{
    "id": "principal",
    "criterio": "Criterio cubierto por las pruebas del manifiesto",
    "depende_de": [],
    "revision_manual": true,
    "archivos_aceptacion": ["tests/aceptacion.test.js"],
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

## Comprobar los proveedores del proyecto

En Avanzado → Trabajo persistente → Preparación del host puede consultar la
disponibilidad local de Claude, Codex y Antigravity, el modo de ejecución, el
ejecutable de aislamiento y la comprobación del binario Git. El diagnóstico
usa el comando `comprobar_proveedores` de la API de objetivos. No inicia
misiones ni verifica credenciales. Las misiones requieren Claude para supervisión
y auditoría y el implementador autorizado en cada manifiesto.

En la cuenta que ejecutará el servicio, instale las CLI oficiales y verifique
`claude --version`, `claude auth status`, `codex --version` y `agy --version`.
Inicie sesión en cada proveedor desde esa cuenta. Use `ORCHESTOR_CLAUDE_BIN`,
`ORCHESTOR_CODEX_BIN` y `ORCHESTOR_AGY_PATH` para rutas absolutas cuando los
binarios no estén en el `PATH` del servicio.

El espacio de usuarios del entorno de desarrollo puede ocultar el propietario
real de Git. Compruebe la ruta y su propietario con el mismo usuario y en el
mismo espacio de usuarios que ejecutará Fiber. El ejecutor Unix debe ver el
UID 0 como propietario del binario Git del sistema y el archivo no puede
permitir escritura de grupo ni de otros. En Linux, detectar Bubblewrap no
sustituye las comprobaciones de los perfiles Seatbelt del ejecutor actual.

### Asistente en Mission Control

Abra **Validar objetivo en el host** dentro del objetivo. En macOS,
`comprobar_plan_host` consulta el estado de sesión de las CLI de Claude y
Codex y señala si el motor tiene ocupado un proyecto del plan. Antigravity
requiere comprobar su sesión manualmente. El resultado del diagnóstico se
distingue de las observaciones que guarda el operador con
`registrar_validacion_host`. Las observaciones son un informe del host y no
cambian el veredicto de ninguna misión.

Desde **Guardar configuración como plantilla** se reutilizan los manifiestos,
criterios, agentes, límites y ventanas. Las plantillas no copian el vencimiento
absoluto, las aprobaciones, el historial de uso ni el informe de validación.
**Reutilizar una plantilla** previsualiza los contratos y crea un objetivo nuevo
en pausa. Los commits base conservados deben seguir vigentes en Git.

**Uso por intento** muestra las invocaciones reservadas por proveedor y las
contadas en los recibos finales, además de la duración del intento. Un intento
sin resultado confirmado muestra su reserva y deja el uso real sin confirmar.

## Continuidad del servicio

En Linux se puede usar la unidad [weir-server.service](../../infra/oracle/weir-server.service)
en un host compatible. La unidad detiene el grupo de procesos al apagar el
servicio y conserva el directorio de datos. La disponibilidad de un servicio
Linux no habilita el aislamiento Seatbelt requerido por las misiones actuales.

En macOS, compile la interfaz y el binario `weir-server`. Copie la plantilla
[com.weir.server.plist](../../infra/macos/com.weir.server.plist) en
`~/Library/LaunchAgents/`. Ajuste las rutas absolutas y el `PATH` para que
incluya las CLI autenticadas de la cuenta que ejecutará Fiber. Cree el
directorio de datos y un token privado de 64 caracteres hexadecimales
(por ejemplo, con `umask 077` y `openssl rand -hex 32` redirigido al archivo).
Valide el archivo con `plutil -lint` y cárguelo con
`launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/com.weir.server.plist`.
El agente de usuario arranca al iniciar sesión y el motor escucha solo en
loopback según la plantilla. Use un solo trabajador por directorio de datos.

Tras un reinicio de sistema, el operador puede revisar explícitamente una
ejecución sin resultado final si el registro contiene un identificador de
arranque anterior y Fiber confirma el HEAD original limpio. Revise además
los cambios que hubieran quedado en worktrees aislados antes de aprobar otro
intento. En sistemas sin identificador de arranque compatible, y en reservas
antiguas que carecen de él, el bloqueo requiere diagnóstico fuera de este flujo.

## Concurrencia, memoria local y reversión

`WEIR_MAX_MISIONES` permite entre 1 y 4 misiones simultáneas por proceso Fiber.
El valor predeterminado es 1. Un bloqueo de archivo impide que dos misiones
cooperantes usen el mismo proyecto, incluso si están en procesos distintos.
Cada misión conserva su cancelación, sus pruebas y su espacio de trabajo. El
modo supervisado sigue avanzando una tarea por objetivo antes de volver a pedir
autorización. Una ejecución incierta conserva el bloqueo de nuevos despachos.

La memoria de Mission Control ordena localmente por coincidencia de palabras
entre la consulta, los títulos y los criterios de soluciones verificadas y
vigentes para el proyecto y HEAD solicitados. La división agrupa las rutas
autorizadas del manifiesto. Ambas operaciones funcionan con el estado local
de Fiber y Git.

Las misiones de Trabajo persistente usan Claude para supervisar y auditar y
Codex o Antigravity para implementar, según el manifiesto. El ejecutor de
objetivos deja desactivado el puente opcional de búsqueda para sus propias
misiones, aunque esté habilitado para otros flujos.

Para preparar una reversión, pause el objetivo e indique el SHA del candidato
verificado. Fiber exige un proyecto limpio, el candidato exactamente en HEAD y
un único padre que coincida con la base registrada. Crea un commit hijo con el
árbol de esa base y lo conserva en `refs/weir/reversiones/<id-de-misión>`.
Revise el diff y ejecute sus comprobaciones antes de integrar esa referencia.
La operación no mueve HEAD ni modifica los archivos abiertos.

`buscar_memoria` admite los mismos filtros de `memoria` y una `consulta`.
`preparar_reversion` recibe `id`, `tarea` y `candidato`.

## Validación pendiente en un host compatible

La prueba sostenida de varios días, el servicio nativo y la concurrencia con
proveedores reales requieren un host compatible con el aislamiento actual y las
CLI autenticadas. El entorno Linux de desarrollo falla los controles previos
de propiedad de Git y confirmación de terminación de procesos. Las pruebas de
software cubren el despacho, el aislamiento de reservas, el flujo de cancelación
y los contratos. La comprobación del commit inverso se ejecutó con Git en un
repositorio temporal.

### Prueba de recuperación del servicio

Ejecute `cargo test --locked -p fiber --test objetivos_servicio` desde
`orchestor`. Abre el binario real con SQLite temporal. Comprueba que el
trabajador sigue aplicando plazos sin cliente, y arranca el servicio dos
veces con registros simulados de una misión terminada y una reserva incierta.
Verifica sustitución tras el tercer fallo, conservación del presupuesto y
despachos, y bloqueo cuando falta evidencia final.

Para la aceptación con proveedores, use un host con aislamiento compatible,
un proyecto desechable registrado y las CLI autenticadas. Compruebe la
continuidad de una misión activa al cerrar el cliente, reinicie el servicio,
compare los ID e intentos, y compruebe el cambio de implementador después de
tres fallos distintos que pasen la clasificación de reintento. Mantenga
desactivada la búsqueda opcional para Trabajo persistente.

## Evidencia de la primera entrega

- Pruebas de políticas/persistencia: 15 pasan, incluido cierre forzado de un proceso.
- API/auth del servidor: 7 pasan.
- Interfaz: 77 pasan y compilación Vite correcta.
- Comprobación HTTP real: creación, repetición idempotente, rechazo de cambios de
  solicitud, listado, eventos, UI y rechazo del ejecutor simulado correctos.
- Suite original Fiber: 155 pasan y 42 fallan, reproduciendo los problemas previos
  de validación del propietario de Git y confirmación de terminación.
- Comprobación de escritorio bloqueada por ausencia de glib-2.0 en el entorno.
- No se ejecutaron proveedores reales ni pruebas sostenidas de varios días.
