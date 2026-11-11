# AHORRO-4

- Cambio: la reparación recibe las instrucciones originales del Supervisor (máximo 6.000 caracteres, igual que la implementación), los hallazgos, los nombres de pruebas fallidas cuando aparecen en líneas TAP `not ok`, y los últimos 3.000 caracteres de la salida de pruebas.
- Ahorro: evita que el agente vuelva a descubrir las interfaces ya descritas por el Supervisor. No hay medición de tokens ni misiones reales ejecutadas.
- Riesgo: solo se extraen nombres del formato TAP; otros formatos conservan la salida de pruebas sin lista de nombres.
- Verificación: prueba nueva del prompt. Suite solicitada antes y después: 151 pasan, 2 omitidas, 35 fallan; los mismos 35 nombres fallan en ambos casos por errores de SQLite. La prueba aislada del módulo conserva 16 fallos de sandbox del entorno.
- No verificado: ahorro de tokens con proveedores reales.
