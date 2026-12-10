# Encargo 41 · Reparaciones con un diagnóstico concreto

La cabecera «Hallazgos del auditor a corregir» identifica la rama de reparación por auditoría. En el código anterior, para entrar a esa rama el ciclo previo debía recibir un veredicto efectivo `REPAIR` con al menos un hallazgo y asignar su archivo a un implementador. Las pruebas fallidas seguían una ruta propia con otro mensaje. Una captura ausente, defectuosa o reprobada también podía producir `REPAIR` al convertir el motivo visual en un hallazgo. No encontré el dictamen ni la evidencia de esa corrida en los registros disponibles del encargo, así que no pude distinguir entre un rechazo de la captura y un hallazgo del auditor.

El mismo síntoma se reprodujo con pruebas en verde, un `REPAIR` que señala un defecto visual en un archivo propio y un plan largo del supervisor. El código anterior contaba el plan y la cabecera contra el tope de 2000 caracteres. Si ya lo alcanzaban, enviaba el plan y la cabecera sin el defecto que disparó el ciclo. La prueba `repair_con_plan_largo_conserva_el_hallazgo_propio_y_el_tope` falló antes de la corrección.

El plan conserva su contenido y el bloque de hallazgos tiene un límite de 2000 caracteres. Los hallazgos propios van primero. Los demás se presentan como generales, con la ruta como referencia cuando está disponible. Si solo hay hallazgos con rutas ajenas a toda la fase, se conserva el bloqueo de alcance. Si `REPAIR` llega sin una descripción concreta, se bloquea con `AUDIT_UNPARSEABLE` y un mensaje que pide revisión del operador. Cuando una prueba falla con salida, la reparación conserva el diagnóstico recortado existente. Si falla sin salida, el ciclo termina con el fallo de pruebas y conserva ese estado para el operador.

## Verificación

| Comando | Antes | Después |
| --- | --- | --- |
| Fiber · `cargo test --lib` | 586 pasan, 16 fallan, 11 ignoradas | 592 pasan, 16 fallan, 11 ignoradas |
| Tauri · `cargo test` | 182 pasan, 10 fallan, 1 ignorada | 182 pasan, 10 fallan, 1 ignorada |
| `bun test src` | 1008 pasan, 0 fallan | 1008 pasan, 0 fallan |
| `bun run check` | 0 errores, 0 advertencias | 0 errores, 0 advertencias |
| `bun scripts/lineas.ts` | 1184 archivos, ninguno sobre 950 líneas | 1184 archivos, ninguno sobre 950 líneas |

Pasaron las 17 pruebas de orquestación, incluidas las seis nuevas. Las suites de Rust se ejecutaron dentro del sandbox. Sus restricciones de red local y de `sandbox-exec` explican los fallos de entorno. Tauri también conserva el fallo preexistente `coordinador_alcance::tests::no_propone_node_ni_comandos_vacios`. La verificación fuera del sandbox y el registro en `ESTADO.log` requieren permisos que esta sesión no tiene.
