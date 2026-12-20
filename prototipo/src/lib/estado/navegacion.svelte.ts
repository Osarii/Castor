import { interfaz } from '$lib/shell/escritorio.svelte';
import { tareasVisibles } from './tareas.svelte';
import { resolverTareaFases, type TareaFases } from './fasesProyectoModelo';
import { firmaTarea } from './tareasModelo';
import { pestanaRecordada, seccionDeHoy, vistaDestino, type DestinoNavegacion, type VistaNavegacion } from '$lib/shell/navegacionModelo';
import { preferenciasNavegacion, recordarVista } from '$lib/shell/preferenciasNavegacion.svelte';
export type Seccion = DestinoNavegacion;
export type PestanaProyecto = 'resumen' | 'tablero' | 'chat' | 'fases' | 'diff' | 'lienzo' | 'diseno' | 'codigo';

export function crearNavegacion(inicial: Seccion = 'proyectos', leerTareas: () => readonly TareaFases[] = tareasVisibles) {
  const tareasFases = new Map<string, string>();
  const actividad = new Map<string, number>();
  const firmas = new Map<string, string>();
  function resolverFases() {
    const tareas = leerTareas();
    for (const t of tareas) {
      const firma = firmaTarea(t.objetivo);
      if (firmas.has(t.id) && firmas.get(t.id) !== firma) actividad.set(t.id, Date.now());
      firmas.set(t.id, firma);
    }
    if (nav.pestana !== 'fases' || !nav.proyecto) return;
    if (nav.tarea && !tareas.some(t => t.proyecto.id === nav.proyecto)) {
      tareasFases.set(nav.proyecto, nav.tarea);
      return;
    }
    nav.tarea = resolverTareaFases(tareas, nav.proyecto, nav.tarea ?? tareasFases.get(nav.proyecto), actividad);
    if (nav.tarea) tareasFases.set(nav.proyecto, nav.tarea);
  }
  const nav = $state({
    seccion: vistaDestino(inicial) as VistaNavegacion | 'proyectos',
    proyecto: null as string | null,
    automatizaciones: null as { proyecto: string; filtrar: boolean } | null,
    tarea: null as string | null,
    fase: null as string | null,
    modoCodigo: 'archivos' as 'archivos' | 'cambios',
    faseCodigo: null as string | null,
    pestana: 'lienzo' as PestanaProyecto,
    menuMovil: false,
    solicitudHoy: 0,
    recorrido: null as string | null,
    urlDiseno: null as string | null,
  });
  type Destino = Pick<typeof nav, 'seccion' | 'proyecto' | 'tarea' | 'pestana' | 'modoCodigo' | 'faseCodigo' | 'automatizaciones'>;
  const MAX_HISTORIAL = 100;
  const anteriores: Destino[] = [];
  const siguientes: Destino[] = [];
  const historial = $state({ atras: false, adelante: false });
  function destino(): Destino { const { seccion, proyecto, tarea, pestana, modoCodigo, faseCodigo, automatizaciones } = nav; return { seccion, proyecto, tarea, pestana, modoCodigo, faseCodigo, automatizaciones }; }
  function apilar(pila: Destino[], valor: Destino) {
    pila.push(valor);
    if (pila.length > MAX_HISTORIAL) pila.splice(0, pila.length - MAX_HISTORIAL);
  }
  function actualizarHistorial() { historial.atras = anteriores.length > 0; historial.adelante = siguientes.length > 0; }
  function registrar() { apilar(anteriores, destino()); siguientes.length = 0; actualizarHistorial(); }
  function restaurar(d: Destino) {
    if (!d.proyecto) recordarVista(vistaDestino(d.seccion), nav.seccion);
    nav.fase = null;
    nav.recorrido = null;
    nav.urlDiseno = null;
    Object.assign(nav, d);
    resolverFases();
    if (!d.proyecto && seccionDeHoy(d.seccion)) nav.solicitudHoy++;
    nav.menuMovil = false;
    return true;
  }

  function alternarMenuMovil() { nav.menuMovil = !nav.menuMovil; }
  function cerrarMenuMovil() { nav.menuMovil = false; }

  function irSeccion(destino: Seccion, filtroAutomatizaciones?: string) {
    const seccion = vistaDestino(destino);
    recordarVista(seccion, nav.seccion);
    if (seccionDeHoy(seccion)) nav.solicitudHoy++;
    if (nav.seccion === seccion && !nav.proyecto && !filtroAutomatizaciones) { nav.menuMovil = false; return; }
    registrar();
    const proyectoAbierto = filtroAutomatizaciones ?? nav.proyecto;
    nav.automatizaciones = seccion === 'automatizaciones' && proyectoAbierto
      ? { proyecto: proyectoAbierto, filtrar: !!filtroAutomatizaciones } : null;
    nav.seccion = seccion;
    nav.proyecto = null;
    nav.tarea = null;
    nav.fase = null;
    nav.recorrido = null;
    nav.urlDiseno = null;
    nav.menuMovil = false;
  }

  function aplicarPestana(pestana: PestanaProyecto, fase: string | null = null) {
    if (pestana === 'diff' || pestana === 'codigo') {
      nav.modoCodigo = pestana === 'diff' ? 'cambios' : 'archivos';
      nav.faseCodigo = fase;
    }
    nav.pestana = pestana === 'diff' ? 'codigo' : pestana;
    resolverFases();
  }

  function irProyecto(id: string, pestana: PestanaProyecto = 'lienzo') {
    registrar();
    nav.fase = null;
    nav.seccion = 'proyectos';
    nav.proyecto = id;
    nav.tarea = null;
    nav.recorrido = null;
    aplicarPestana(pestana);
    nav.menuMovil = false;
  }

  function irRecorrido(proyecto: string) {
    irProyecto(proyecto);
    nav.recorrido = proyecto;
  }

  function irDiseno(proyecto: string, url?: string) {
    if (nav.proyecto === proyecto && !nav.tarea) irPestana('diseno');
    else irProyecto(proyecto, 'diseno');
    nav.urlDiseno = url?.trim() || null;
  }

  function irTarea(proyectoId: string, tareaId: string, pestana?: PestanaProyecto) {
    registrar();
    nav.fase = null;
    nav.seccion = 'proyectos';
    nav.proyecto = proyectoId;
    nav.tarea = tareaId;
    aplicarPestana(pestana ?? 'chat');
    nav.menuMovil = false;
    nav.recorrido = null;
  }

  function irPestana(pestana: PestanaProyecto) {
    if (nav.proyecto) {
      registrar();
      aplicarPestana(pestana, nav.fase ?? (nav.pestana === 'fases' ? interfaz.fase || null : null));
      nav.fase = null;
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

  return { nav, historial, resolverFases, alternarMenuMovil, cerrarMenuMovil, irSeccion, irProyecto, irRecorrido, irDiseno, irTarea, irPestana, abrirChat, retroceder, avanzar };
}

const ultimaVista = preferenciasNavegacion.ultimaVista ?? pestanaRecordada('hoy', preferenciasNavegacion.pestanas);
export const navegacionPrincipal = crearNavegacion(ultimaVista === 'concentracion' ? 'hoy' : ultimaVista);
export const usarNavegacion = () => navegacionPrincipal;
export const {
  nav, historial, alternarMenuMovil, cerrarMenuMovil, irSeccion, irProyecto, irDiseno, irTarea,
  irPestana, abrirChat, retroceder, avanzar,
} = navegacionPrincipal;
