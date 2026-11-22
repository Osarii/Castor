export type Seccion = 'hoy' | 'entradas' | 'proyectos' | 'biblioteca';
export type PestanaProyecto = 'resumen' | 'chat' | 'fases' | 'lienzo' | 'diseno';
export type Pantalla = 'panel' | 'reuniones' | 'escucha' | 'castor' | 'lienzo' | 'chat' | 'trabajos' | 'design' | 'transcripciones';

export const nav = $state({
  seccion: 'hoy' as Seccion,
  proyecto: null as string | null,
  pestana: 'resumen' as PestanaProyecto,
  entrada: 'reuniones' as 'reuniones' | 'reportes',
  vistaProyectos: 'lista' as 'lista' | 'lienzo',
  menuMovil: false,
  abierto: null as string | null,
  pantalla: 'panel' as Pantalla,
});

export function alternarMenuMovil() { nav.menuMovil = !nav.menuMovil; }
export function cerrarMenuMovil() { nav.menuMovil = false; }

export function irSeccion(seccion: Seccion) {
  nav.seccion = seccion;
  nav.proyecto = null;
  nav.abierto = null;
  nav.menuMovil = false;
  nav.pantalla = seccion === 'hoy' ? 'panel' : seccion === 'biblioteca' ? 'castor' : seccion === 'entradas' ? nav.entrada === 'reportes' ? 'escucha' : 'reuniones' : 'lienzo';
}

export function irProyecto(id: string, pestana: PestanaProyecto = 'resumen') {
  nav.seccion = 'proyectos';
  nav.proyecto = id;
  nav.abierto = id;
  nav.pestana = pestana;
  nav.pantalla = pestana === 'diseno' ? 'design' : pestana === 'chat' ? 'chat' : 'lienzo';
  nav.menuMovil = false;
}

export function irPestana(pestana: PestanaProyecto) {
  if (nav.proyecto) irProyecto(nav.proyecto, pestana);
}

export function ir(pantalla: Pantalla, proyecto?: string) {
  if (proyecto) { irProyecto(proyecto, pantalla === 'chat' ? 'chat' : pantalla === 'design' ? 'diseno' : 'lienzo'); return; }
  if (pantalla === 'panel') irSeccion('hoy');
  else if (pantalla === 'castor') irSeccion('biblioteca');
  else if (pantalla === 'reuniones' || pantalla === 'transcripciones' || pantalla === 'escucha') {
    nav.entrada = pantalla === 'escucha' ? 'reportes' : 'reuniones';
    irSeccion('entradas');
  } else if (pantalla === 'lienzo' || pantalla === 'trabajos') irSeccion('proyectos');
  else if (nav.proyecto) irPestana(pantalla === 'design' ? 'diseno' : 'chat');
}

export function abrirChat() { if (nav.abierto) irProyecto(nav.abierto, 'chat'); }
export function abrirEnLienzo(id: string) { irProyecto(id, 'lienzo'); }
export function alternarProyecto(id: string) { irProyecto(id); }
export function cerrarProyecto() { irSeccion('proyectos'); }
export function retroceder() {
  if (nav.menuMovil) nav.menuMovil = false;
  else if (nav.proyecto) irSeccion('proyectos');
  else if (nav.seccion !== 'hoy') irSeccion('hoy');
}
