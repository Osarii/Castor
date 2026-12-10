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

export function motivoTerminal({ iniciada, limite, preparada, hayCarpetas, elegida, cargandoPerfiles, faltaPerfil }: {
  iniciada: boolean; limite: boolean; preparada: boolean; hayCarpetas: boolean; elegida: boolean;
  cargandoPerfiles: boolean; faltaPerfil: boolean;
}) {
  if (iniciada) return limite ? 'Cierra una sesión para abrir otra terminal.' : '';
  if (!preparada) return 'Espera a que esté disponible la configuración de terminal.';
  if (!hayCarpetas) return 'Vincula una carpeta local a un proyecto para abrir su terminal.';
  if (!elegida) return 'Elige un proyecto en Opciones de sesión o abre su terminal directamente.';
  if (cargandoPerfiles) return 'Espera a que se carguen los perfiles.';
  if (faltaPerfil) return 'Elige un perfil o usa el shell del proyecto.';
  return '';
}
