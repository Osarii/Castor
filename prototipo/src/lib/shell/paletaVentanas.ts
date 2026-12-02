import type { NombreIcono } from '$lib/iconos';

type Ventanas = {
  trabajos: readonly { id: string; minimizada: boolean; navegacion: { nav: { proyecto: string | null; tarea: string | null } } }[];
  paneles: readonly { id: string; minimizada: boolean }[];
};
type Aplicacion = { id: string; nombre: string; icono: NombreIcono };
export type FilaVentana = { id: string; titulo: string; detalle: string; icono: NombreIcono };
export const norm = (texto: string) => texto.toLocaleLowerCase('es').normalize('NFD').replace(/\p{M}/gu, '');

export function filasVentanas(
  escritorio: Ventanas,
  aplicaciones: readonly Aplicacion[],
  proyectos: readonly { id: string; nombre: string }[],
  tareas: readonly { id: string; titulo: string }[],
  consulta = '',
): FilaVentana[] {
  const trabajos = escritorio.trabajos.map((v, i): FilaVentana => {
    const nav = v.navegacion.nav;
    const proyecto = proyectos.find(p => p.id === nav.proyecto)?.nombre?.trim();
    const tarea = tareas.find(t => t.id === nav.tarea)?.titulo?.trim();
    return {
      id: v.id,
      titulo: [proyecto || (nav.proyecto ? 'Proyecto sin cargar' : ''), tarea || (nav.tarea ? 'Tarea sin cargar' : '')].filter(Boolean).join(' · ') || 'Área de trabajo',
      detalle: `Ventana ${i + 1} · ${v.minimizada ? 'Minimizada' : 'Visible'}`,
      icono: 'maletin',
    };
  });
  const paneles = escritorio.paneles.map((v): FilaVentana => {
    const app = aplicaciones.find(a => a.id === v.id);
    return { id: v.id, titulo: app?.nombre ?? 'Panel sin nombre', detalle: v.minimizada ? 'Minimizada' : 'Visible', icono: app?.icono ?? 'panel' };
  });
  const q = norm(consulta.trim());
  return [...trabajos, ...paneles].filter(v => !q || norm(`${v.titulo} ${v.detalle}`).includes(q));
}

export function seleccionarVentana(id: string, escritorio: Ventanas, mostrar: (id: string) => void): boolean {
  // mostrarVentana abre un panel si el ID ya no existe: comprobar el estado actual antes de llamarla.
  if (!escritorio.trabajos.some(v => v.id === id) && !escritorio.paneles.some(v => v.id === id)) return false;
  mostrar(id);
  return true;
}
