Sí: implementa la tarea descrita abajo, escribiendo los cambios en tu carpeta de trabajo.

# Encargo 1 · Consumo claro y consulta explícita

**Puede ir en paralelo con los encargos 2, 3 y 4.** No depende de sus cambios.
Objetivo: pulir el panel existente para distinguir consumo medido y límites de
suscripción, y evitar abrir el CLI experimental sin confirmación.

## Contexto y alcance de escritura

Ya existen `prototipo/src/lib/modulos/ajustes/PanelConsumo.svelte`,
`prototipo/src/lib/servicios/consumo.ts`, `prototipo/src-tauri/src/consumo.rs`
y `prototipo/src-tauri/src/limites_codex.rs`.
Los recibos tienen proveedor, rol, modelo y tokens, pero no identidad de cuenta
suficiente para atribuirles el consumo histórico. No uses la cuenta elegida hoy
para etiquetar recibos antiguos.

El comando `limites_codex` abre Codex app-server, consulta
`account/rateLimits/read` y devuelve `planType`, `primary`, `secondary`;
cada ventana puede contener `usedPercent`, `windowDurationMins`, `resetsAt`
(epoch en segundos). El backend resuelve la cuenta elegida al consultar y no
devuelve identidad de cuenta ni fecha. Puede contactar al proveedor.

Solo puedes escribir:

- `prototipo/src/lib/modulos/ajustes/PanelConsumo.svelte`.
- Nuevos `prototipo/src/lib/modulos/ajustes/limitesConsumo.ts` y
  `limitesConsumo.test.ts`.

Todo lo demás, incluidos servicios, tarifas y backend, es solo lectura.
Revisa `docs/noche/deska-auditoria.md` como antecedente, sin adoptar su paleta antigua.
No implementes cuentas nuevas, cambios de perfil ni consultas en lote.

## Resultado requerido

1. Mantén totales, detalle, precios editables, datos incompletos y errores.
   La barra por proveedor debe decir «Proporción de llamadas registradas» o
   equivalente español claro: nunca presentarla como saldo de suscripción.
   Conserva que el costo es una estimación API y no factura ni cuota restante.
2. Antes de invocar `limites_codex`, pide confirmación explícita indicando que
   abrirá el CLI y consultará al proveedor. Reutiliza `window.confirm`, patrón
   existente en la app. Cancelar no invoca nada y conserva la lectura anterior.
   No consultes al montar, expandir detalles o actualizar recibos.
3. Bloquea dobles consultas mientras haya una en curso. Señala carga y error
   accesibles. Captura la hora local de recepción solo en éxito; identifícala
   como hora de consulta, no hora garantizada de la medición del proveedor.
4. Si hay porcentaje finito entre 0 y 100, presenta porcentaje restante =
   100 − usado y el usado original. Cero es dato válido. Si falta o es inválido,
   muestra «Sin dato» sin barra de cuota. No conviertas un porcentaje fuera de
   rango en un saldo aparentemente correcto. No etiquetes «semanal» o «sesión»
   sin que la duración lo justifique; usa principal/secundaria y duración real.
5. Convierte `resetsAt` de segundos con validación de fecha. Una fecha pasada
   no significa cuota repuesta: indica que el reinicio informado ya pasó y que
   falta consultar otra vez. Sin cuenta en el DTO, deja claro que es una lectura
   de la cuenta elegida al consultar y que no identifica una cuenta concreta.
   No nombres Personal/Trabajo/Cliente ni inventes planes.
6. Si falla una nueva consulta, conserva el resultado anterior identificado como
   lectura anterior y muestra el fallo; no lo presentes como actualizado.
   No persistas cuotas ni agregues temporizadores. La fecha se evalúa al
   renderizar/recibir resultado, sin cuenta regresiva continua.

El helper nuevo debe limitarse a validar/presentar las ventanas y facilitar
pruebas del flujo confirmado con invocador doble; evita un servicio genérico.

## Aceptación y pruebas

Pruebas Bun con porcentajes 0/100, ausente, negativo, >100, NaN/infinito;
duración ausente; segundos frente a milisegundos; reinicio futuro/pasado/fecha
inválida; consulta cancelada con cero invocaciones; doble clic con una sola
invocación; error que no etiqueta como nuevo el resultado anterior. Usa reloj
inyectado o argumentos de fecha donde haga falta; nunca el CLI real.
Conserva los tests de consumo existentes sin modificar sus tarifas.
No afirmes que esto completa cuotas por cuenta: sigue faltando el contrato
local de identidad y datos por proveedor. Android no se incorpora en este encargo.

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
