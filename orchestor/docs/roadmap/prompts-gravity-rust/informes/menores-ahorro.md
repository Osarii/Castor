# Informe: Dos arreglos menores en la rama de ahorro

## 1. Corrección de aserción obsoleta en pruebas de confiabilidad

- **Archivo modificado:** `orchestor/tests/live-runner-reliability.test.mjs` (línea ~62).
- **Causa del fallo:** La prueba esperaba propiedades obsoletas (`refusal.detail.contract` y `refusal.detail.required_script`) del error `SINGLE_MODE_TEST_CONTRACT_MISMATCH`. En `server/live-runner.mjs`, el detalle lanzado por el contrato actual es `{ allowed_scripts: [DEFAULT_TEST_CONTRACT.script, VITEST_SINGLE_TEST_CONTRACT.script], project: script ?? null }` (permitiendo `'node --test'` y `'vitest run'`). El código de producción es correcto y no tiene defectos.
- **Cambio mínimo aplicado:** Se actualizó la aserción para verificar la estructura real de `refusal.detail`:
  ```javascript
  assert.deepEqual(refusal.detail, { allowed_scripts: ['node --test', 'vitest run'], project: marker(markers, 'test') });
  ```
- **Resultado:** La prueba ahora pasa limpiamente.

## 2. Documentación del ejecutor oficial de pruebas

- **Archivo modificado:** `orchestor/README.md`.
- **Contenido añadido:** Se documentó que el ejecutor oficial es `node --test tests/*.test.mjs` y `node --test server/*.test.mjs` (Node 22), advirtiendo que `bun test` genera ~34 fallos falsos debido a SQLite WAL y hooks de módulos.
- **Nota sobre referencias:** El archivo `diagnostico-35-fallos.md` no existe en este worktree, por lo que no se cita en la documentación.

## 3. Verificación de suites

- `node --test tests/*.test.mjs`:
  - 194 pruebas en total: **192 aprobadas, 0 fallidas, 2 omitidas**.
  - Sin fallos nuevos ni preexistentes (se resolvió el único fallo que existía).
- `node --test server/*.test.mjs`:
  - 73 pruebas en total: **70 aprobadas, 3 fallidas de base**.
  - Se mantienen exactamente las mismas 4 líneas `✖` de base que ya existían previamente, sin ningún cambio ni regresión.

MENORES-A: TERMINADO
