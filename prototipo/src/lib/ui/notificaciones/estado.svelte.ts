import { crearGestorNotificaciones, type Notificacion } from './modelo';
export const notificacionesNuevas = $state<Notificacion[]>([]);
const gestor = crearGestorNotificaciones(() => notificacionesNuevas, valor => notificacionesNuevas.splice(0, notificacionesNuevas.length, ...valor));
export const cerrarNotificacion = gestor.cerrar;
export const notificar = gestor.notificar;
export const limpiarNotificaciones = gestor.limpiar;
