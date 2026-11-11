# Ahorro 0b: reservas de medición

El resumen por rol separa `cache_claude_tokens` (adicional a `input_tokens`) de `cache_codex_tokens` (incluido en `input_tokens`). Una métrica sin datos queda en `null`; `uso_parcial` cuenta invocaciones con uso reportado que omiten alguna métrica de entrada, salida o caché. `sin_uso` sigue contando invocaciones sin objeto de uso.

Esto evita duplicar tokens de entrada de Codex y presentar datos ausentes como cero. No reduce el consumo real; mejora la medición que permitirá evaluar ahorros. Riesgo: consumidores del JSON que esperen `cache_tokens` deberán leer los campos nuevos. No se verificó facturación externa ni se ejecutaron misiones reales con modelos.

Verificación: suite completa antes, 146 aprobadas y 35 fallidas; después, 147 aprobadas y las mismas 35 fallidas. La prueba nueva cubre uso parcial, ceros reales y cachés separados.

AHORRO-0b: TERMINADO
