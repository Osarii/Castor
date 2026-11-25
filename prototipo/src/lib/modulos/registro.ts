import type { Seccion, PestanaProyecto } from '$lib/estado';

export const secciones: Record<Seccion, string> = {
  hoy: 'Hoy', entradas: 'Entradas', proyectos: 'Proyectos', biblioteca: 'Biblioteca', ajustes: 'Ajustes',
};
export const pestanasProyecto: { id: PestanaProyecto; titulo: string }[] = [
  { id: 'chat', titulo: 'Chat del agente' },
  { id: 'fases', titulo: 'Fases' },
  { id: 'diff', titulo: 'Diff' },
  { id: 'diseno', titulo: 'Diseño / Navegador' },
];
