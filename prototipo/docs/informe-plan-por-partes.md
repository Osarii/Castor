# Planificar un pedido largo en una consulta y controlar sus puntos

Rama `claude/plan-una-consulta`, con base `713537e5`. Reemplaza el método por partes, que extraía requisitos, armaba un esqueleto y detallaba cada fase por separado. El método nuevo se usa cuando la especificación supera 4.000 bytes UTF-8. Hasta ese tamaño, las instrucciones y las consultas son las de antes. El tope del pedido sigue en 16.000 bytes.

## Cómo funciona

1. **Rust numera el pedido** (`requisitos_plan::fragmentar`). Cada párrafo, viñeta o fila de tabla recibe un id. Los títulos quedan en su lugar.
2. **Una consulta arma el plan completo.** El pedido viaja una sola vez, ya numerado. Además de las fases, el agente devuelve `cobertura` (por fase y posición de criterio, qué puntos comprueba) y `fuera` (puntos de contexto, proceso o exclusión, con motivo).
3. **Rust comprueba la cobertura.** Una cita a un punto o criterio inexistente no cuenta, y ese punto queda sin cubrir.
4. **Hay como máximo una segunda consulta.** Si la primera respuesta es inválida, es la corrección. Si el plan es válido pero olvida puntos, es una consulta corta con esos puntos y un resumen de las fases. Rust suma los agregados al final de cada fase; si los de una fase incumplen las reglas del plan, esa fase queda como estaba.
5. **Lo que siga faltando lo resuelve la persona.** El plan se muestra con los puntos sin cubrir, que se asignan a una fase o se retiran. También ocurre si la consulta corta falla.

## Consultas por caso

| Caso | Consultas |
| --- | ---: |
| Todo cubierto en la primera respuesta | 1 |
| Primera respuesta válida con puntos olvidados | 2 |
| Primera respuesta inválida, aunque la corrección olvide puntos | 2 |
| Corrección también inválida (error) | 2 |
| La persona reintenta después de ese error | 1 más, a partir de la respuesta guardada |
| Reabrir un plan listo o con puntos pendientes | 0 |
| Reintentar cuando falló la instalación de paquetes | 0 |

El plan se guarda con su cobertura antes de instalar y otra vez con el HEAD nuevo. La caché con la forma anterior `{plan, requisitos}` se ignora sin error, y los objetivos ya creados se siguen leyendo.

## Revisión inicial

En pedidos largos ya no se hace. La pantalla descartaba el texto mejorado y solo usaba `tipo_proyecto`, `palabras_skills`, el stack y las preguntas de datos faltantes. El tipo, las palabras y las preguntas se piden ahora en la única consulta. El stack se puede elegir antes de planificar; si no se elige, las instrucciones conservan la misma regla para decidirlo.

Las preguntas aparecen con el plan, ya no antes. Cada respuesta se agrega como criterio a la fase que la usa, sin otra consulta, y «Crear proyecto» queda bloqueado hasta responder o elegir «Que Quimera lo decida».

## Creación

`crear_objetivo_por_fases` vuelve a numerar el pedido y rechaza los puntos que no estén cubiertos, declarados fuera por el agente o retirados por la persona. Las citas se quitan antes de crear el objetivo para no sumar texto a cada fase.

## Bytes de instrucciones

Medido con un pedido real de 12.367 bytes y 89 puntos, sin consultar a ningún agente. Son los textos que genera la aplicación con inventario vacío, sin los mensajes propios del proveedor.

| Método | Consultas | Bytes |
| --- | ---: | ---: |
| Anterior, 6 fases | 8 | 136.538 |
| Nuevo, todo cubierto | 1 | 24.329 |
| Nuevo, con 4 puntos olvidados | 2 | 33.910 (24.329 + 9.581) |
| Plan corto aplicado al mismo pedido, como referencia | 1 | 21.766 |

La fila del método anterior no incluye la revisión inicial, que era una novena consulta. Las fases y respuestas son simuladas, así que el tamaño de la segunda consulta depende del plan real. La corrección de una respuesta inválida repite las instrucciones y agrega la respuesta rechazada; no está en la tabla.

Para repetir la medición del método nuevo, desde `src-tauri`: `QUIMERA_PEDIDO_MEDICION=/ruta/PEDIDO.md cargo test medir_un_pedido -- --ignored --nocapture`. La del anterior se hizo con el código de `713537e5`.

## Pruebas

| Corrida | Antes | Después |
| --- | ---: | ---: |
| `fiber-rs`, biblioteca | 862 aprobadas | 865 aprobadas, 0 fallidas |
| `src-tauri` | 304 aprobadas | 309 aprobadas, 0 fallidas |
| `bun test` | 1.397 aprobadas, 12 fallidas | 1.404 aprobadas, las mismas 12 fallidas |
| `svelte-check` | 0 errores | 0 errores |

Las 12 fallas son de paleta y formato de fecha. `bun run build` pasa. `scripts/lineas.ts` marca los mismos 4 archivos que antes.

El arnés `tests/design/plan-por-partes.html` se recorrió en un navegador a 1100×700 con respuestas simuladas: planificar, reabrir con la consulta en curso, asignar, retirar, unir, partir, quitar y crear. El foco pasa al punto siguiente o al resumen.

## Pendientes

- Probar con un agente real: falta saber cuántos puntos olvida y si respeta el formato de `cobertura`.
- Ver la pantalla dentro de la aplicación. La prueba de Playwright está actualizada, pero no se ejecutó porque en este equipo no están sus navegadores.
