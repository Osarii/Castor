# Fase 2b: omisión del auditor

La omisión por pruebas rojas se limita a una asignación. Con dos o más, el auditor vuelve a evaluar el candidato y puede dirigir la reparación al dueño del archivo. Un PASS con pruebas rojas sigue convertido en REPAIR por el motor; VERIFIED exige pruebas verdes y auditoría aprobada.

Conteos antes (rama, informados): `server/` 66 pasan, 7 fallan; `tests/` 1 falla. Después (`node --test`): `server/` 70 pasan, 3 fallan; `tests/` 191 pasan, 1 falla, 2 omitidas. Pasan las cuatro pruebas de regresión señaladas y la prueba de omisión con uno y dos implementadores.

Los tres fallos restantes de `server/` coinciden con la base: contrato de ejecución del manifiesto (valor `undefined` donde se espera `0`) y dos casos de alcance que obtienen `FAILED` en vez de `BLOCKED`. El fallo restante de `tests/` está en `live-runner-reliability.test.mjs` (campos de contrato `undefined`). No se verificaron misiones reales, llamadas a modelos ni ejecución con Bun.

AHORRO-2B: TERMINADO
