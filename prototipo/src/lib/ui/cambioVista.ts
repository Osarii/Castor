/** Cambia solo el nombre CSS: conserva el estado de la vista y no anima el montaje inicial. */
export function cambioVista(nodo: HTMLElement, vista: string | null) {
  let anterior = vista;
  let alterna = false;
  return {
    update(siguiente: string | null) {
      if (siguiente === anterior) return;
      anterior = siguiente;
      nodo.classList.remove('vista-a', 'vista-b');
      if (siguiente === null) return;
      alterna = !alterna;
      nodo.classList.add(alterna ? 'vista-a' : 'vista-b');
    },
  };
}
