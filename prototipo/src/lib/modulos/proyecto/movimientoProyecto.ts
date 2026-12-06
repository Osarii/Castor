import type { Seccion } from '$lib/estado/navegacion.svelte';
import { tick } from 'svelte';
import { medirNavegacion } from '$lib/ui/movimiento/medidorCuadros';

type Origen = { id: string; selector: string; lista?: boolean; seccion?: Seccion };
const proyectos = new WeakMap<object, Origen>();
const tareas = new WeakMap<object, Origen>();

export function abrirDesdeIcono(nav: object, id: string, _evento: MouseEvent | KeyboardEvent, selector = `[data-icono-proyecto="${CSS.escape(id)}"] .icono`, seccion?: Seccion) {
  medirNavegacion('Abrir proyecto');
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
  const contenido = (evento.currentTarget as HTMLElement).closest('main') ?? document.querySelector('main');
  if (!contenido) return origen.lista;
  const { selector } = origen;
  void tick().then(() => {
    const enfocarFila = () => {
      const destino = contenido.querySelector(selector);
      const boton = destino?.closest('button') ?? destino?.querySelector('button');
      if (!boton) return false;
      boton.focus();
      return true;
    };
    if (enfocarFila()) return;
    contenido.focus();
    const observador = new MutationObserver(() => { if (enfocarFila()) terminar(); });
    observador.observe(contenido, { childList: true, subtree: true });
    const plazo = setTimeout(terminar, 1500);
    function terminar() {
      clearTimeout(plazo);
      observador.disconnect();
      document.removeEventListener('pointerdown', terminar, true);
      document.removeEventListener('keydown', terminar, true);
    }
    document.addEventListener('pointerdown', terminar, true);
    document.addEventListener('keydown', terminar, true);
  });
  return origen.lista;
}

