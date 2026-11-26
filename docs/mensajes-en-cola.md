# Mensajes en cola

Las notas del operador se guardan en el objetivo y se entregan al comenzar el siguiente intento autorizado. Pueden dirigirse a una fase concreta o a la próxima fase disponible. Encolar, editar y cancelar no inicia misiones, no cambia aprobaciones ni consume presupuesto. Solo las notas pendientes pueden modificarse.

El despacho reserva las notas en la misma escritura que el intento. Cada nota se entrega una sola vez, en orden de llegada, con un máximo de 4000 caracteres por turno. Las misiones con plantilla no las consumen. Si un intento termina sin ningún recibo de invocación (normalmente un fallo antes de lanzar al agente, pero también si el primer agente se cancela o agota el tiempo), las notas vuelven a estar pendientes y podrían leerse otra vez. Si la aplicación se reinicia durante una misión, la entrega queda registrada con su identificador de misión y no se repite.

Las notas se añaden a los prompts del supervisor y del implementador. No alteran el manifiesto persistido, el objetivo, el alcance, el aislamiento, las pruebas, la auditoría ni el presupuesto. Una instrucción que pida ampliar permisos o archivos se ignora.

No se puede redirigir una fase mientras corre: `claude -p`, `codex exec` y `agy -p` se lanzan una vez con la entrada estándar cerrada. Para cambiar una fase ya iniciada hay que cancelarla y volver a autorizarla.

No pegues claves ni otros secretos en las notas. La cola conserva hasta 20 pendientes y 100 notas en total; al alcanzar el límite histórico se eliminan primero las entregadas o canceladas más antiguas.

La nota es texto dentro del prompt: la garantía de alcance no depende de que el agente obedezca el encabezado, sino de que archivos, sandbox, comandos, auditoría de alcance y presupuesto salen del manifiesto autorizado, que la nota no modifica. Una nota pendiente se puede retirar siempre. No se admite dirigir notas a una fase verificada o descartada.
