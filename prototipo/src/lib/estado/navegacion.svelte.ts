import { getContext, setContext } from 'svelte';
export type Seccion = 'hoy' | 'entradas' | 'proyectos' | 'biblioteca' | 'ajustes';
export type PestanaProyecto = 'resumen' | 'chat' | 'fases' | 'diff' | 'lienzo' | 'diseno' | 'codigo';
export type Pantalla = 'panel' | 'reuniones' | 'escucha' | 'quimera' | 'lienzo' | 'chat' | 'trabajos' | 'design' | 'transcripciones';

function leerArbol() { try { return localStorage.getItem('quimera:proyectos-visible') === '1'; } catch { return false; } }
const interfaz = $state({ arbolVisible:leerArbol(), menuMovil:false });
export function crearNavegacion() {
  const nav = $state({
    seccion: 'proyectos' as Seccion,
    proyecto: null as string | null,
    tarea: null as string | null,
    fase: null as string | null,
    pestana: 'lienzo' as PestanaProyecto,
    entrada: 'reuniones' as 'reuniones' | 'reportes',
    vistaProyectos: 'lista' as 'lista' | 'lienzo',
    get menuMovil() { return interfaz.menuMovil; },
    set menuMovil(valor: boolean) { interfaz.menuMovil = valor; },
    get arbolVisible() { return interfaz.arbolVisible; },
    set arbolVisible(valor: boolean) { interfaz.arbolVisible = valor; },
    abierto: null as string | null,
    pantalla: 'panel' as Pantalla,
  });
  type Destino = Pick<typeof nav, 'seccion' | 'proyecto' | 'tarea' | 'pestana' | 'entrada' | 'pantalla' | 'abierto'>;
  const MAX_HISTORIAL = 100;
  const anteriores: Destino[] = [];
  const siguientes: Destino[] = [];
  const historial = $state({ atras: false, adelante: false });
  function destino(): Destino { const { seccion, proyecto, tarea, pestana, entrada, pantalla, abierto } = nav; return { seccion, proyecto, tarea, pestana, entrada, pantalla, abierto }; }
  function apilar(pila: Destino[], valor: Destino) {
    pila.push(valor);
    if (pila.length > MAX_HISTORIAL) pila.splice(0, pila.length - MAX_HISTORIAL);
  }
  function actualizarHistorial() { historial.atras = anteriores.length > 0; historial.adelante = siguientes.length > 0; }
  function registrar() { alActivar?.(nav); apilar(anteriores, destino()); siguientes.length = 0; actualizarHistorial(); }
  function restaurar(d: Destino) {
    if (d.proyecto && d.tarea && alIrTarea?.(d.proyecto, d.tarea, nav)) return false;
    nav.fase = null;
    alActivar?.(nav); Object.assign(nav, d);
    nav.menuMovil = false;
    return true;
  }

  function alternarMenuMovil() { nav.menuMovil = !nav.menuMovil; }
  function cerrarMenuMovil() { nav.menuMovil = false; }

  function irSeccion(seccion: Seccion) {
    registrar();
    nav.seccion = seccion;
    nav.proyecto = null;
    nav.tarea = null;
    nav.fase = null;
    nav.abierto = null;
    nav.menuMovil = false;
    nav.pantalla = seccion === 'hoy' ? 'panel' : seccion === 'biblioteca' ? 'quimera' : seccion === 'entradas' ? nav.entrada === 'reportes' ? 'escucha' : 'reuniones' : 'lienzo';
  }

  function irProyecto(id: string, pestana: PestanaProyecto = 'lienzo') {
    registrar();
    nav.fase = null;
    nav.seccion = 'proyectos';
    nav.proyecto = id;
    nav.tarea = null;
    nav.abierto = id;
    nav.pestana = pestana;
    nav.pantalla = pestana === 'diseno' ? 'design' : pestana === 'chat' ? 'chat' : 'lienzo';
    nav.menuMovil = false;
  }

  function irTarea(proyectoId: string, tareaId: string, pestana: PestanaProyecto = 'chat') {
    if (alIrTarea?.(proyectoId, tareaId, nav)) return;
    registrar();
    nav.fase = null;
    nav.seccion = 'proyectos';
    nav.proyecto = proyectoId;
    nav.abierto = proyectoId;
    nav.pestana = pestana;
    nav.pantalla = pestana === 'diseno' ? 'design' : pestana === 'chat' ? 'chat' : 'lienzo';
    nav.menuMovil = false;
    nav.tarea = tareaId;
  }

  function irPestana(pestana: PestanaProyecto) {
    if (nav.proyecto) {
      registrar();
      nav.fase = null;
      nav.pestana = pestana;
      nav.pantalla = pestana === 'diseno' ? 'design' : pestana === 'chat' ? 'chat' : 'lienzo';
    }
  }

  function ir(pantalla: Pantalla, proyecto?: string) {
    if (proyecto) { irProyecto(proyecto, pantalla === 'chat' ? 'chat' : pantalla === 'design' ? 'diseno' : 'lienzo'); return; }
    if (pantalla === 'panel') irSeccion('hoy');
    else if (pantalla === 'quimera') irSeccion('biblioteca');
    else if (pantalla === 'reuniones' || pantalla === 'transcripciones' || pantalla === 'escucha') {
      nav.entrada = pantalla === 'escucha' ? 'reportes' : 'reuniones';
      irSeccion('entradas');
    } else if (pantalla === 'lienzo' || pantalla === 'trabajos') irSeccion('proyectos');
    else if (nav.proyecto) irPestana(pantalla === 'design' ? 'diseno' : 'chat');
  }

  function abrirChat() { if (nav.abierto) nav.tarea ? irTarea(nav.abierto, nav.tarea, 'chat') : irProyecto(nav.abierto, 'chat'); }
  function abrirEnLienzo(id: string) { irProyecto(id, 'lienzo'); }
  function alternarProyecto(id: string) { irProyecto(id); }
  function cerrarProyecto() { irSeccion('proyectos'); }
  function retroceder() {
    if (nav.menuMovil) nav.menuMovil = false;
    else if (anteriores.length) {
      const actual = destino();
      if (restaurar(anteriores[anteriores.length - 1])) { anteriores.pop(); apilar(siguientes, actual); actualizarHistorial(); }
    }
  }
  function avanzar() {
    if (!siguientes.length) return;
    const actual = destino();
    if (restaurar(siguientes[siguientes.length - 1])) { siguientes.pop(); apilar(anteriores, actual); actualizarHistorial(); }
  }

  return { nav, historial, alternarMenuMovil, cerrarMenuMovil, irSeccion, irProyecto, irTarea, irPestana, ir, abrirChat, abrirEnLienzo, alternarProyecto, cerrarProyecto, retroceder, avanzar };
}

export type Navegacion = ReturnType<typeof crearNavegacion>;
export type EstadoNavegacion = Navegacion['nav'];
export const navegacionPrincipal = crearNavegacion();
const foco = $state({ navegacion: navegacionPrincipal });
export function enfocarNavegacion(navegacion: Navegacion) { foco.navegacion = navegacion; }
const CLAVE_CONTEXTO = Symbol('navegacion-ventana');
export function contextoNavegacion(navegacion: Navegacion) { setContext(CLAVE_CONTEXTO, navegacion); }
export function usarNavegacion(): Navegacion { return getContext<Navegacion>(CLAVE_CONTEXTO) ?? navegacionGlobal; }
// El shell observa la ventana enfocada; cada vista conserva su objeto propio.
export const nav = new Proxy(navegacionPrincipal.nav, {
  get: (_, key) => Reflect.get(foco.navegacion.nav, key),
  set: (_, key, value) => Reflect.set(foco.navegacion.nav, key, value),
});
export const historial = new Proxy(navegacionPrincipal.historial, { get: (_, key) => Reflect.get(foco.navegacion.historial, key) });
let alActivar: ((origen: EstadoNavegacion) => void) | undefined;
export function alActivarNavegacion(accion: typeof alActivar) { alActivar = accion; }
let alIrTarea: ((proyecto: string, tarea: string, origen: EstadoNavegacion) => boolean) | undefined;
export function alNavegarTarea(accion: typeof alIrTarea) { alIrTarea = accion; }
export const alternarMenuMovil: Navegacion["alternarMenuMovil"] = (...args) => foco.navegacion.alternarMenuMovil(...args);
export const cerrarMenuMovil: Navegacion["cerrarMenuMovil"] = (...args) => foco.navegacion.cerrarMenuMovil(...args);
export const irSeccion: Navegacion["irSeccion"] = (...args) => foco.navegacion.irSeccion(...args);
export const irProyecto: Navegacion["irProyecto"] = (...args) => foco.navegacion.irProyecto(...args);
export const irTarea: Navegacion["irTarea"] = (...args) => foco.navegacion.irTarea(...args);
export const irPestana: Navegacion["irPestana"] = (...args) => foco.navegacion.irPestana(...args);
export const ir: Navegacion["ir"] = (...args) => foco.navegacion.ir(...args);
export const abrirChat: Navegacion["abrirChat"] = (...args) => foco.navegacion.abrirChat(...args);
export const abrirEnLienzo: Navegacion["abrirEnLienzo"] = (...args) => foco.navegacion.abrirEnLienzo(...args);
export const alternarProyecto: Navegacion["alternarProyecto"] = (...args) => foco.navegacion.alternarProyecto(...args);
export const cerrarProyecto: Navegacion["cerrarProyecto"] = (...args) => foco.navegacion.cerrarProyecto(...args);
export const retroceder: Navegacion["retroceder"] = (...args) => foco.navegacion.retroceder(...args);
export const avanzar: Navegacion["avanzar"] = (...args) => foco.navegacion.avanzar(...args);
const navegacionGlobal: Navegacion = { nav, historial, alternarMenuMovil, cerrarMenuMovil, irSeccion, irProyecto, irTarea, irPestana, ir, abrirChat, abrirEnLienzo, alternarProyecto, cerrarProyecto, retroceder, avanzar };

export function esNavegacionEnfocada(estado: EstadoNavegacion) { return estado === nav || foco.navegacion.nav === estado; }
