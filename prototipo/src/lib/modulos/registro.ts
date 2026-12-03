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
// Solo funciones: importar el registro no monta vistas ni inicia sus servicios.
export const cargadoresPaneles = {
  cerebro: () => import('./cerebro/Panel.svelte'),
  apps: () => import('./apps/Panel.svelte'),
  automatizaciones: () => import('./automatizaciones/Automatizaciones.svelte'),
  terminal: () => import('./terminal/TerminalPanel.svelte'),
  inspector: () => import('./inspector/PanelInspector.svelte'),
  notas: () => import('./notas/Notas.svelte'),
  skills: () => import('./skills/Skills.svelte'),
  complementos: () => import('./skills/Complementos.svelte'),
  cuotas: () => import('./cuotas/PanelCuotas.svelte'),
};
export const mensajesPaneles: Record<keyof typeof cargadoresPaneles, readonly [string, string]> = {
  cerebro: ['Abriendo Cerebro…', 'No se pudo abrir Cerebro.'],
  apps: ['Abriendo Apps…', 'No se pudo abrir Apps.'],
  automatizaciones: ['Abriendo automatizaciones…', 'No se pudieron abrir las automatizaciones.'],
  terminal: ['Abriendo terminales…', 'No se pudieron abrir las terminales.'],
  inspector: ['Abriendo inspector…', 'No se pudo abrir el inspector.'],
  notas: ['Abriendo notas…', 'No se pudieron abrir las notas.'],
  skills: ['Abriendo skills y plugins…', 'No se pudo abrir la galería. Ciérrala y vuelve a intentarlo.'],
  complementos: ['Abriendo complementos…', 'No se pudieron abrir los complementos.'],
  cuotas: ['Abriendo cuotas…', 'No se pudieron abrir las cuotas.'],
};
export const herramientasAsistente = [
  { id: 'coordinador', nombre: 'Coordinador de agentes', cargar: () => import('./asistente/coordinador/Coordinador.svelte') },
] as const;

export const panelesHerramientas = [
  { id: 'cerebro', nombre: 'Cerebro', icono: 'nodo' },
  { id: 'apps', nombre: 'Apps', icono: 'ventanas' },
  { id: 'automatizaciones', nombre: 'Automatizaciones', icono: 'reloj' },
  { id: 'terminal', nombre: 'Terminales', icono: 'portatil' },
  { id: 'inspector', nombre: 'Inspector', icono: 'codigo' },
  { id: 'notas', nombre: 'Notas rápidas', icono: 'notas' },
  { id: 'skills', nombre: 'Skills y plugins', icono: 'libro' },
  { id: 'complementos', nombre: 'Complementos', icono: 'herramienta' },
] as const;
