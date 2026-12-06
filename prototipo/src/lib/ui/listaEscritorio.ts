import { siguienteFila } from './listaEscritorioModelo';

export function navegarFilas(nodo: HTMLElement, selector = 'button[data-fila]', horizontal = false) {
  function tecla(e: KeyboardEvent) {
    if (e.defaultPrevented || e.metaKey || e.altKey || e.ctrlKey || e.shiftKey) return;
    if (!['Home', 'End', 'ArrowDown', 'ArrowUp', 'j', 'k'].includes(e.key)
      && !(horizontal && ['ArrowLeft', 'ArrowRight'].includes(e.key))) return;
    const filas = [...nodo.querySelectorAll<HTMLButtonElement>(selector)]
      .filter(fila => !fila.disabled && fila.getClientRects().length);
    const destino = siguienteFila(e.key, filas.indexOf(e.target as HTMLButtonElement), filas.length, horizontal);
    if (destino === null) return;
    e.preventDefault();
    filas[destino].focus();
  }
  nodo.addEventListener('keydown', tecla);
  return { destroy: () => nodo.removeEventListener('keydown', tecla) };
}

export function navegarPestanas(nodo: HTMLElement) {
  return navegarFilas(nodo, 'button[data-fila]', true);
}
