import { irSeccion, irTarea, nav } from '$lib/estado/navegacion.svelte';
import { terminalesUI, solicitar } from '$lib/modulos/terminal/estado.svelte';
import type { IdTerminal, SolicitudTerminal } from '$lib/modulos/terminal/modelo';

export function abrirTerminal(datos?: Omit<SolicitudTerminal, 'clave'>) {
  const id = solicitar(datos);
  irSeccion('terminal');
  terminalesUI.activa = id;
  return id;
}

export function seleccionarTerminal(id: IdTerminal) {
  terminalesUI.activa = id;
}

export function cerrarTerminal(id: string) {
  terminalesUI.solicitudes = terminalesUI.solicitudes.filter(s => s.clave !== id);
  if (terminalesUI.activa === id) terminalesUI.activa = terminalesUI.solicitudes.at(-1)?.clave;
}

export function abrirTareaTablero(proyecto: string, tarea: string, fase: string | null = null) {
  irTarea(proyecto, tarea, 'fases');
  nav.fase = fase;
}
