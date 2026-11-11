# AHORRO-3

- Cambio: `auditorPrompt` vive en `server/mission-orchestration.mjs` y lo llama el ejecutor de misiones en `live-runner.mjs`. El prompt ya no incluye hashes de archivos ni del diff. Entrega hasta 20.000 caracteres de diff completos; si excede ese límite, indica usar las herramientas de lectura existentes. El contrato JSON y el veredicto siguen iguales.
- Ahorro: elimina 64 caracteres hexadecimales por archivo y reduce hasta 20.000 caracteres de diff por auditoría grande. En diffs pequeños evita lectura adicional al incluir el diff completo.
- Riesgo: un auditor de diffs grandes debe consultar los archivos para ver la parte truncada. El motor sigue comprobando SHA-256 en `candidateFingerprint`, sin depender de que el modelo repita hashes.
- Verificación: `bun test tests/*.test.mjs` antes y después: 151 pasan, 2 omitidas, 35 fallan por la misma base de SQLite. La prueba nueva del prompt pasa en `server/mission-orchestration.test.mjs`; ese archivo completo conserva 16 fallos de sandbox del entorno.
- No verificado: ahorro real de tokens con proveedores ni ejecución de misiones reales.

AHORRO-3: TERMINADO
