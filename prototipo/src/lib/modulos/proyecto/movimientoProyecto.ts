import type { Seccion } from '$lib/estado/navegacion.svelte';
import { tick } from 'svelte';

type Origen = { id: string; selector: string; lista?: boolean; seccion?: Seccion };
const proyectos = new WeakMap<object, Origen>();
const tareas = new WeakMap<object, Origen>();

export function abrirDesdeIcono(nav: object, id: string, _evento: MouseEvent | KeyboardEvent, selector = `[data-icono-proyecto="${CSS.escape(id)}"] .icono`, seccion?: Seccion) {
  proyectos.delete(nav);
  proyectos.set(nav, { id, selector, seccion });
}

export function abrirDesdeFila(nav: object, id: string, _evento?: MouseEvent, lista = false, seccion?: Seccion) {
  tareas.delete(nav);
  tareas.set(nav, {
    id, lista, seccion,
    selector: `[data-origen-tarea="${CSS.escape(id)}"]`,
  });
}

export function tomarOrigenVista(nav: object, id: string, tarea: boolean) {
  const origen = (tarea ? tareas : proyectos).get(nav);
  if (!origen || origen.id !== id) return {};
  if (tarea) tareas.delete(nav);
  return { origen };
}

export function regresarAlOrigen(origen: Origen | undefined, evento: MouseEvent) {
  if (!origen) return;
  const contenido = (evento.currentTarget as HTMLElement).closest('main');
  void tick().then(() => {
    const destino = contenido?.querySelector(origen.selector) ?? document.querySelector(origen.selector);
    const boton = destino?.closest('button') ?? destino?.querySelector('button');
    (boton ?? contenido)?.focus();
  });
  return origen.lista;
}

