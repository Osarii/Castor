import type { Seccion, PestanaProyecto } from '$lib/estado';

export const secciones: Record<Seccion, string> = {
  hoy: 'Hoy', entradas: 'Entradas', proyectos: 'Proyectos', biblioteca: 'Biblioteca',
};
export const pestanasProyecto: { id: PestanaProyecto; titulo: string }[] = [
  { id: 'resumen', titulo: 'Resumen' },
  { id: 'chat', titulo: 'Chat' },
  { id: 'fases', titulo: 'Fases' },
  { id: 'lienzo', titulo: 'Lienzo' },
  { id: 'diseno', titulo: 'Diseño' },
];
