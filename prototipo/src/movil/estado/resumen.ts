import type { AvisoDb, TrabajoDb } from '../datos/tipos';

// Proyecciones de los registros recibidos: ningún contador supone actividad de un equipo.
export function cifrasMovil(trabajos: TrabajoDb[], avisos: AvisoDb[]) {
  return {
    activos: trabajos.filter((t) => t.estado !== 'terminado' && t.estado !== 'pausado').length,
    pausados: trabajos.filter((t) => t.estado === 'pausado').length,
    terminados: trabajos.filter((t) => t.estado === 'terminado').length,
    pendientes: avisos.filter((a) => !a.resuelto).length,
  };
}

export function bandejaMovil(avisos: AvisoDb[]) {
  const orden = (a: AvisoDb, b: AvisoDb) => b.creado.localeCompare(a.creado);
  return {
    pendientes: avisos.filter((a) => !a.resuelto).sort(orden),
    resueltos: avisos.filter((a) => a.resuelto).sort(orden),
  };
}
