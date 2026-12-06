import { pestanaRecordada, seccionDeHoy, vistaDestino, type DestinoNavegacion, type VistaNavegacion } from '$lib/shell/navegacionModelo';
import { preferenciasNavegacion, recordarVista } from '$lib/shell/preferenciasNavegacion.svelte';
export type Seccion = DestinoNavegacion;
export type PestanaProyecto = 'resumen' | 'chat' | 'fases' | 'diff' | 'lienzo' | 'diseno' | 'codigo';

export function crearNavegacion(inicial: Seccion = 'proyectos') {
  const nav = $state({
    seccion: vistaDestino(inicial) as VistaNavegacion | 'proyectos',
    proyecto: null as string | null,
    tarea: null as string | null,
    fase: null as string | null,
    pestana: 'lienzo' as PestanaProyecto,
    menuMovil: false,
    solicitudHoy: 0,
  });
  type Destino = Pick<typeof nav, 'seccion' | 'proyecto' | 'tarea' | 'pestana'>;
  const MAX_HISTORIAL = 100;
  const anteriores: Destino[] = [];
  const siguientes: Destino[] = [];
  const historial = $state({ atras: false, adelante: false });
  function destino(): Destino { const { seccion, proyecto, tarea, pestana } = nav; return { seccion, proyecto, tarea, pestana }; }
  function apilar(pila: Destino[], valor: Destino) {
    pila.push(valor);
    if (pila.length > MAX_HISTORIAL) pila.splice(0, pila.length - MAX_HISTORIAL);
  }
  function actualizarHistorial() { historial.atras = anteriores.length > 0; historial.adelante = siguientes.length > 0; }
  function registrar() { apilar(anteriores, destino()); siguientes.length = 0; actualizarHistorial(); }
  function restaurar(d: Destino) {
    if (!d.proyecto) recordarVista(vistaDestino(d.seccion), nav.seccion);
    nav.fase = null;
    Object.assign(nav, d);
    if (!d.proyecto && seccionDeHoy(d.seccion)) nav.solicitudHoy++;
    nav.menuMovil = false;
    return true;
  }

  function alternarMenuMovil() { nav.menuMovil = !nav.menuMovil; }
  function cerrarMenuMovil() { nav.menuMovil = false; }

  function irSeccion(destino: Seccion) {
    const seccion = vistaDestino(destino);
    recordarVista(seccion, nav.seccion);
    if (seccionDeHoy(seccion)) nav.solicitudHoy++;
    if (nav.seccion === seccion && !nav.proyecto) { nav.menuMovil = false; return; }
    registrar();
    nav.seccion = seccion;
    nav.proyecto = null;
    nav.tarea = null;
    nav.fase = null;
    nav.menuMovil = false;
  }

  function irProyecto(id: string, pestana: PestanaProyecto = 'lienzo') {
    registrar();
    nav.fase = null;
    nav.seccion = 'proyectos';
    nav.proyecto = id;
    nav.tarea = null;
    nav.pestana = pestana;
    nav.menuMovil = false;
  }

  function irTarea(proyectoId: string, tareaId: string, pestana?: PestanaProyecto) {
    registrar();
    nav.fase = null;
    nav.seccion = 'proyectos';
    nav.proyecto = proyectoId;
    nav.pestana = pestana ?? 'chat';
    nav.menuMovil = false;
    nav.tarea = tareaId;
  }

  function irPestana(pestana: PestanaProyecto) {
    if (nav.proyecto) {
      registrar();
      nav.fase = null;
      nav.pestana = pestana;
    }
  }

  function abrirChat() { if (nav.proyecto) nav.tarea ? irTarea(nav.proyecto, nav.tarea, 'chat') : irProyecto(nav.proyecto, 'chat'); }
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

  return { nav, historial, alternarMenuMovil, cerrarMenuMovil, irSeccion, irProyecto, irTarea, irPestana, abrirChat, retroceder, avanzar };
}

export const navegacionPrincipal = crearNavegacion(preferenciasNavegacion.ultimaVista ?? pestanaRecordada('hoy', preferenciasNavegacion.pestanas));
export const usarNavegacion = () => navegacionPrincipal;
export const {
  nav, historial, alternarMenuMovil, cerrarMenuMovil, irSeccion, irProyecto, irTarea,
  irPestana, abrirChat, retroceder, avanzar,
} = navegacionPrincipal;
