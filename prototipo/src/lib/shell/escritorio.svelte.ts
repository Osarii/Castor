import { tick } from 'svelte';
import { crearNavegacion, navegacionPrincipal, enfocarNavegacion, alNavegarTarea, alActivarNavegacion, type Navegacion, type PestanaProyecto } from '$lib/estado/navegacion.svelte';
import { leerTrabajo, MAX_TRABAJO, olvidarVentana } from './ventanasModelo';
import type { NombreIcono } from '$lib/iconos';
import { despuesDePintar } from './movimiento';
import { panelesHerramientas, panelesCuotas } from '$lib/modulos/registro';
import { terminalesUI, solicitar } from '$lib/modulos/terminal/estado.svelte';
import { esTerminal, type IdTerminal, type SolicitudTerminal } from '$lib/modulos/terminal/modelo';

export const aplicaciones = [
  ...panelesHerramientas,
  ...panelesCuotas,
  { id: 'tablero', nombre: 'Tablero', icono: 'panel' },
  { id: 'navegador', nombre: 'Navegador', icono: 'globo' },
  { id: 'ajustes', nombre: 'Ajustes', icono: 'ajustes' },
  { id: 'reuniones', nombre: 'Reuniones', icono: 'video' },
  { id: 'reportes', nombre: 'Reportes', icono: 'chat' },
  { id: 'biblioteca', nombre: 'Biblioteca', icono: 'libro' },
  { id: 'trabajos', nombre: 'Trabajos y teléfono', icono: 'celular' },
  { id: 'concentracion', nombre: 'Concentración', icono: 'reloj' },
  { id: 'actividad', nombre: 'Actividad', icono: 'campana' },
  { id: 'consumo', nombre: 'Consumo', icono: 'onda' },
] as const satisfies readonly { id: string; nombre: string; icono: NombreIcono }[];
export type Aplicacion = (typeof aplicaciones)[number]['id'];
export type IdPanel = Aplicacion | IdTerminal;
export const escritorio = $state({
  trabajos: [{ id:'principal', navegacion:navegacionPrincipal, minimizada:false }] as { id:string; navegacion:Navegacion; minimizada:boolean }[],
  aviso: '',
  paneles: [] as { id: IdPanel; minimizada: boolean }[],
  principalMinimizada: false,
  activa: 'principal' as string,
  orden: ['principal'],
  organizar: 0,
  salidas: [] as string[],
  distribucion: { revision: -1, ids: [] as string[] },
});
export function ventanasVisibles() {
  return [...escritorio.trabajos, ...escritorio.paneles].filter(v => !v.minimizada).map(v => v.id);
}
/** Una publicación por gesto, después de pintar la entrada o completar todas las salidas. */
export function programarOrganizacion(): () => void {
  const revision = escritorio.organizar;
  if (escritorio.salidas.length) return () => {};
  return despuesDePintar(() => {
    if (revision !== escritorio.organizar || escritorio.salidas.length) return;
    escritorio.distribucion = { revision, ids: ventanasVisibles() };
  });
}
export function terminarSalida(id: string) {
  if (escritorio.salidas.includes(id)) escritorio.salidas = escritorio.salidas.filter(v => v !== id);
}
export function enfocarVentana(id: string) {
  if (escritorio.activa === id) return;
  const trabajo = escritorio.trabajos.find(v => v.id === id);
  if (trabajo) enfocarNavegacion(trabajo.navegacion);
  escritorio.activa = id;
  escritorio.orden = [...escritorio.orden.filter(v => v !== id), id];
}
export function enfocarVentanaActiva(respaldo?: string) {
  void tick().then(() =>
    (document.querySelector<HTMLElement>('.ventana-escritorio.activa .ventana-arrastre')
      ?? (respaldo ? document.querySelector<HTMLElement>(respaldo) : null))?.focus()
  );
}
export function mostrarPrincipal() {
  mostrarVentana('principal');
}
export function abrirPanel(id: Aplicacion) {
  if (id === 'terminal') {
    try { abrirTerminal(); } catch (e) { escritorio.aviso = String(e); }
    return;
  }
  registrarPanel(id);
}
export function abrirTerminal(datos?: Omit<SolicitudTerminal, 'clave'>) {
  const id = solicitar(datos);
  registrarPanel(id);
  escritorio.aviso = '';
  return id;
}
export function datosPanel(id: string) {
  const app = aplicaciones.find(a => a.id === (esTerminal(id) ? 'terminal' : id)) ?? { id, nombre: id, icono: 'panel' as NombreIcono };
  const terminal = terminalesUI.solicitudes.find(s => s.clave === id);
  return { ...app, nombre: terminal?.titulo ?? app.nombre, estado: terminal?.estado };
}
function registrarPanel(id: IdPanel) {
  const panel = escritorio.paneles.find(p => p.id === id);
  if (!panel || panel.minimizada) escritorio.organizar++;
  terminarSalida(id);
  if (panel) panel.minimizada = false;
  else escritorio.paneles.push({ id, minimizada: false });
  enfocarVentana(id);
}
export function cerrarPanel(id: IdPanel) {
  if (!escritorio.paneles.some(p => p.id === id)) return;
  terminarSalida(id);
  escritorio.paneles = escritorio.paneles.filter(p => p.id !== id);
  if (esTerminal(id)) {
    terminalesUI.solicitudes = terminalesUI.solicitudes.filter(s => s.clave !== id);
    olvidarVentana(id);
  }
  escritorio.organizar++;
  escritorio.orden = escritorio.orden.filter(v => v !== id);
  if (escritorio.activa === id) enfocarVisible();
}
export function minimizarVentana(id: string) {
  const trabajo = escritorio.trabajos.find(v => v.id === id);
  const ventana = trabajo ?? escritorio.paneles.find(p => p.id === id);
  if (!ventana || ventana.minimizada) return;
  escritorio.salidas.push(id);
  escritorio.organizar++;
  if (trabajo) { trabajo.minimizada = true; if (id === 'principal') escritorio.principalMinimizada = true; }
  else { const p = escritorio.paneles.find(p => p.id === id); if (p) p.minimizada = true; }
  if (escritorio.activa === id) enfocarVisible();
}
function enfocarVisible() {
  const visible = [...escritorio.orden].reverse().find(id => id === 'principal' ? !escritorio.principalMinimizada : [...escritorio.trabajos, ...escritorio.paneles].some(p => p.id === id && !p.minimizada));
  if (visible) enfocarVentana(visible); else { escritorio.activa = ''; enfocarNavegacion(navegacionPrincipal); }
}

export function mostrarVentana(id: string) {
  const v = escritorio.trabajos.find(v => v.id === id);
  if (v) { if (v.minimizada) escritorio.organizar++; terminarSalida(id); v.minimizada = false; if (id === 'principal') escritorio.principalMinimizada = false; enfocarVentana(id); }
  else if (escritorio.paneles.some(p => p.id === id)) registrarPanel(id as IdPanel);
  else abrirPanel(id as Aplicacion);
}
export function cerrarTrabajo(id: string) {
  if (id === 'principal' || !escritorio.trabajos.some(v => v.id === id)) return;
  terminarSalida(id);
  olvidarVentana(id);
  escritorio.trabajos = escritorio.trabajos.filter(v => v.id !== id);
  escritorio.organizar++;
  escritorio.orden = escritorio.orden.filter(v => v !== id);
  if (escritorio.activa === id) enfocarVisible();
  escritorio.aviso = '';
}
export function abrirTrabajo(proyecto: string, tarea: string) {
  const abierta = escritorio.trabajos.find(v => v.navegacion.nav.proyecto === proyecto && v.navegacion.nav.tarea === tarea);
  if (abierta) { mostrarVentana(abierta.id); return; }
  const ventana = abrirVentanaVacia();
  ventana?.navegacion.irTarea(proyecto, tarea);
}
export function abrirVentanaVacia() {
  if (escritorio.trabajos.length >= MAX_TRABAJO) { escritorio.aviso = 'Puedes tener hasta 4 ventanas de trabajo. Cierra una para abrir otra.'; return; }
  const navegacion = crearNavegacion();
  const id = `trabajo-${crypto.randomUUID()}`;
  const ventana = { id, navegacion, minimizada:false };
  escritorio.trabajos.push(ventana);
  escritorio.organizar++;
  escritorio.aviso = '';
  enfocarVentana(id);
  return ventana;
}
export function abrirTareaTablero(proyecto: string, tarea: string, fase: string | null = null) {
  const ventana = escritorio.trabajos.find(v => v.navegacion.nav.proyecto === proyecto && v.navegacion.nav.tarea === tarea) ?? escritorio.trabajos[0];
  mostrarVentana(ventana.id);
  ventana.navegacion.irTarea(proyecto, tarea, 'fases');
  ventana.navegacion.nav.fase = fase;
}
export function restaurarTrabajo() {
  if (escritorio.trabajos.length > 1) return;
  for (const v of leerTrabajo()) {
    const navegacion = v.id === 'principal' ? navegacionPrincipal : crearNavegacion();
    if (v.proyecto) {
      if (v.tarea) navegacion.irTarea(v.proyecto, v.tarea, v.pestana as PestanaProyecto);
      else navegacion.irProyecto(v.proyecto, v.pestana as PestanaProyecto);
    }
    if (v.id === 'principal') { escritorio.trabajos[0].minimizada = v.minimizada; escritorio.principalMinimizada = v.minimizada; }
    else if (escritorio.trabajos.length < MAX_TRABAJO) { escritorio.trabajos.push({ id:v.id, navegacion, minimizada:v.minimizada }); escritorio.orden.push(v.id); }
  }
  enfocarVisible();
}
alNavegarTarea((proyecto, tarea, origen, pestana) => {
  const abierta = escritorio.trabajos.find(v => v.navegacion.nav.proyecto === proyecto && v.navegacion.nav.tarea === tarea);
  const fuente = escritorio.trabajos.find(v => v.navegacion.nav === origen);
  if (abierta) {
    mostrarVentana(abierta.id);
    if (abierta === fuente) return false;
    if (pestana && abierta.navegacion.nav.pestana !== pestana) abierta.navegacion.irPestana(pestana);
    return true;
  }
  if (fuente) mostrarVentana(fuente.id);
  return false;
});

alActivarNavegacion(origen => {
  const ventana = escritorio.trabajos.find(v => v.navegacion.nav === origen);
  if (ventana) mostrarVentana(ventana.id);
});
