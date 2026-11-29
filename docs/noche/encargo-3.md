Sí: implementa la tarea descrita abajo, escribiendo los cambios en tu carpeta de trabajo.

# Encargo 3 · Horarios comprensibles y válidos

**Puede ir en paralelo con los encargos 1, 2 y 4.** No depende de sus cambios.
Objetivo: aclarar y validar los horarios ya existentes, sin crear automatizaciones
recurrentes ni otro planificador.

## Contexto y alcance de escritura

El contrato `VentanaUtc` está en `prototipo/src/lib/servicios/objetivos.ts`:
días ISO 1..7, inicio/fin en minutos UTC 0..1439; días vacíos significa todos.
`prototipo/fiber-rs/src/objetivo_horario.rs` valida ventanas, cruce de medianoche
y vencimiento. Al cruzar medianoche el tramo pertenece al día que empezó la
ventana. `autonomia/despacho.rs`, `autonomia/intento.rs` y
`autonomia/concurrente.rs` comprueban el horario antes de despachar.
Solo es una restricción a trabajo pendiente; no recrea una tarea cada semana.

`CrearObjetivo.svelte` envía ventanas UTC, pero el campo de vencimiento usa
`datetime-local` y `new Date(valor).toISOString()` con etiqueta UTC.
El detalle muestra vencimiento, sin explicar las ventanas.
Los objetivos se crean pausados; `TrabajoPersistente.svelte` confirma el inicio.
Avisos e historial ya existen, no deben duplicarse.

Solo puedes escribir:

- `prototipo/src/lib/modulos/persistente/CrearObjetivo.svelte`.
- `prototipo/src/lib/modulos/persistente/DetalleObjetivo.svelte`.
- Nuevos `prototipo/src/lib/modulos/persistente/horarioPresentacion.ts` y
  `horarioPresentacion.test.ts`.

Servicios, contrato, motor Rust, avisos, FasesResumen y TrabajoPersistente son
solo lectura. No cambies props/exportaciones públicas de esos componentes.

## Resultado requerido

1. En creación y detalle explica que la ventana limita nuevos intentos; no
   detiene una misión activa al llegar la hora final ni programa repeticiones.
   Indica que Quimera y el equipo deben estar funcionando; no prometas recuperar
   ejecuciones perdidas o correr con el equipo dormido.
2. Mantén horas de ventana en UTC, sin migrar ni reinterpretar datos guardados.
   Muestra inicio, fin y días configurados del objetivo; si cruza medianoche,
   expresa que termina al día siguiente. Días vacíos = todos los días.
   Valores inválidos recibidos no se muestran como un horario utilizable.
   Si no hay ventanas, «Sin restricción horaria»; esto no elimina pausa,
   dependencias, vencimiento o límites del motor.
3. Etiqueta el vencimiento introducido con `datetime-local` como fecha/hora
   local del equipo y aclara que se guarda en UTC. Muestra en detalle tanto una
   representación local identificada como el instante UTC, validando la fecha.
   No hardcodees Costa Rica: el equipo puede usar otra zona. No cambies
   silenciosamente vencimientos existentes ni agregues librerías de fechas.
4. Valida antes de previsualizar o guardar: horas completas válidas, inicio
   distinto de fin, días válidos si los hay y vencimiento parseable si se indicó.
   No permitas convertir una entrada horaria inválida en cero o NaN. Explica el
   error y conserva todo el formulario. La validación del backend sigue siendo
   autoridad. No rechaces una ventana que cruce medianoche por ser inicio > fin.
5. Conserva creación pausada, confirmaciones de inicio y mensajes reales del
   motor. No cambies política, límites, reparto, roles o plan JSON salvo validar
   los campos horarios que ya captura el formulario. No añadas botón «ejecutar
   ahora», reloj continuo, agenda, recurrencia, notificaciones ni «próximo inicio»
   calculado por otro algoritmo: horario abierto no implica despacho inmediato.

## Aceptación y pruebas

Prueba el helper con 00:00/23:59; campos vacíos o incompletos; inicio=fin;
cruce 22:00–02:00; días vacíos/ISO válidos/inválidos; fecha inválida y conversión
local→ISO que conserve el instante. Usa fechas con offset explícito para
comprobar presentación sin depender del huso de la máquina de pruebas.
Comprueba que los dos caminos del formulario (previsualizar/guardar) pasan por
la validación antes del servicio. No lances un objetivo para verificarlo.
Prueba datos persistidos sin ventanas, múltiples ventanas y vencimiento pasado,
sin corregirlos ni borrarlos automáticamente.

Mantén el contrato UTC; no dupliques `proxima_ventana` del motor en JavaScript.
Las automatizaciones recurrentes siguen pendientes y deben decirlo el informe y
las explicaciones pertinentes, sin introducir detalles técnicos en la interfaz.
No incorpores vistas móviles en este encargo.

## Reglas de ejecución

Proyecto Quimera (antes Castor), Svelte 5 + Tauri 2 + Rust en `prototipo/`.
Trabaja únicamente en tu carpeta de trabajo. Revisa primero cambios parciales y
continúalos sin sobrescribir trabajo ajeno. Lee `/Users/osariii/.codex/RTK.md`;
antepone `rtk` a los comandos de shell. No hagas git add/commit/push/merge/stash
ni cambies de rama. No instales ni descargues nada. Solo Bun y Cargo, sin Node,
Playwright, Electron, Chromium ni dependencias nuevas. No SQL, migraciones,
despliegues, Supabase, GitHub ni envío de datos a servicios reales. No toques
llaveros ni escribas en ~/.codex o ~/.claude.

La optimización tiene prioridad: conserva imports y montaje diferidos, sin nuevos
procesos, sondeos, índices ni tareas al arrancar. No aumentes trabajo continuo;
documenta límites de rendimiento sin afirmar mejoras que no mediste.
Cada archivo de código debe quedar en ≤950 líneas. Textos de interfaz en español,
estados reales y controles funcionales. Usa los tokens de `prototipo/src/app.css`
y la paleta vigente «Grafito y rojo» de `docs/noche/paleta-c.md`.
Respeta `docs/diseno/APARIENCIA-DESKA.md`, `ESCRITORIO-QUIMERA.md` y
`ACCESIBILIDAD.md`: se pule el diseño del compañero, no se reemplaza.
Teclado, foco visible, texto ampliado y estados distinguibles sin depender del color.

No toques asistente, mascota, voz ni sus contratos: los trabaja otro agente.
No lances agentes ni consultes cuotas reales durante la implementación o pruebas.
Cualquier acción de producto que pueda lanzar agentes o gastar cuota exige
confirmación explícita previa; cancelar debe producir cero invocaciones.
Usa dobles aislados para probar estas rutas, nunca credenciales o cuentas reales.
No añadas botones de prueba que lancen trabajo.

Antes de entregar, desde `prototipo/`: `rtk bun test src` y
`rtk bun run check`. Si excepcionalmente el alcance autorizado incluyera Rust,
`rtk cargo test --offline` en cada crate tocado; no cambies
`CARGO_TARGET_DIR`. En este encargo Rust está fuera del conjunto de escritura.
No ejecutes scripts de navegador ni de instalación. Si algo falla, explica la
causa y separa fallos previos de los tuyos. No amplíes el alcance para arreglar
fallos ajenos. Termina con un informe corto en español: cambios, pruebas,
pendientes y lo no verificado. No necesitas editar documentación compartida.
