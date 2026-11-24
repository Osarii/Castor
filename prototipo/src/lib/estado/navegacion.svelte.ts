export type Seccion = 'hoy' | 'entradas' | 'proyectos' | 'biblioteca';
export type PestanaProyecto = 'resumen' | 'chat' | 'fases' | 'diff' | 'lienzo' | 'diseno';
export type Pantalla = 'panel' | 'reuniones' | 'escucha' | 'castor' | 'lienzo' | 'chat' | 'trabajos' | 'design' | 'transcripciones';

export const nav = $state({
  seccion: 'proyectos' as Seccion,
  proyecto: null as string | null,
  tarea: null as string | null,
  pestana: 'lienzo' as PestanaProyecto,
  entrada: 'reuniones' as 'reuniones' | 'reportes',
  vistaProyectos: 'lista' as 'lista' | 'lienzo',
  menuMovil: false,
  arbolVisible: true,
  abierto: null as string | null,
  pantalla: 'panel' as Pantalla,
  proyectosMinimizados: false,
});
type Destino = Pick<typeof nav, 'seccion' | 'proyecto' | 'tarea' | 'pestana' | 'entrada' | 'pantalla' | 'abierto'>;
const anteriores: Destino[] = [];
const siguientes: Destino[] = [];
export const historial = $state({ atras: false, adelante: false });
function destino(): Destino { const { seccion, proyecto, tarea, pestana, entrada, pantalla, abierto } = nav; return { seccion, proyecto, tarea, pestana, entrada, pantalla, abierto }; }
function actualizarHistorial() { historial.atras = anteriores.length > 0; historial.adelante = siguientes.length > 0; }
function registrar() { anteriores.push(destino()); siguientes.length = 0; actualizarHistorial(); }
function restaurar(d: Destino) { Object.assign(nav, d); nav.menuMovil = false; actualizarHistorial(); }

export function alternarMenuMovil() { nav.menuMovil = !nav.menuMovil; }
export function cerrarMenuMovil() { nav.menuMovil = false; }

export function irSeccion(seccion: Seccion) {
  registrar();
  nav.seccion = seccion;
  nav.proyecto = null;
  nav.tarea = null;
  nav.abierto = null;
  nav.menuMovil = false;
  nav.pantalla = seccion === 'hoy' ? 'panel' : seccion === 'biblioteca' ? 'castor' : seccion === 'entradas' ? nav.entrada === 'reportes' ? 'escucha' : 'reuniones' : 'lienzo';
}

export function irProyecto(id: string, pestana: PestanaProyecto = 'lienzo') {
  registrar();
  nav.seccion = 'proyectos';
  nav.proyecto = id;
  nav.tarea = null;
  nav.abierto = id;
  nav.pestana = pestana;
  nav.pantalla = pestana === 'diseno' ? 'design' : pestana === 'chat' ? 'chat' : 'lienzo';
  nav.menuMovil = false;
}

export function irTarea(proyectoId: string, tareaId: string, pestana: PestanaProyecto = 'chat') {
  registrar();
  nav.seccion = 'proyectos';
  nav.proyecto = proyectoId;
  nav.abierto = proyectoId;
  nav.pestana = pestana;
  nav.pantalla = pestana === 'diseno' ? 'design' : pestana === 'chat' ? 'chat' : 'lienzo';
  nav.menuMovil = false;
  nav.tarea = tareaId;
}

export function irPestana(pestana: PestanaProyecto) {
  if (nav.proyecto) {
    registrar();
    nav.pestana = pestana;
    nav.pantalla = pestana === 'diseno' ? 'design' : pestana === 'chat' ? 'chat' : 'lienzo';
  }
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

export function abrirChat() { if (nav.abierto) nav.tarea ? irTarea(nav.abierto, nav.tarea, 'chat') : irProyecto(nav.abierto, 'chat'); }
export function abrirEnLienzo(id: string) { irProyecto(id, 'lienzo'); }
export function alternarProyecto(id: string) { irProyecto(id); }
export function cerrarProyecto() { irSeccion('proyectos'); }
export function retroceder() {
  if (nav.menuMovil) nav.menuMovil = false;
  else if (anteriores.length) { siguientes.push(destino()); restaurar(anteriores.pop()!); }
}
export function avanzar() { if (siguientes.length) { anteriores.push(destino()); restaurar(siguientes.pop()!); } }
