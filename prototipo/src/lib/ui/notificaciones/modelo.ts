export type TipoNotificacion = 'exito' | 'error' | 'advertencia' | 'informacion';
export type Notificacion = { id: number; tipo: TipoNotificacion; mensaje: string; duracion: number };

export function validarNotificacion(tipo: string, mensaje: string, duracion: number): asserts tipo is TipoNotificacion {
  if (!['exito', 'error', 'advertencia', 'informacion'].includes(tipo)) throw new Error('Tipo de notificación desconocido.');
  if (!mensaje.trim() || mensaje.length > 600) throw new Error('El mensaje de notificación debe tener entre 1 y 600 caracteres.');
  if (!Number.isFinite(duracion) || duracion < 0 || duracion > 60_000) throw new Error('La duración de la notificación no es válida.');
}

export function crearGestorNotificaciones(
  leer: () => Notificacion[],
  escribir: (notificaciones: Notificacion[]) => void,
  temporizador = setTimeout,
  cancelarTemporizador = clearTimeout,
) {
  let siguiente = 0;
  const temporizadores = new Map<number, ReturnType<typeof setTimeout>>();
  function cerrar(id: number) {
    const timer = temporizadores.get(id);
    if (timer) cancelarTemporizador(timer);
    temporizadores.delete(id);
    escribir(leer().filter(n => n.id !== id));
  }
  function notificar(tipo: TipoNotificacion, mensaje: string, duracion = 5000) {
    validarNotificacion(tipo, mensaje, duracion);
    const id = ++siguiente;
    escribir([...leer(), { id, tipo, mensaje, duracion }]);
    if (duracion > 0) temporizadores.set(id, temporizador(() => cerrar(id), duracion));
    return id;
  }
  function limpiar() {
    for (const id of [...temporizadores.keys()]) cerrar(id);
    escribir([]);
  }
  return { notificar, cerrar, limpiar };
}
