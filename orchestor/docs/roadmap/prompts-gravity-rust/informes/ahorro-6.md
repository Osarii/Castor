# Ahorro 6

Se reordenaron los prompts de implementación, auditoría y reparación de misión y del flujo single: instrucciones y contrato primero, objetivo y plan después, datos de ejecución al final. No se eliminaron reglas ni datos. Tres pruebas comprueban prefijos idénticos entre intentos con worktrees, hallazgos, errores y diffs distintos.

Ahorro esperado: más tokens de prefijo reutilizables por la caché del proveedor en intentos de una misma misión. El ahorro real depende de la política de caché del proveedor y no se midió.

Verificación: `bun test tests/*.test.mjs` termina con 156 aprobadas y los mismos 35 fallos previos; las tres pruebas nuevas pasan. No se ejecutaron misiones ni modelos reales. Riesgo: el proveedor podría no cachear estos prefijos o el cambio de orden podría afectar su comportamiento; no se verificó con modelos.
