# Informe de implementación: logica/ui-botones

## Cambios

- Añadí «Recuperar última entrega» / «Reanudar fase» para fases `parcial` o `fallida` que tengan checkpoint. El botón está en el tablero y en la tarjeta de fase; confirma la acción, no inicia agentes, bloquea acciones concurrentes y refresca objetivos. Errores pasan por los avisos existentes.
- Extendí el comando Tauri `objetivos` con la acción ya disponible en Fiber (`recuperar_ultima`), exigiendo confirmación explícita y conservando sus validaciones de checkpoint, HEAD, rama, auditoría y archivos.
- Añadí «Máximo de fases por corrida» opcional al formulario de política. La UI valida entero positivo, lo omite vacío y la política persistida mantiene el valor; el motor ya rechaza cero.
- Extendí `crear_objetivo_por_fases` para recibir un límite opcional, verificar que sea mayor que cero y aplicarlo a la política al crear el objetivo. Actualicé el contrato de objetivos.
- Corregí tres avisos Clippy previos en `vista_fases.rs` (ifs colapsables y recorrido `.next_back()`); el comportamiento es equivalente.

## Decisiones

- La creación actual del formulario persistente genera un objetivo estándar. El límite también vive en esa política para mantener el comportamiento estable entre alta normal y alta por fases; el comando de creación por fases acepta el mismo valor cuando se invoque.
- La recuperación se muestra únicamente si hay un checkpoint real y la fase está en estado recuperable. El botón incluye nombre accesible con el estado y la fase.
- No añadí un nuevo flujo para convertir la vista informativa de fases previstas en creación por fases: requeriría plantilla/proyecto/agente y una decisión de producto fuera de la petición concreta del campo de política.

## Verificación

- `bun run check`: correcto, 0 errores y 0 advertencias.
- `bun run lineas`: correcto, ningún archivo supera 950 líneas.
- `cargo check` (`CARGO_TARGET_DIR=/tmp/castor-ui-botones-target`): correcto.
- `cargo clippy -- -D warnings` con el mismo destino: correcto.
- `git diff --check`: correcto.

No se lanzó la app, no se ejecutaron misiones, no se usó Playwright y no se hizo push.
