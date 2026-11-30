# p42: permisos de las IAs — implementación parcial, ejecución pendiente

Estado histórico: [p43](p43-permisos.md) retira el bloqueo global y documenta la ejecución y sus límites efectivos por proveedor.

## Implementado

Selector Completo / Medio / Estricto en Ajustes, Nueva tarea y Crear objetivo; indicador y cambio explícito desde el resumen de Fases. El detalle persistente también muestra la política guardada. Se conserva la paleta y se usan controles nativos, sin dependencias, sondeos, recorridos de proyecto ni servicios nuevos al arrancar.

La preferencia local solo se consulta al crear; no migra tareas guardadas. `politica.permisos` ausente en una tarea guardada significa «Heredado · conserva su política». Al crear mediante Fiber, ausente, null o desconocido se normaliza a Medio. El frontend adjunta explícitamente la preferencia elegida en Ajustes. Un valor desconocido nunca selecciona Completo.

Completo exige confirmación en español y el backend exige `permisos_confirmados: true` al crear. El cambio de una tarea exige `confirmado: true`, pausa y ausencia de ejecución, entregas o checkpoints. Se incrementa la revisión y se revocan aprobaciones, conservando contadores, historial y topes existentes. El formulario permite indicar archivos exactos al pasar a Estricto. Se rechaza cambiar una tarea con aceptación protegida a alcance total, para no desproteger evidencia.

El compilador de políticas Rust fija estos contratos, independientes del modelo:

| Política | Alcance | Revisión manual | Reparaciones / llamadas por intento |
| --- | --- | --- | --- |
| Completo | `**` | No por fase | 10 / 96 |
| Medio | `**` | No por fase; arranque explícito de la tarea | 3 / 32 |
| Estricto | Archivos exactos, sin comodines | Por fase | 0 / 3 |

Los tres tienen tope total de llamadas: se conserva el explícito; si falta, 600. Completo tiene límites amplios finitos, nunca cuota ilimitada. Con un tope menor al coste reservado por intento, el presupuesto impide despachar; no se eleva silenciosamente. Las pausas por fallos, estancamiento, cancelación o recuperación siguen siendo controles de seguridad.

## Bloqueo material del motor

**Los modos nuevos todavía no ejecutan tareas.** El control real se aplica en Fiber antes de reservar cuota o lanzar procesos, tanto en despacho serial como concurrente; Tauri también comprueba antes de reanudar. Las entradas de continuar y aprobar del núcleo fallan antes de modificar la tarea. No es una implementación operativa de toda la tabla solicitada y no debe presentarse como terminada.

Motivos concretos en el código actual:

- macOS, `isolation/macos.rs`: el perfil parte de `allow default` y limita escrituras, pero no confina lecturas al proyecto ni excluye todos los secretos. `lectura_rx` no se utiliza para restringir lecturas en este perfil.
- Codex usa `NativoDelAgente` en macOS para evitar Seatbelt anidado. Cambiar `permitir_red` en la solicitud no cambia el sandbox interno de Codex. No se declara red segura mediante una bandera que ese camino ignora.
- Los CLIs requieren sus carpetas de sesión; Claude incluso puede usar el llavero por preferencia existente. No es correcto afirmar que esos procesos no pueden leer llaves o escribir fuera del proyecto.
- Claude implementador bloquea Bash; Gravity recibe restricciones de herramientas; Codex ofrece comandos dentro de su propio sandbox. No existe un canal común que autorice únicamente pruebas en Estricto o comandos del proyecto en los otros modos.
- Dar red general y shell no permite al motor distinguir acceso necesario de un push/publicación por HTTPS, ni impedirlo solo con una instrucción en el prompt. Las auditorías de archivos posteriores tampoco previenen una lectura o publicación ya realizada.

Por tanto, quedan pendientes Internet, instalación de dependencias, comandos generales, protección preventiva uniforme de secretos/Git/rutas externas y el arranque sin aprobaciones posteriores de Completo. Primero hace falta un canal de herramientas controlado, con autenticación del proveedor separada de las herramientas del agente y aislamiento verificable por plataforma. **No se añadió un bypass, no se simuló permiso efectivo y no se debilitó el aislamiento heredado.** La interfaz informa el bloqueo antes de guardar.

Decisión nocturna: se permite preparar y guardar la política y se bloquea su ejecución, en lugar de habilitar capacidades que violan los límites comunes. Esto implica que las tareas nuevas en Medio tampoco arrancan todavía. Las tareas heredadas conservan su comportamiento y sus limitaciones previas; cambiarles el modo es explícito y las deja sujetas al bloqueo nuevo. No se restringieron retroactivamente sus políticas.

Android no contiene estos flujos de objetivos/IA: se mantuvo su aplicación sin cambios. No se atribuye aislamiento de escritorio a Android ni a Windows sin prueba nativa.

## Verificación

Se prueban las políticas por modo, límites, fallback, persistencia heredada, confirmación, cambio atómico, revocación, rutas protegidas y ausencia de cuota/procesos en los despachos bloqueados. Las pruebas de ejecución heredada cargan expresamente objetivos anteriores a p42; no se agrega una opción de producción para eludir el bloqueo.

Resultados finales:

- `bun test src`: 563 pasan, 0 fallan.
- `bun run check`: 0 errores y 0 advertencias; todos los archivos controlados bajo 950 líneas. Rust modificado también bajo el techo; `autonomia.rs` queda en 914 líneas al extraer su prueba existente a un módulo.
- Fiber, `cargo test --offline`: 279 pasan, 11 fallan y 2 ignoradas en la biblioteca. Los 11 fallos corresponden a API/MCP que abren listeners, pruebas de `sandbox-exec`, preparación aislada y canario del proveedor: el entorno devuelve `Operation not permitted`. No se omiten ni se debilitan.
- Fiber, las nueve suites de integración ejecutadas explícitamente: 71 pasan, 0 fallan. Se ejecutaron por separado porque el fallo de la biblioteca detiene la orden general antes de llegar a esas suites.
- Pruebas dirigidas `cargo test --offline permisos`: 12 pasan, incluidas las siete pruebas nuevas del módulo y las coincidencias previas.
- Tauri, `cargo test --offline`: 102 pasan y 2 fallan. `auth_github::tests::cancelacion_y_plazo_liberan_listener` y `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla` fallan al abrir puertos locales prohibidos por este entorno.
- `git diff --check`: sin errores. El detector de interfaz solo señaló el borde preexistente de la línea de tiempo de Fases; no se cambió la dirección visual del compañero.

No se verificaron interfaz nativa renderizada, Android, Windows ni rendimiento en hardware. No se ejecutaron agentes reales, servicios externos, migraciones, descargas, Playwright ni operaciones Git de publicación o modificación de ramas de este repositorio. Para habilitar la ejecución de p42 sigue pendiente resolver el canal controlado y probar el aislamiento real; quitar el guard por sí solo sería inseguro.
