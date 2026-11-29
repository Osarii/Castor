Sí: implementa la tarea descrita abajo, escribiendo los cambios en tu carpeta de trabajo.

# Encargo 2 · Fases simultáneas de un vistazo

**Puede ir en paralelo con los encargos 1, 3 y 4.** No depende de sus cambios.
Objetivo: hacer visibles las fases activas, pendientes de atención y sus cuentas
explícitas dentro del resumen existente, sin abrir nuevas superficies.

## Contexto y alcance de escritura

El motor ya tiene concurrencia en `prototipo/fiber-rs/src/autonomia/concurrente.rs`,
`fase_concurrencia.rs`, `reparto_cuentas.rs` y aislamiento de fases Git.
Se exige compatibilidad de dependencias y ámbitos de escritura, además de límites
global y por objetivo. Una cifra configurada no es una promesa de agentes activos.
No cambies esas reglas ni su configuración.

`prototipo/src/lib/modulos/persistente/FasesResumen.svelte` recibe el objetivo
ya cargado, despliega una fase cada vez y lee evidencia al abrirla. Ya muestra
estados, cuenta explícita, diffs, capturas y acciones con confirmación.
`prototipo/src/lib/servicios/objetivos.ts` define `TareaObjetivo`:
estado, agentes, cuenta opcional, mision e historial, entre otros.
`src/lib/servicios/avisosSistema.ts` y `shell/Actividad.svelte` resuelven
avisos/atención; no crees una bandeja paralela.

Solo puedes escribir:

- `prototipo/src/lib/modulos/persistente/FasesResumen.svelte`.
- Nuevos `prototipo/src/lib/modulos/persistente/resumenFases.ts` y
  `resumenFases.test.ts`.

No escribas `faseModelo.ts`, `DetalleObjetivo.svelte`,
`CrearObjetivo.svelte`, `TrabajoPersistente.svelte`, servicios o Rust.
Revisa todos los usos de FasesResumen antes de editar; conserva su interfaz.

## Resultado requerido

1. Añade un resumen compacto de cuántas fases están en curso y cuáles requieren
   revisión/están bloqueadas, derivado del objetivo recibido. No cuentes cada
   agente de la lista como proceso activo: una fase puede tener varios roles.
   Usa «fases en curso» y no «agentes ejecutándose» si ese dato no consta.
2. En las filas plegadas, muestra proveedor(es) informado(s), cuenta explícita
   cuando exista y estado textual actual. Los agentes de la fase son información
   registrada, no prueba del proceso activo en este instante. Usa etiquetas
   honestas si falta cuenta: «Cuenta no informada»; no «Predeterminada» porque
   podría haber una cuenta del objetivo o resolución automática no expuesta.
   No leas rutas de perfiles, sesiones o credenciales para completar etiquetas.
3. Permite ir desde el resumen a la fila de una fase activa o que pide atención,
   usando el mecanismo `abrir` existente y devolviendo foco al control adecuado.
   No dupliques la fila ni el componente de actividad. Para varias fases ofrece
   controles accesibles y claros dentro del mismo panel.
4. Conserva orden original, navegación por `nav.fase`, evidencias, selección de
   capturas, integraciones, reejecuciones y sus confirmaciones. No agregues «iniciar
   todos», autoaprobación ni cambio de cuenta. No modifiques el motor para que
   encaje con el resumen.
5. Recalcula solo al cambiar el objetivo; sin timers o sondeos adicionales.
   Una sola fase desplegada mantiene el comportamiento actual. No precargues
   evidencia de todas las fases ni añadas streams por fila.

## Aceptación y pruebas

Helper puro probado con objetivo vacío; dos fases concurrentes; cuenta explícita
en solo una; datos sin agentes/cuenta; misma cuenta en dos fases; estados
verificada/fallida/bloqueada/esperando_aprobacion; actualización que termina una
fase y activa otra. No dupliques categorías en totales.
Una fase «pendiente» sin más evidencia no debe convertirse por inferencia en
«requiere tu aprobación». Reutiliza etiquetas y reglas existentes donde encajen.

Comprueba por lectura del componente que seleccionar una fila usa su ID y abre
la instancia existente, sin iniciar trabajo ni nuevas consultas generales.
Si el entorno tiene pruebas Bun de componentes disponibles, cubre ese recorrido
con dobles; no instales un runner ni uses Playwright. Documenta como pendiente
la interacción nativa que no puedas ejecutar.
No prometas una terminal integrada, nuevos proveedores ni cambios de Android.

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
