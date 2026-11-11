# Ahorro 0: medición de tokens por rol

Se agregó `resumirUsoPorRol(recibosOEventos)`, una función pura que agrupa las invocaciones de una misión por el `role` registrado (`supervisor`, `implementer`, `auditor`). Suma tokens de entrada, caché y salida, cuenta invocaciones sin uso reportado y ciclos de reparación distintos. Usa el `usage` ya normalizado por `providerUsage`: Claude incluye `cache_read_input_tokens` y `cache_creation_input_tokens`; Codex incluye `cached_input_tokens` y la suma de sus eventos `turn.completed`. Para Antigravity, lee `agent_outcome.usage` cuando existe.

Al terminar una misión, el archivo de evidencia `<evidenceDir>/<run_id>.json` contiene el campo opcional `uso_por_rol`. Se consulta ese campo junto a `cli_receipts`; no cambian prompts, modelos, límites, flujo ni manifiestos. Una invocación sin uso incrementa `sin_uso`; sus tokens no se presentan como una medición de cero.

Verificación: pruebas unitarias de Claude, Codex, uso ausente, múltiples invocaciones, reparaciones y escritura del archivo de evidencia. Se ejecutó la suite completa con Bun antes (143 aprobadas, 2 omitidas, 35 fallidas) y después (146 aprobadas, 2 omitidas, 35 fallidas). Persisten los mismos fallos previos, entre ellos discrepancias de sandbox y API; las tres pruebas nuevas pasan.

No se ejecutaron misiones reales con modelos ni se verificó consumo facturado contra un proveedor externo.

AHORRO-0: TERMINADO
