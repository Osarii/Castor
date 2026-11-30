import { writable } from 'svelte/store';
import { avisosActivos, enviarAvisosSistema } from '$lib/servicios/vigilanteAvisos';
import { crearServicio, CLAVE } from './servicio';

export const avisoAutomatizaciones = writable('');
export const automatizaciones = crearServicio({
  leer: () => localStorage.getItem(CLAVE),
  guardar: raw => localStorage.setItem(CLAVE, raw),
  exclusivo: accion => {
    if (!navigator.locks) return Promise.reject(new Error('Este entorno no permite bloquear el almacén local. Las automatizaciones están detenidas.'));
    return navigator.locks.request(CLAVE, accion);
  },
  ahora: Date.now, id: () => crypto.randomUUID(),
  programar: (f, ms) => setTimeout(f, ms), cancelar: clearTimeout,
  continuar: async (id, solicitud) => {
    const { ejecutarTrabajo } = await import('./trabajos');
    return ejecutarTrabajo(id, solicitud);
  },
  avisar: mensaje => {
    avisoAutomatizaciones.set(mensaje);
    if (avisosActivos()) void enviarAvisosSistema([{ titulo: 'Quimera: automatizaciones', cuerpo: 'Hay recordatorios o trabajos pendientes de aprobación. Abre Automatizaciones para revisarlos.' }]);
  },
});

export function iniciarAutomatizaciones() {
  let detener = () => {};
  const visibilidad = () => {
    detener();
    if (!document.hidden) detener = automatizaciones.iniciar();
  };
  visibilidad();
  const volver = () => { if (!document.hidden) void automatizaciones.revisar(); };
  const sincronizar = (e: StorageEvent) => { if (e.key === CLAVE || e.key === null) volver(); };
  document.addEventListener('visibilitychange', visibilidad);
  window.addEventListener('focus', volver);
  window.addEventListener('storage', sincronizar);
  return () => {
    detener(); document.removeEventListener('visibilitychange', visibilidad);
    window.removeEventListener('focus', volver); window.removeEventListener('storage', sincronizar);
  };
}
