# Planificar por partes y controlar los requisitos

Rama `codex/plan-por-partes`, con base `f7e6a4a0`. El flujo por partes se usa cuando la especificación para el plan supera 4.000 bytes UTF-8. El tope del pedido sigue en 16.000 bytes.

## Cambios por fase

1. **Modelo y control en Rust.** `requisitos_plan` numera párrafos, viñetas y filas de tabla. Conserva los títulos como contexto y valida que cada fragmento esté clasificado. El esqueleto debe asignar todas las funciones y restricciones. El detalle debe dar una posición de criterio válida para cada función o restricción asignada. Rust une los detalles y sus dependencias, rechaza versiones en conflicto y mantiene las reglas de fases y lotes. `FasePrevista` omite `requisitos` al guardar una lista vacía.
2. **Consultas y comandos.** La extracción exige la autorización de cuota y la cuenta del planificador. Tras la revisión, el agente arma un esqueleto y detalla una fase a la vez. Cada detalle recibe el stack, las reglas generales, sus requisitos con el origen y los archivos de las fases anteriores. Las respuestas parciales usan sus propios formatos de reintento. El plan unido pasa por `leer_plan_reparado` antes de instalar. La caché conserva la clave existente y guarda el plan con la lista revisada. El consumo y la comprobación de HEAD siguen en el flujo de planificación.
3. **Pantalla.** Nuevo proyecto muestra una lista editable con los fragmentos de origen y un bloque plegado para el contexto. Antes de armar las fases, indica el rango de consultas. La etapa real y los cambios hechos en la lista se recuperan con el borrador. La cuenta de asignación incluye funciones y restricciones. Unir y partir conservan los IDs. Quitar una fase señala qué requisitos quedan sin fase y ofrece retirarlos o volver a planificar.

## Pruebas antes y después

| Corrida | Antes | Después |
| --- | ---: | ---: |
| `cargo test --locked` en `fiber-rs` | 839 aprobadas, 19 fallidas, 20 ignoradas | 843 aprobadas, las mismas 19 fallidas, 20 ignoradas |
| `cargo test --locked` en `src-tauri` | 296 aprobadas, 0 fallidas, 2 ignoradas | 301 aprobadas, 0 fallidas, 2 ignoradas |
| `bun test` | 1.394 aprobadas, 12 fallidas | 1.397 aprobadas, las mismas 12 fallidas |
| `bun run check` | 5 archivos por encima de 950 líneas | 4 archivos preexistentes por encima de 950 líneas |
| `svelte-check` directo, con el mismo `tsconfig.json` | 2.900 diagnósticos de error | 2.936 diagnósticos de error |
| Playwright con Bun | 40 pruebas bloqueadas al iniciar el navegador | 42 bloqueadas al iniciar el navegador, incluidas las dos nuevas |

Las 19 pruebas de aislamiento de `fiber-rs` toparon con `sandbox-exec: sandbox_apply: Operation not permitted`. La suite se detuvo al final de las pruebas de biblioteca en ambas corridas. Una corrida intermedia de Tauri falló en `design::nativa::tests::avisa_cuando_nadie_atiende`, que espera una conexión rechazada después de liberar un puerto. La corrida completa posterior pasó. Los 12 fallos de Bun corresponden a las mismas pruebas de paleta y formato de fecha que fallaban antes.

`bun run check` se detuvo en el límite de líneas. La ejecución directa de `svelte-check` produjo diagnósticos adicionales en los componentes de la revisión, asociados a la resolución de `svelte/types/index.d.ts` como módulo y a la inferencia de elementos como `unknown`. `bun run build` pasó y el compilador de Svelte compiló los componentes nuevos y el arnés sin avisos.

Las pruebas simuladas cubren los tres tipos de omisión, las posiciones de criterio inválidas, el aislamiento de requisitos por fase, la reanudación desde la cuarta fase, la equivalencia de validación con el método corto y la creación de un objetivo a partir del plan guardado. Las pruebas de interfaz con Bun cubren la edición de requisitos, la recuperación del borrador y de la etapa activa, y unir, partir y quitar fases.

## Pedido sintético

El pedido tiene 10.038 bytes, cuatro fases previstas y 44 requisitos. Son 40 funciones, dos restricciones, una regla de proceso y una exclusión. Incluye viñetas, una tabla y fragmentos de contexto.

| Método | Consultas sin correcciones | Bytes UTF-8 de instrucciones |
| --- | ---: | ---: |
| Anterior | 1 | 19.437 |
| Por partes | 6 | 90.929 |

En el método por partes, la extracción usó 12.737 bytes y el esqueleto 17.599. Los cuatro detalles usaron 14.996, 15.094, 15.141 y 15.362 bytes. Son tamaños de las instrucciones que genera la aplicación con inventario simulado vacío, sin mensajes propios del proveedor ni la revisión previa del pedido. El reintento del ensayo reutilizó el esqueleto y los tres detalles aceptados.

## Pendientes y entrega

- La comprobación visual y de teclado a 1100×700 en tema claro y oscuro quedó bloqueada. Chromium abortó en `MachPortRendezvousServer` con `Permission denied (1100)`. La solicitud para ejecutar Playwright y las pruebas de aislamiento fuera del sandbox devolvió `approval request failed`.
- La comparación con un pedido y un agente reales queda pendiente para Jared. Las pruebas usaron respuestas simuladas.
- Los cambios quedaron en el worktree. Git devolvió `Operation not permitted` al crear `.git/worktrees/plan-por-partes/index.lock` y la solicitud de escalación devolvió `approval request failed`. Quedaron tres parches, uno por fase, como alternativa a los commits bloqueados. No se hizo push.
