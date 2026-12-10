/** El botón nativo activa la tarjeta. El texto copiable queda encima de su área estirada. */
export function activarDesdeTexto(nodo: HTMLElement) {
  function click(evento: MouseEvent) {
    const destino = evento.target instanceof Element ? evento.target : null;
    const texto = destino?.closest('.seleccionable');
    if (!texto || destino?.closest('button, a, input, select, textarea, [contenteditable]')) return;
    const seleccion = nodo.ownerDocument.getSelection();
    if (seleccion && !seleccion.isCollapsed && seleccion.containsNode(texto, true)) return;
    nodo.querySelector<HTMLButtonElement>('.abrir-tarjeta:not(:disabled)')?.click();
  }
  nodo.addEventListener('click', click);
  return { destroy: () => nodo.removeEventListener('click', click) };
}
