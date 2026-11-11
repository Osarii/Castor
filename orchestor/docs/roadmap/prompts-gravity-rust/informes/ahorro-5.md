# Ahorro 5

- `max_tokens` es una configuración opcional de ejecución para misiones. Antes de cada invocación se suma entrada no almacenada en caché y salida de los recibos por rol; si supera el límite, se emite `mission_token_limit_exceeded` y la misión termina `BLOCKED`, sin `VERIFIED`.
- Se evita una invocación adicional tras superar el tope. Sin límite no se ejecuta el cálculo ni cambia el flujo.
- El manifiesto S0 se hashea por sus bytes y contiene `budget`; añadir allí el campo cambiaría su hash. Por eso el límite queda fuera del manifiesto, en `mission.max_tokens`.
- Riesgo: recibos sin uso o con uso parcial subestiman el acumulado. El límite se comprueba entre invocaciones y una invocación puede superar el tope.
- No se verificaron misiones reales con modelos ni consumo real de proveedores.
