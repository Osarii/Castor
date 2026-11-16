# Informe: uso y avisos

## Hecho

- `fiber::uso` lee recibos de evidencia existentes y agrega entrada, salida y costo informado por misión, día UTC y semana ISO, proveedor y rol. La CLI `fiber uso <directorio-evidencia>` imprime la tabla; la app tiene un panel de solo lectura.
- `fiber::avisos` deduplica por misión, compuerta y estado mediante un trait comprobable. La app observa aprobaciones y bloqueos del planificador, y resultados fallidos que requieren revisión. En macOS muestra una notificación local; `WEIR_AVISOS_WEBHOOK_URL` habilita el envío optativo de id de misión, compuerta y texto corto.
- Guías de uso y límites en `orchestor/docs/uso-y-cuotas.md` y `orchestor/docs/avisos-compuertas.md`.

## No hecho y límites

- No hay cuotas ni reinicios en los recibos actuales: aparecen como «sin dato». No se estiman costos sin cifra del proveedor. No hay consulta a paneles de proveedores ni servicio nuevo.
- El aviso requiere que Weir esté abierto. El control de duplicados vive en memoria y se reinicia con la app. No se verificó la entrega real de notificaciones macOS ni del webhook.
- No se instalaron dependencias ni se accedió a cachés o servicios externos para suplir archivos faltantes.

## Pruebas

| Comprobación | Antes | Después |
|---|---|---|
| `bun test` en `desktop/ui` | 51 correctas, 2 fallos: falta `svelte/compiler` | 51 correctas, mismos 2 fallos |
| `cargo test --workspace` | No ejecutado antes del cambio | 178 correctas, 22 fallos; los fallos muestran restricciones del entorno para puertos locales, `ps` y `sandbox-exec`. No se verificó si todos existían antes. |
| Pruebas nuevas de `uso` y `avisos` | No existían | 1 correcta cada una |
| `cargo fmt --all --check` | No ejecutado antes | Correcto |
| `cargo clippy --workspace --all-targets` | No ejecutado antes | Correcto |
| `bun run build` | No ejecutado antes | No se pudo ejecutar: falta `vite` en este worktree |

## Sin verificar

El flujo visual del panel, la entrega del aviso en macOS y la entrega del webhook. Tampoco se verificó la suite Rust completa fuera de las restricciones actuales del sandbox.
