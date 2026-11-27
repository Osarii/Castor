# M2 móvil: necesidades del backend

El móvil usa los servicios existentes de Supabase para trabajos, eventos, avisos y dispositivos. El resumen cuenta registros recibidos; la bandeja permite marcar avisos como resueltos y abrir un trabajo asociado. La lista de dispositivos permite desvincular con confirmación.

## Pendiente para backend

- `dispositivos` solo entrega nombre y fecha de vinculación. Para mostrar presencia real por equipo hace falta un estado con última señal, vencimiento y fuente confiable. Hasta entonces la interfaz no afirma que un escritorio esté conectado.
- La suscripción actual de `avisos` escucha solo `INSERT`. Para reflejar resoluciones o cambios hechos en otro dispositivo sin reabrir la app, backend y cliente necesitan eventos `UPDATE` autorizados por destinatario (o una invalidación que vuelva a consultar). La reconexión ya recarga la bandeja.
- `listarTrabajos`, `listarAvisos` y `listarDispositivos` se cargan juntos. Si falla una consulta, el estado actual informa error general y no puede señalar cuál conjunto falló. Conviene separar errores o proveer un resumen atómico si se necesita disponibilidad parcial.
- No existe una acción de decisión específica para cada tipo de aviso; `resolverAviso` solo marca `resuelto`. Si una aprobación debe ejecutar una decisión de negocio, backend debe exponer la acción y su resultado antes de ofrecer ese botón en móvil.
- El último lanzamiento se consulta por trabajo. Para mostrar una bandeja global de ejecuciones o progreso en vivo harían falta listado y suscripción autorizados. No se infiere ese estado a partir de avisos.

## Dudas para resolver de día

- Definir si un trabajo en `revision` cuenta como activo (M2 lo cuenta) y qué categoría de avisos requiere respuesta del consultor frente a mera lectura.
- Confirmar si desvincular el dispositivo que tiene la sesión actual debe cerrar esa sesión de inmediato.
