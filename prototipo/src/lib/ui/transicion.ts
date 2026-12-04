/** Abre el diálogo en la capa modal nativa y libera esa capa al desmontarlo. */
export function modalNativo(nodo: HTMLDialogElement) {
  nodo.showModal();
  return { destroy() { nodo.close(); } };
}

/** Mantiene details y summary nativos y permite cerrar sus menús con el teclado. */
export function plegable(nodo: HTMLDetailsElement, opciones?: { popover?: boolean }) {
  function cerrar() { nodo.open = false; }
  function enfocarResumen(evento: MouseEvent) {
    if (!nodo.open || evento.defaultPrevented || !(evento.target instanceof Element)) return;
    const resumen = nodo.querySelector('summary');
    if (evento.target.closest('summary') === resumen && !evento.target.closest('a,button,input,select,textarea')
      && nodo.contains(document.activeElement)) resumen?.focus();
  }
  function pulsarFuera(evento: PointerEvent) {
    if (nodo.open && !evento.composedPath().includes(nodo)) cerrar();
  }
  function perderFoco(evento: FocusEvent) {
    if (nodo.open && evento.relatedTarget instanceof Node && !nodo.contains(evento.relatedTarget)) cerrar();
  }
  function escapar(evento: KeyboardEvent) {
    if (evento.key !== 'Escape' || !nodo.open) return;
    evento.preventDefault();
    evento.stopPropagation();
    nodo.querySelector('summary')?.focus();
    cerrar();
  }
  nodo.addEventListener('click', enfocarResumen);
  if (opciones?.popover) {
    window.addEventListener('pointerdown', pulsarFuera, true);
    nodo.addEventListener('focusout', perderFoco);
    nodo.addEventListener('keydown', escapar);
  }
  return { destroy() {
    nodo.removeEventListener('click', enfocarResumen);
    if (opciones?.popover) {
      window.removeEventListener('pointerdown', pulsarFuera, true);
      nodo.removeEventListener('focusout', perderFoco);
      nodo.removeEventListener('keydown', escapar);
    }
  } };
}
