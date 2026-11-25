# Informe: prueba de agentes reales en fases concurrentes

Fecha: 2026-11-25 · Rama: `logica/reales` · Sin push ni fusión.

## Resultado

Se añadió `prototipo/fiber-rs/examples/fases_concurrentes_reales.rs`. Prepara un repositorio Git desechable y dos fases semiautónomas con alcances disjuntos, límite global 2 y `concurrencia_maxima_fases = 2`. Codex queda configurado como ejecutor con `gpt-6-luna` y esfuerzo `low`; Claude es el auditor independiente requerido por el contrato de misiones. El programa comprueba dos fases `EnCurso` a la vez, solicita dos integraciones desde hilos simultáneos y exige dos commits de merge, provoca un conflicto add/add después de mover la base y solicita cancelar una fase real activa. Un guard elimina el repositorio y los datos temporales al salir.

La prueba real se inició aquí. El observador sí llegó a medir dos fases `EnCurso` simultáneas. Las invocaciones de Codex terminaron antes de producir el plan, con `SUPERVISOR_EXIT_NONZERO` y el mensaje del CLI `failed to initialize in-process app-server client: Operation not permitted`. Por tanto no se obtuvo evidencia válida de fases verificadas y esta ejecución no llegó a probar integración, conflicto ni cancelación con agentes reales. No se atribuye ese bloqueo al motor ni se presentan esas etapas como aprobadas.

El ejemplo quedó listo para completar la prueba en un entorno que permita iniciar el cliente de Codex desde el proceso de Fiber y que tenga Codex y Claude autenticados. Comando exacto, desde la raíz del repositorio:

```sh
cd prototipo/fiber-rs
rtk proxy env CARGO_TARGET_DIR=/tmp/castor-logica-reales-target cargo run --example fases_concurrentes_reales
```

La ejecución termina con error si no observa simultaneidad, alguna fase no queda verificada, falla cualquiera de las integraciones/conflicto o la cancelación no deja la tarea en espera de aprobación.

## Cambios y regresiones

- No se encontró un fallo del scheduler, la compuerta de integración o la cancelación atribuible al motor: los agentes reales no pasaron el preflight del supervisor.
- Las regresiones falsas ya existentes cubren dos fases simultáneas, integraciones concurrentes serializadas, conflicto de integración y cancelación aislada conservando el worktree vecino (`tests/fases_concurrentes/despacho.rs` e `integracion.rs`). No se duplicaron.
- `cargo clippy --all-targets -- -D warnings`: pasó; el ejemplo compila y tiene menos de 950 líneas.
- `cargo test --no-fail-fast -- --skip captura`: 199 pasaron, 2 ignoradas, 1 filtrada y 7 fallaron. Las siete fallidas son pruebas macOS de `sandbox-exec`; el sistema devuelve `sandbox_apply: Operation not permitted` antes de ejecutar el comando de prueba.
- `prototipo/src-tauri cargo test --lib`: 48 pasaron.
- En `prototipo/`: `bun install --frozen-lockfile`, `bun test` (262), `bun run check` (0 errores/avisos) y `bun run lineas` (máximo 950) pasaron.
- No se modificó la UI.

## Límite observado

Esta sesión permite construir y ejecutar el binario, pero el sandbox niega al Codex CLI la creación de su cliente app-server (`Operation not permitted`) y a `sandbox-exec` aplicar perfiles Seatbelt. La prueba completa necesita ejecutarse en un entorno donde esas operaciones estén permitidas. La salida de error del proveedor se conserva en el diagnóstico del ejemplo; nunca se convierte en un resultado exitoso.

No se pudo crear el commit: Git necesita escribir `index.lock` en `/Users/osariii/Documents/ORCHESTOR_MVP_INTEGRATION_ANCHOR/.git/worktrees/Castor_PF_reales/`, fuera de la raíz con permiso de escritura. Los cambios quedan sin commit en `logica/reales`.
