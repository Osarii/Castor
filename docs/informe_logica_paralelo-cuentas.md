# Informe: concurrencia y cuentas por fase

Fecha: 2026-11-25 · Rama: `logica/paralelo-cuentas`

## Diseño de integración

La ruta segura prevista asigna una rama `castor/fase/<run_id>` y un worktree
aislado por misión, creados desde el `base_commit` vigente. El despacho solo
admite tareas sin camino de dependencias entre sí y cuyos `write_scope` sean
disjuntos (incluidos los prefijos de directorio). Cada resultado permanece en
su rama hasta la compuerta existente `confirmar_integracion`; esa compuerta se
serializa, comprueba conflictos contra la base que se mueve y exige actualizar
y revalidar los manifiestos que todavía no comenzaron. Nunca se integran dos
ramas simultáneamente. Cancelar una tarea señala su token y elimina únicamente
su worktree; al iniciar, los intentos sin proceso se reconcilian como resultado
válido o quedan esperando revisión del operador.

## Cambios implementados en esta entrega

- Política `concurrencia_maxima_fases` validada entre 1 y 4, con valor por
  defecto 1; el límite global local también tiene rango 1–4 y se guarda de forma
  atómica en `concurrencia_fases.json`.
- Cada tarea puede guardar `cuenta`; el despacho aplica ese ID al proveedor
  implementador de la variante y `listar` lo devuelve para mostrarlo en la
  tarjeta de fase.
- Se añadió un módulo comprobable que detecta dependencia transitiva y
  solapamiento de alcances de archivos. Se amplió `FasePrevista` para aceptar
  una cuenta y el contrato/documentación describen la política de integración.
- La UI incluye controles accesibles para ambos límites, selección de cuenta
  para la tarea guiada e indicador de cuenta en el resumen de fases.

## Límite funcional que permanece

Esta entrega **no habilita aún dos fases del mismo proyecto a la vez**. El
despacho sigue usando la reserva exclusiva por proyecto y el modo supervisado
pausa el objetivo tras completar una tarea. El ejecutor persistente no conserva
una rama/worktree por fase para que la compuerta la integre. Quitar el candado
antes de completar esas piezas permitiría compartir el checkout o perder
cambios; por eso se mantiene el comportamiento serial. La política mayor que 1
se acepta y guarda, pero no debe considerarse una capacidad operativa hasta
conectar el scheduler, los worktrees persistentes, la integración y su limpieza.

El selector de cuenta está expuesto en la tarea guiada (no todavía en cada fila
del editor de plan por fases). `repartir_cuentas` queda guardado como opción,
pero el formato actual solo guarda una cuenta elegida por proveedor; no existe
una lista para rotar round-robin ni una asignación automática garantizada entre
dos cuentas del mismo proveedor. La cancelación continúa siendo la del objetivo
completo, no una acción independiente por fase. Los intentos huérfanos mantienen
la reconciliación existente por tarea en curso; no se añadió recuperación de
worktrees porque esta entrega aún no crea esos worktrees.

## Verificación

- `cargo test` en `fiber-rs`: 254 aprobadas y 2 ignoradas.
- `cargo test` en `src-tauri`: 47 aprobadas.
- `bun test`: 258 aprobadas.
- `bun run check`: 0 errores y 0 avisos; `bun run lineas`: ningún archivo sobre
  950 líneas.
- Clippy `--all-targets -- -D warnings`: sin avisos después de limpiar dos
  firmas complejas existentes y un `?` innecesario.

No se ejecutaron agentes reales, misiones ni la app. No se hizo push.
