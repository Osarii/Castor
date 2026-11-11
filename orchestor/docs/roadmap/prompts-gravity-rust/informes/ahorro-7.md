# Ahorro 7 — INCOMPLETO

No se implementó `omitSupervisor`. En los modos `mission` y `gravity-codex`, S0 fija el agente y los archivos autorizados, pero no contiene instrucciones del operador por asignación. `supervisorPrompt` pide al Supervisor redactar esas instrucciones técnicas, incluidas las interfaces de las que dependen otros archivos. `implementerPrompt` y `repairPrompt` consumen `assignment.instructions`; omitir al Supervisor sin otra fuente de instrucciones cambiaría el contrato de ejecución. El modo `single` sigue otro flujo y no usa este Supervisor.

Ahorro: ninguno. Riesgo evitado: enviar a implementación y reparación instrucciones ausentes o inventadas. Para reconsiderarlo, el contrato S0 tendría que recibir instrucciones del operador validadas y vinculadas a cada asignación; eso excede esta fase.

No se verificó una misión real con modelos. La suite de Bun dio 156 aprobadas, 2 omitidas y 35 fallidas tanto antes como después; los 35 nombres de pruebas fallidas coinciden. Los fallos existentes informan que no se puede abrir la base SQLite.
