import type { Seccion, PestanaProyecto } from '$lib/estado';

export const secciones: Record<Seccion, string> = {
  hoy: 'Hoy', entradas: 'Entradas', proyectos: 'Proyectos', biblioteca: 'Biblioteca', ajustes: 'Ajustes',
};
export const pestanasProyecto: { id: PestanaProyecto; titulo: string }[] = [
  { id: 'chat', titulo: 'Chat del agente' },
  { id: 'fases', titulo: 'Fases' },
  { id: 'diff', titulo: 'Diff' },
  { id: 'diseno', titulo: 'Diseño / Navegador' },
  { id: 'codigo', titulo: 'Código' },
];
export const panelesCuotas = [{ id: 'cuotas', nombre: 'Cuotas por cuenta', icono: 'onda' }] as const;
export const herramientasAsistente = [
  { id: 'coordinador', nombre: 'Coordinador de agentes', cargar: () => import('./asistente/coordinador/Coordinador.svelte') },
] as const;

export const panelesHerramientas = [
  { id: 'automatizaciones', nombre: 'Automatizaciones', icono: 'reloj' },
  { id: 'terminal', nombre: 'Terminales', icono: 'portatil' },
  { id: 'inspector', nombre: 'Inspector', icono: 'codigo' },
  { id: 'notas', nombre: 'Notas rápidas', icono: 'notas' },
  { id: 'skills', nombre: 'Skills y plugins', icono: 'libro' },
] as const;
