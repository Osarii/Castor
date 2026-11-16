# Avisos en compuertas

La app de escritorio observa el estado del planificador de Fiber. Si una tarea queda en `AWAITING_APPROVAL`, `BLOCKED`, `BLOCKED_RECOVERY` o `ESCALATED`, muestra una notificación local con la misión, la tarea y la decisión esperada. Repetir el mismo estado de la misma compuerta no vuelve a avisar; un cambio de estado sí. En macOS se usa `osascript`.

Opcionalmente, configure `WEIR_AVISOS_WEBHOOK_URL` al iniciar Weir. El webhook recibe JSON con `mision`, `compuerta` y `texto`; no recibe código ni contenido del proyecto. Por omisión no se envía nada por red. El aviso no aprueba, desbloquea ni reintenta la misión. No se avisa cuando la app no está abierta ni se garantiza entrega si falla el sistema de notificaciones o el webhook.
