# Informe: cuentas por fase y reparto round-robin

Fecha: 2026-11-25 · Rama: `claude/cuentas-por-fase-119481`

## Qué se añadió

- **Selector por fase** (`SelectorCuentaFase.svelte`, usado en `FasesPrevistas.svelte`):
  cada fila del plan por fases tiene un `<select>` con etiqueta accesible
  («Cuenta de X para la fase N») que lista solo las cuentas del proveedor del
  agente implementador (cuentas con sesión iniciada primero). La opción vacía
  es «Automática». Las cuentas se cargan una vez por proveedor y se descartan
  las selecciones que ya no existen. La lógica pura vive en
  `cuentasFaseModelo.ts` (con pruebas bun).
- **Reparto real** (`fiber-rs/src/reparto_cuentas.rs`, módulo nuevo): si
  `politica.repartir_cuentas` está activo y un proveedor tiene 2 o más cuentas
  disponibles, las tareas sin `cuenta` reciben una por rotación round-robin en
  el orden del plan (por proveedor, contador propio). Una `cuenta` explícita
  (de la fase o de la tarea plantilla) siempre gana y no consume turno. Sin
  reparto, o con una sola cuenta, el resultado es idéntico al anterior.
- **Backend**: `crear_objetivo_por_fases` acepta `cuentas_fases` (fase→cuenta,
  explícitas) y `cuentas_reparto` (proveedor→ids). Se validan los IDs con
  `validar_id`; solo viajan identificadores, nunca credenciales ni rutas. El
  servicio TS `crearObjetivoPorFases` envía ambos (`cuentasParaReparto` arma la
  lista con sesión iniciada).
- Archivos de concurrencia (`autonomia/despacho.rs`, `misiones_activas.rs`,
  `fase_concurrencia.rs`) **no se tocaron**.

## Límites conocidos

- Ningún componente de la UI llama aún a `crear_objetivo_por_fases` (la vista de
  fases es informativa), así que `cuentasFases` queda enlazado en
  `CrearObjetivo.svelte` y el servicio está listo, pero falta el botón que
  cree el objetivo por fases y envíe esos datos.
- `cuenta_para_tarea` (en `fase_concurrencia.rs`) aplica la `cuenta` de la tarea
  al agente de la variante vigente; si una sustitución cambia de proveedor, el
  ID de otro proveedor se usaría en el nuevo. Conviene guardar el proveedor con
  la cuenta o ignorarla al cambiar de proveedor; se dejó para quien edite ese
  archivo.
- El reparto se calcula al crear el plan y queda guardado en `tarea.cuenta`
  (visible en el resumen de fases); no se recalcula si cambian las cuentas.

## Verificación (CARGO_TARGET_DIR=/tmp/castor-cuentas-target)

- `fiber-rs`: `cargo clippy --all-targets -- -D warnings` sin avisos;
  `cargo test --no-fail-fast -- --skip captura` todo en verde (lib: 206
  aprobadas, 2 ignoradas; incluye 4 pruebas nuevas de reparto).
- `src-tauri`: `cargo test --lib` 47 aprobadas.
- `prototipo`: `bun install --frozen-lockfile`, `bun test` 262 aprobadas,
  `bun run check` 0 errores/0 avisos, `bun run lineas` sin archivos sobre 950.
- No se ejecutaron agentes reales ni la app. Sin push.
