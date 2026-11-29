# Automatizaciones locales

Entrega del 29 de noviembre de 2026.

## Implementación

- Panel **Automatizaciones**, registrado en `lib/modulos/registro.ts`, accesible
  desde «Añadir panel» y el buscador de aplicaciones existente.
- Recordatorios y solicitudes de trabajo con agente: una vez, diarias o
  semanales; próxima fecha, pausa/reanudación, ejecutar ahora y borrado con
  confirmación que identifica el título y advierte sobre la pérdida del historial.
- Los trabajos usan como referencia un objetivo local existente. Conservan su presupuesto,
  cuentas, fases, ventanas UTC y vencimiento. El formulario muestra esa política;
  el motor vuelve a validar su política vigente al aprobar. No se duplican sus
  reglas de presupuesto, despacho o recuperación. Cada aprobación crea un nuevo
  objetivo con todas sus fases, incluso si el original ya terminó. Las reservas,
  intentos, estados y misiones anteriores no se copian. Se conservan los contratos,
  cuentas, pruebas de aceptación y revisiones manuales, sin ampliar permisos.
- Historial por solicitud con fecha prevista, fecha registrada, estado y respuesta
  del motor. «Aceptada» confirma la recepción del comando, no la finalización
  de una fase. El resultado y la evidencia de agentes siguen en el historial
  existente del objetivo nuevo, accesible desde «Ver ejecución y fases». También
  hay acceso al original cuando está vinculado a un proyecto visible del escritorio.
- Aviso persistente de aprobaciones pendientes en el escritorio. Los avisos del
  sistema reutilizan permiso, preferencia y entrega de `vigilanteAvisos.ts`;
  el aviso dentro de Quimera funciona aunque el sistema deniegue notificaciones.
  La notificación nativa no incluye títulos ni datos del objetivo.

## Seguridad y decisiones de ejecución

El temporizador únicamente escribe una solicitud **PENDIENTE DE APROBACIÓN** y
avisa. No consulta proveedores ni llama al motor. Un recordatorio solo registra
el aviso. «Ejecutar ahora» también pide aprobación para trabajos con agente.
Solo pulsar **Aprobar y ejecutar** lee el contrato vigente del original, crea
el objetivo nuevo mediante `servicioObjetivos.crear` y llama a `continuar(id, true)`
o a `aprobarTarea` para la primera fase independiente si exige revisión manual.
El clic autoriza ese inicio; las revisiones manuales posteriores siguen en Fases.
El comando nativo existente exige confirmación y rechaza despachos activos,
recuperaciones inciertas y objetivos sin fases listas.

Antes de crear se guarda el estado «enviada» y el UUID del objetivo de ejecución,
que también es la clave idempotente `solicitud_id` del motor. Los dobles clics y las
aprobaciones simultáneas se serializan mediante Web Locks y vuelven a leer el
almacén antes de modificarlo. Nunca hay reintentos automáticos de invocaciones.
Un cierre entre creación/envío y respuesta deja «Envío iniciado: revisar objetivo»;
la persona debe revisar las fases y confirmar el cierre de esa solicitud.
Los errores también quedan registrados, sin reintento ni nueva aprobación implícita.
Un fallo de escritura impide el aviso y el envío. Datos inválidos se conservan
sin sobrescribirlos; se muestra el error y se detiene el temporizador hasta
reintentar. Si el entorno no ofrece Web Locks, se informa y no se ejecuta nada.

Pausar afecta al calendario, no cancela el trabajo ya autorizado ni la solicitud
pendiente. Al reanudar se salta lo vencido durante la pausa. Borrar no elimina
el objetivo ni cancela sus agentes. No se permite borrar un envío incierto sin
revisarlo y cerrar explícitamente su solicitud.

## Calendario, cierre y suspensión

- Solo funciona con Quimera de escritorio abierta y la sesión iniciada; no hay
  servicio en segundo plano, alarmas del sistema ni ejecución con la app cerrada.
  La interfaz lo dice antes del formulario. Android conserva su aplicación actual
  y no recibe un ejecutor de agentes ni un temporizador adicional.
- Fecha y hora **UTC fijas**, en línea con las ventanas del motor. Diaria significa
  cada 24 horas y semanal cada siete días desde la primera fecha. Viajar o cambiar
  el horario de verano no desplaza la hora UTC. Se muestra la zona actual del
  equipo para distinguirla de la programación; no se promete una hora civil local.
- Al abrir de nuevo o volver de suspensión, todos los vencimientos de cada
  automatización se condensan en una única solicitud. Se registra la primera
  fecha vencida y la hora real de registro, y se calcula directamente la siguiente
  fecha futura. Si ya hay una aprobación pendiente o un envío incierto, se conserva
  y no se acumulan solicitudes. Los avisos de varias automatizaciones se agrupan
  en una sola entrega al sistema por revisión.
- La identidad de una ocurrencia combina automatización y fecha prevista. Su
  próxima fecha se guarda junto con el historial antes del aviso. Releer, enfocar,
  recargar o revisar desde otra ventana no vuelve a registrar esa ocurrencia.
  Reanudar nunca retrocede la próxima fecha aunque el reloj se atrase.
- Un solo `setTimeout` para toda la lista del escritorio, apuntando al vencimiento
  más cercano. Sin `setInterval`, sondeo ni temporizadores por tarjeta. Con lista
  vacía o completamente pausada no hay temporizador. El límite de aproximadamente
  24,8 días del temporizador web requiere un despertar intermedio para fechas muy
  lejanas. Foco, visibilidad y cambios de almacenamiento recalculan el vencimiento.
  El retorno de suspensión también activa el callback vencido; no depende solo
  de recuperar el foco.

## Almacenamiento y rendimiento

Modelo puro en `modelo.ts`, servicio inyectable en `servicio.ts`, integración
local en `estado.ts`, formulario y aviso en componentes separados. Ningún archivo
nuevo alcanza 200 líneas. Se usan los tokens vigentes de Grafito y rojo, controles
con etiquetas, foco visible, mensajes de estado y diseño flexible sin animaciones.

Persistencia local en `quimera:automatizaciones:v1`, sin nube ni credenciales:
máximo 100 automatizaciones, 30 solicitudes por automatización y 2 millones de
caracteres serializados. Se valida el tamaño antes de guardar; si se alcanza
ese límite o la cuota del almacenamiento, se conserva la última versión y se
informa el fallo. El borrado confirmado libera espacio. No se escribe cuando
la revisión no cambió datos. Las solicitudes pendientes no se expulsan del historial.

Panel y aviso se importan de forma diferida; el servicio comienza al montar el
aviso después de entrar al escritorio, no en login ni en el portal público.
No se añadieron dependencias, procesos, recursos gráficos, fuentes ni servicios.
No hay trabajo periódico sin vencimientos. El estado queda acotado por esos
límites. No se midieron arranque, memoria o fluidez en hardware: no se afirma
coste cero ni una comparación de tamaño contra una compilación base.

## Verificación

Desde `prototipo/`:

- `bun test src`: **496 pruebas, 0 fallos**, incluidas 23 pruebas nuevas de
  calendario/servicio/contratos. Cubren fechas inválidas, UTC y cambio de horario de verano,
  cierre/suspensión prolongados, ausencia de ráfagas, pausa/reanudación, reloj
  atrasado, temporizador único e inactivo con lista vacía, límite del temporizador,
  historial acotado, reapertura, doble aprobación concurrente, escritura fallida,
  envío interrumpido, error del motor, almacenamiento corrupto, recurrencias con
  objetivos independientes y conservación de presupuestos, cuentas, permisos,
  revisiones y pruebas de aceptación al copiar fases verificadas, orden de creación
  y despacho, aprobación de la primera fase manual y creación fallida sin despacho.
- `bun run check`: **0 errores, 0 avisos**; máximo del repositorio: 941 líneas.
- `bun run build`: **en verde**, sin descargar dependencias.
- Detector de interfaz sobre los dos componentes nuevos: sin hallazgos.
- `git diff --check`: sin problemas de espacios.
- `cargo test --offline`: no aplica; no se modificó ningún crate Rust.

## Dudas resueltas y comprobaciones pendientes

Se eligió reutilizar el contrato de un objetivo existente, en lugar de añadir
otro editor de manifiestos. Cada aprobación genera una ejecución independiente,
con presupuesto propio y UUID nuevo, sin modificar el original. La base y rutas
son las configuradas en el objetivo de referencia: no se actualizan revisiones
de Git silenciosamente. Si un contrato queda obsoleto, el motor puede rechazarlo;
la persona debe actualizar el objetivo de referencia. Si falla el envío tras
crear, el objetivo nuevo queda localizable por su UUID y no se reintenta solo.

La referencia `https://deska.dev/automations` no pudo consultarse: la herramienta
web devolvió «Cache miss». Se siguieron el alcance solicitado y los documentos
visuales del proyecto, sin copiar código, textos ni recursos externos.

Pendiente de comprobación manual en Tauri/WebKit y hardware real: permisos y
entrega de notificaciones, suspensión real, disponibilidad de Web Locks y aspecto
en temas claro/oscuro con texto al 150 %. Las pruebas usan reloj, almacenamiento
y motor inyectados; no se ejecutaron agentes reales ni se gastó cuota. No se
ejecutaron Node, Playwright, Electron o Chromium; no hubo instalaciones, servicios
reales, migraciones ni operaciones de escritura de Git.
