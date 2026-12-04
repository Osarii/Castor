import { getContext, type Snippet } from 'svelte';

/** Marco de la ventana de escritorio: permite que una vista use su barra como barra de título. */
export type MarcoVentana = {
  readonly trabajo: boolean;
  arrastre: (nodo: HTMLElement) => { destroy(): void };
  controles: () => Snippet;
  unificar: () => () => void;
};

export function usarMarcoVentana() {
  const marco = getContext<MarcoVentana | undefined>('quimera:marco-ventana');
  return {
    /** true cuando la vista debe dibujar los controles de la ventana en su barra. */
    get activo() { return !!marco?.trabajo; },
    /** Acción: la barra arrastra la ventana y con doble clic la maximiza. */
    arrastrar: (nodo: HTMLElement) => marco?.arrastre(nodo),
    controles: () => marco?.controles(),
    /** Llamar dentro de $effect: oculta la cabecera del marco mientras la vista exista. */
    unificar: () => marco?.unificar(),
  };
}
