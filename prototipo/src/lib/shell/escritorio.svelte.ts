import type { NombreIcono } from '$lib/iconos';

export const aplicaciones = [
  { id: 'navegador', nombre: 'Navegador', icono: 'buscar' },
  { id: 'ajustes', nombre: 'Configuración', icono: 'ajustar' },
  { id: 'reuniones', nombre: 'Reuniones', icono: 'video' },
  { id: 'reportes', nombre: 'Reportes', icono: 'chat' },
  { id: 'biblioteca', nombre: 'Biblioteca', icono: 'libro' },
  { id: 'trabajos', nombre: 'Trabajos y teléfono', icono: 'celular' },
  { id: 'concentracion', nombre: 'Concentración', icono: 'reloj' },
  { id: 'actividad', nombre: 'Actividad', icono: 'campana' },
  { id: 'consumo', nombre: 'Consumo', icono: 'onda' },
  { id: 'notas', nombre: 'Notas rápidas', icono: 'libro' },
] as const satisfies readonly { id: string; nombre: string; icono: NombreIcono }[];
export type Aplicacion = (typeof aplicaciones)[number]['id'];
export const escritorio = $state({
  paneles: [] as { id: Aplicacion; minimizada: boolean }[],
  principalMinimizada: false,
  activa: 'principal' as string,
  orden: ['principal'],
  organizar: 0,
});
export function enfocarVentana(id: string) {
  escritorio.activa = id;
  escritorio.orden = [...escritorio.orden.filter(v => v !== id), id];
}
export function mostrarPrincipal() {
  escritorio.principalMinimizada = false;
  enfocarVentana('principal');
}
export function abrirPanel(id: Aplicacion) {
  const panel = escritorio.paneles.find(p => p.id === id);
  if (panel) panel.minimizada = false;
  else escritorio.paneles.push({ id, minimizada: false });
  enfocarVentana(id);
}
export function cerrarPanel(id: Aplicacion) {
  escritorio.paneles = escritorio.paneles.filter(p => p.id !== id);
  escritorio.orden = escritorio.orden.filter(v => v !== id);
  if (escritorio.activa === id) enfocarVisible();
}
export function minimizarVentana(id: string) {
  if (id === 'principal') escritorio.principalMinimizada = true;
  else { const p = escritorio.paneles.find(p => p.id === id); if (p) p.minimizada = true; }
  if (escritorio.activa === id) enfocarVisible();
}
function enfocarVisible() {
  const visible = [...escritorio.orden].reverse().find(id => id === 'principal' ? !escritorio.principalMinimizada : escritorio.paneles.some(p => p.id === id && !p.minimizada));
  escritorio.activa = visible ?? '';
}

const CLAVE_FASES = 'quimera-fases-ocultas';
function leerFasesOcultas() { try { return localStorage.getItem(CLAVE_FASES) === '1'; } catch { return false; } }
export const panelFases = $state({ oculto: leerFasesOcultas() });
export function alternarPanelFases(oculto: boolean) {
  panelFases.oculto = oculto;
  try { localStorage.setItem(CLAVE_FASES, oculto ? '1' : '0'); } catch { /* Sin almacenamiento solo vale para esta sesión. */ }
}
