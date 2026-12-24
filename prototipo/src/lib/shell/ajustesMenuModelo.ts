import type { pestanasAjustes } from './navegacionModelo';

export type PestanaAjustes = typeof pestanasAjustes[number]['id'];
export type PantallaMenu = { id: string; nombre: string };

/** Pantallas de adentro de cada opción. Cuotas y Reglas son secciones propias de la navegación. */
export const pantallasAjustes: Partial<Record<PestanaAjustes, readonly PantallaMenu[]>> = {
  ajustes: [{ id: 'cuenta', nombre: 'Cuenta' }, { id: 'compu', nombre: 'Esta compu' }, { id: 'voz', nombre: 'Voz' }, { id: 'avisos', nombre: 'Avisos' }],
  'ajustes-agentes': [{ id: 'agentes', nombre: 'Agentes' }, { id: 'permisos', nombre: 'Permisos y ejecución' }],
  llaves: [{ id: 'sesiones', nombre: 'Sesiones' }, { id: 'keys', nombre: 'API keys' }],
  cuotas: [{ id: 'cuotas', nombre: 'Cuotas' }, { id: 'cupos', nombre: 'Reglas y modelos' }],
  trabajos: [{ id: 'inicio', nombre: 'Resumen' }, { id: 'tablero', nombre: 'Trabajos' }, { id: 'dispositivos', nombre: 'Dispositivos' }, { id: 'avisos', nombre: 'Avisos' }, { id: 'vincular', nombre: 'Vincular' }, { id: 'perfil', nombre: 'Perfil' }, { id: 'privacidad', nombre: 'Privacidad' }],
  apariencia: [{ id: 'tema', nombre: 'Tema' }, { id: 'accesibilidad', nombre: 'Accesibilidad' }],
};

const esSeccion = (id: string): id is 'cuotas' | 'cupos' => id === 'cuotas' || id === 'cupos';

/** Qué pantalla se ve: la que manda la navegación, la última elegida o la primera. */
export function pantallaActiva(pestana: PestanaAjustes, seccion: string, elegidas: Partial<Record<string, string>>) {
  const pantallas = pantallasAjustes[pestana];
  if (!pantallas) return;
  const buscada = pestana === 'cuotas' ? seccion : elegidas[pestana];
  return (pantallas.find(p => p.id === buscada) ?? pantallas[0]).id;
}

/** Sección a la que hay que navegar para ver una pantalla. */
export const seccionDePantalla = (pestana: PestanaAjustes, pantalla: string): PestanaAjustes | 'cupos' => esSeccion(pantalla) ? pantalla : pestana;

/** Combinación que el atajo global entiende, o nada si todavía falta una tecla. */
export function atajoDeTecla(e: Pick<KeyboardEvent, 'ctrlKey' | 'altKey' | 'shiftKey' | 'metaKey' | 'code'>) {
  const tecla = /^Key([A-Z])$/.exec(e.code)?.[1] ?? /^Digit(\d)$/.exec(e.code)?.[1]
    ?? (/^(Space|F\d{1,2}|Enter|Tab|Home|End|PageUp|PageDown|Arrow(Up|Down|Left|Right))$/.test(e.code) ? e.code : undefined);
  const modificadores = [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', e.metaKey && 'Super'].filter(m => m !== false);
  // Mayúscula sola no alcanza: taparía la escritura normal en todas las apps.
  if (!tecla || !(e.ctrlKey || e.altKey || e.metaKey)) return;
  return [...modificadores, tecla].join('+');
}

const nombres: Record<string, string> = {
  space: 'Espacio', super: 'Cmd', meta: 'Cmd', command: 'Cmd', cmd: 'Cmd', control: 'Ctrl', ctrl: 'Ctrl', shift: 'Mayús', option: 'Alt', enter: 'Intro',
  commandorcontrol: 'Cmd', cmdorctrl: 'Cmd', arrowup: '↑', arrowdown: '↓', arrowleft: '←', arrowright: '→',
};
export function teclasDeAtajo(atajo: string) {
  return atajo.split('+').map(t => t.trim()).filter(Boolean).map(t => nombres[t.toLowerCase()] ?? t);
}
