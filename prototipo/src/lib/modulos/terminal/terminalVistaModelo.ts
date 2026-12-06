import type { SesionUI } from './estado.svelte';

export function resumirSesiones(sesiones: readonly Pick<SesionUI, 'solicitud' | 'estado'>[]) {
  return {
    iniciadas: sesiones.filter(sesion => sesion.solicitud).length,
    enEjecucion: sesiones.filter(sesion => sesion.solicitud && sesion.estado === 'En ejecución').length,
  };
}

export function proyectosConCarpeta<T extends { id: string; repo?: string }>(
  proyectos: readonly T[], contextos: Record<string, { repo?: string }>
) {
  return proyectos.flatMap(proyecto => {
    const carpeta = proyecto.repo || contextos[proyecto.id]?.repo;
    return carpeta ? [{ proyecto, carpeta }] : [];
  });
}

export function proyectoSesion<T extends { id: string }>(
  proyectos: readonly { proyecto: T; carpeta: string }[], id?: string, carpeta?: string
) {
  if (id) return proyectos.find(item => item.proyecto.id === id)?.proyecto;
  const coincidencias = proyectos.filter(item => item.carpeta === carpeta);
  return coincidencias.length === 1 ? coincidencias[0].proyecto : undefined;
}
