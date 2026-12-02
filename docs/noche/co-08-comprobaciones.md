# Comprobaciones tras co-08

1 de diciembre de 2026. Carpeta inicialmente limpia.

## Causa y corrección

La creación por MCP transmitía los argumentos al motor, pero su esquema cerrado
no publicaba `permisos_confirmados`. El ejemplo y la prueba stdio también omitían
ese campo, aunque las entradas nuevas usan Completo y requieren aprobación
explícita. Se actualizan esquema, ejemplo y documentación; la validación del motor
se conserva intacta.

La prueba stdio comprueba que omitir la confirmación, enviar `false` o enviar el
texto `"true"` se rechaza, y que el booleano `true` permite crear el objetivo
pausado con política Completo. Conserva las comprobaciones de solo lectura,
continuación, recuperación y bloqueo del almacén.

## Verificación

- `bun test src`: 652 pruebas pasan.
- `bun run check`: sin errores ni advertencias; ningún archivo supera 950 líneas.
- `bun run build`: pasa.
- `cargo test --offline --test mcp_stdio` en Fiber: 2 pruebas pasan.
- Las otras ocho suites de integración de Fiber, ejecutadas por separado tras
  el fallo de la suite de biblioteca: 75 pruebas pasan.
- `cargo test --offline` en Fiber: 415 pasan, 14 fallan y 2 quedan ignoradas
  como ya estaban. Los fallos proceden de puertos locales denegados y de
  `sandbox-exec: sandbox_apply: Operation not permitted` en este entorno.
  Afectan a API (1), aislamiento macOS (8), aislamiento privado (2), puente MCP
  (1), preparación aislada (1) y canario del auditor real (1).
  Se repite la prueba API indicada por el plan: vuelve a fallar al enlazar
  `127.0.0.1:0`, con `Operation not permitted`.
- `cargo test --offline` en Tauri: 116 pasan y 7 fallan. Biblioteca (5),
  transporte HTTP (1) y cancelación de autenticación (1) requieren listeners
  locales que este entorno deniega. No se modificaron esas pruebas.

## Pendiente

Repetir las suites completas en un anfitrión que permita puertos locales y
`sandbox-exec`. No se instalaron dependencias ni se usaron servicios reales,
Playwright o Node. No hay cambios en la interfaz ni en la ejecución de agentes;
el único cambio de producción publica el campo y explica su aprobación.
