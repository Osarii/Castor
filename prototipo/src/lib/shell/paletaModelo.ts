import type { NombreIcono } from '$lib/iconos';

/** Secciones visibles de la paleta, en el orden en que se muestran. */
export const ordenSecciones = ['Esta fase', 'Ir a', 'Acciones', 'Ver', 'Tareas', 'Proyectos', 'Agentes', 'Conversaciones', 'Skills', 'Más'] as const;
export type SeccionPaleta = typeof ordenSecciones[number];

const iconosComando: Record<string, NombreIcono> = {
  ajustes: 'ajustes', llaves: 'candado', 'nuevo-proyecto': 'mas', 'agregar-proyecto': 'descargar',
  'nueva-conversacion': 'chat', 'agentes-detectar': 'girando', 'agentes-agregar': 'agente',
  fuentes: 'panel', 'panel-inspector': 'panel', 'lista-proyectos': 'ordenar', lienzo: 'mosaico',
  atras: 'atras', cuotas: 'reloj', trabajos: 'celular', hoy: 'sol', 'bot-quimera': 'chat', coordinar: 'nodo',
  proyectos: 'maletin', agentes: 'agente', skills: 'herramienta', automatizaciones: 'reloj', siguiente: 'campana',
  'fase-aprobar': 'check', 'fase-auditar': 'escudo', 'fase-ajustar': 'ajustar', 'fase-descartar': 'cerrar',
  consumo: 'onda', terminal: 'codigo', navegador: 'globo', notas: 'notas', inspector: 'ojo', apps: 'ventanas',
  concentracion: 'pausa', recorrido: 'play',
};

export function iconoComando(id: string): NombreIcono {
  return iconosComando[id] ?? 'panel';
}

/** Sección de un comando del registro de escritorio según su menú. */
export function seccionMenu(menu: string): SeccionPaleta {
  if (menu === 'Fase') return 'Esta fase';
  if (menu === 'Ir' || menu === 'Ventana') return 'Ir a';
  if (menu === 'Ver') return 'Ver';
  return 'Acciones';
}

/** Ordena por sección sin alterar el orden relativo dentro de cada una. */
export function agruparPorSeccion<T extends { seccion: SeccionPaleta }>(opciones: T[]): T[] {
  const posicion = (s: SeccionPaleta) => ordenSecciones.indexOf(s);
  return opciones.map((o, i) => ({ o, i })).sort((x, y) => posicion(x.o.seccion) - posicion(y.o.seccion) || x.i - y.i).map(({ o }) => o);
}

/** Convierte un atajo del registro («CmdOrCtrl+Alt+D») o uno ya escrito («⌘⇧A») en teclas separadas. */
export function teclasAtajo(atajo: string | undefined, mac: boolean): string[] {
  if (!atajo) return [];
  if (!atajo.includes('+')) return [...atajo];
  const nombres: Record<string, string> = mac
    ? { CmdOrCtrl: '⌘', Cmd: '⌘', Ctrl: '⌃', Alt: '⌥', Shift: '⇧', Super: '⌘', Enter: '↩' }
    : { CmdOrCtrl: 'Ctrl', Cmd: 'Ctrl', Ctrl: 'Ctrl', Alt: 'Alt', Shift: 'Mayús', Super: 'Win', Enter: '↩' };
  return atajo.split('+').filter(Boolean).map(tecla => nombres[tecla] ?? tecla.toUpperCase());
}
