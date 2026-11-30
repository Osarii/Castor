# Coordinador del panda · 29 de noviembre de 2026

## Entrega

Se continuó el intento parcial encontrado en la carpeta de trabajo. El asistente
de escritorio abre «Coordinador de agentes» desde el registro de módulos, con
carga diferida. Conserva el panda, los controles existentes y los tokens de la
paleta Grafito y rojo.

1. La persona elige proyecto, pedido, base Git, pruebas y archivos exactos.
   Antes de consultar un modelo confirma Claude, la cuenta y el consumo de cuota.
   Se muestra el componente existente de cuota; cuando no hay una lectura
   verificable se conserva «Sin dato», sin inventar porcentajes ni costos.
2. Claude solo redacta fases. Rust las convierte en un borrador mediante
   `chat::plan_por_fases`, `planificacion_fases` y `objetivo_fases` de Fiber.
   Se proponen los roles existentes y las cuentas disponibles, editables por
   proveedor y por fase. No se crea un segundo motor de ejecución.
3. Se pueden editar criterios, dependencias, agente, cuenta, presupuesto,
   concurrencia y ámbitos. La edición avanzada conserva el contrato existente.
   «Validar y revisar» usa la previsualización de objetivos de Fiber. Cualquier
   edición invalida esa revisión. Guardar exige confirmar el plan revisado y
   crea el objetivo en pausa, sin lanzar agentes.
4. Lanzar una fase o continuar exige otra confirmación con las cuentas,
   presupuesto máximo y advertencia de consumo. Se reutilizan `aprobar_tarea`
   y `continuar`, sus confirmaciones nativas y sus validaciones. El modo inicial
   es supervisado, con aprobación manual por fase, sin sustituciones automáticas
   y con un máximo inicial de tres invocaciones por fase.
5. El plan queda vinculado al chat local del proyecto. El seguimiento lee los
   objetivos reales y sus avisos, anuncia fases listas o pendientes de atención
   y enlaza cada fase al tablero. Usa el sondeo compartido y cubre también el
   asistente abierto con las ventanas minimizadas. Se libera al cerrar el panel.
   «Detener» pausa y cancela mediante el motor; sigue disponible mientras se
   planifica otro pedido. Detener la planificación cancela su proceso y descarta
   las respuestas tardías. Cerrar el panel cancela la planificación, no pausa
   por sí solo objetivos que ya estaban ejecutándose.

## Límites de permisos

- El planificador reutiliza el proceso del asistente sin herramientas, MCP,
  hooks ni persistencia de sesión, en una carpeta temporal vacía y con cuenta
  explícita. No recibe contenido de archivos, rutas absolutas ni terminales.
- Las respuestas solo admiten texto y acciones vacías. Las fases no pueden
  elegir cuentas, comandos ni campos desconocidos. Se comprueban las rutas
  originales contra la lista autorizada antes de la normalización general de
  Fiber: tampoco se aceptan rutas inválidas mezcladas con rutas válidas.
- Los textos del pedido y del proyecto no autorizan acciones. El borrador no
  cambia permisos ni ejecuta comandos. Las misiones mantienen las validaciones,
  aislamiento, presupuestos y aprobaciones del motor existente; sus objetivos
  incluyen la prohibición de publicar, hacer push o borrar archivos.
- No se agregan acciones para publicar, hacer push, borrar o escribir en
  terminales. No se añadieron dependencias ni recursos de Deska. Se consultó
  [la referencia pública](https://deska.dev/ask-deska) solo como dirección funcional.

## Verificación

- `bun test src`: 507 pruebas, sin fallos; dobles de invocación y de objetivos.
  Cubren confirmación antes de consumir cuota, cuentas, borradores sin acciones,
  revisión invalidada por edición, aprobación, continuación, pausa, cancelación,
  roles independientes, cuotas por fase y avisos con estados reales.
- `bun run check`: sin errores ni avisos; ningún archivo supera 950 líneas.
- `bun run build` y `bun run build:movil`: correctos.
- `cargo test --offline` en `prototipo/src-tauri`: 85 pruebas pasan y dos fallan
  por `PermissionDenied: Operation not permitted` al abrir sockets locales:
  `auth_github::tests::cancelacion_y_plazo_liberan_listener` y
  `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`.
  No se modificaron ni desactivaron esas pruebas. Como diagnóstico adicional,
  ejecutar la suite excluyendo explícitamente esas dos da 85 pruebas correctas;
  `cargo test --offline coordinador::` da tres correctas. No se tocó Fiber.
- Detector de interfaz: sin hallazgos en los tres componentes modificados.
  `git diff --check`: correcto. No se consultaron modelos ni servicios reales
  durante las pruebas; no se usaron Node, Playwright ni Chromium.

## Decisiones, dudas y pendiente

- La planificación usa Claude porque el asistente existente solo verifica allí
  una barrera sin herramientas. Codex y Antigravity siguen disponibles como
  agentes de Fiber; no se habilitaron como planificadores del panda.
- Se conserva el requisito de indicar archivos exactos y pruebas antes de
  planificar. No se añadió descubrimiento de archivos ni acceso al repositorio
  desde el asistente. La respuesta tiene como máximo ocho fases y los límites
  de tamaño ya existentes del asistente; una salida inválida se rechaza.
- Android conserva su flujo actual y compila. Este coordinador vive en el panda
  de escritorio, donde existen los CLIs; no se añadió ejecución remota móvil.
- Falta comprobar la interfaz renderizada, teclado y lector de pantalla en
  Tauri/WebKit y Android real. No se midieron arranque, memoria ni fluidez en
  hardware. La carga del coordinador es diferida, sin tareas de fondo al arrancar
  ni dependencias nuevas; su código y estilos aumentan el paquete opcional.
  No se puede certificar una variación nula de tamaño o rendimiento sin medidas.
- La cuota por suscripción no permite predecir un porcentaje exacto por pedido;
  se muestra la lectura disponible y el presupuesto de invocaciones de Fiber.
  Las fases dependientes conservan la revisión de integración de base existente
  en el tablero, accesible por su enlace. No se integra ni publica por el panda.
