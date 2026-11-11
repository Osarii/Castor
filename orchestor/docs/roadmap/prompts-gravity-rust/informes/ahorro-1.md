# Ahorro 1 — modelo y esfuerzo de Codex por rol

Se añadió `mission.codexRoles` con entradas opcionales `supervisor`, `implementation`, `audit` y `repair`. Cada entrada acepta `model` y `model_reasoning_effort`; se validan como identificadores cortos sin espacios ni caracteres de control. Cuando se configuran, Codex recibe `--model` y `-c model_reasoning_effort=...`. El recibo y el evento `provider_started` registran los valores efectivos declarados; `null` significa selección por defecto del CLI.

El ahorro depende de los modelos que el operador elija para cada rol. Sin configuración, los argumentos de Codex permanecen iguales. El riesgo es que un modelo o esfuerzo válido en formato no exista en la instalación del operador y Codex rechace la invocación.

No se ejecutaron misiones reales ni se midieron tokens con proveedores. En el flujo de misión actual, Codex solo ejecuta implementación y reparación; supervisor y auditor usan Claude o Antigravity, por lo que sus entradas Codex quedan disponibles sin invocación actual.
