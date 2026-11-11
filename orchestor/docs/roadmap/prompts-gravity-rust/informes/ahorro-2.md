# Ahorro 2 — fase 2

- Cambio: si las pruebas del candidato fallan, el motor omite la invocación del auditor, emite `audit_skipped` con motivo `TESTS_FAILED` y envía los hallazgos y la salida de pruebas a reparación. Con pruebas verdes conserva la auditoría. `VERIFIED` sigue requiriendo pruebas verdes y `PASS` del auditor en el ciclo final.
- Ahorro: una invocación del auditor por cada ciclo con pruebas rojas y alcance válido.
- Riesgo: los ciclos rojos no reciben hallazgos adicionales del auditor; la reparación se guía por la salida de pruebas.
- Verificación: pruebas nuevas para ambos recorridos; suite completa con los mismos 35 fallos de línea base (151 aprobadas frente a 149 antes, por las dos pruebas nuevas).
- No verificado: misiones reales con modelos ni ahorro de tokens medido en producción.
