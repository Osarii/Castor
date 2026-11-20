# Pendientes de integración Fiber en Tauri

- La interfaz de escritorio hoy crea `lanzamientos` en Supabase. Falta conectar ese flujo a los comandos Tauri de Fiber: validar la sesión del FDE, generar el manifiesto por trabajo, tomar el lanzamiento y publicar estados y evidencia. El servidor local y los comandos aún no sustituyen el sondeo del servicio Bun para ese flujo.
- `fiber_rs::api` no expone un servidor con señal de parada ni un handle de cierre de las conexiones SSE. Tauri detiene el hilo aceptador al salir; las conexiones ya abiertas terminan por su cliente.
- La API pública del ejecutor recibe un manifiesto fijo al arrancar. Falta una forma de crear una misión con manifiesto validado por lanzamiento y de asociar directamente `project_id` con ese manifiesto sin reiniciar.
- La cancelación de `LiveRunner` depende de la implementación nativa para terminar el proceso hijo durante una invocación. Requiere prueba real en macOS y Windows.
