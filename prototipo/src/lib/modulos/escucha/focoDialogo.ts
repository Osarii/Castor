export function focoDialogo(nodo: HTMLElement, cerrar: () => void) {
  const origen = document.activeElement as HTMLElement | null;
  let devuelto = false;
  function devolverFoco() {
    if (devuelto) return;
    devuelto = true;
    if (origen?.isConnected) origen.focus();
  }
  const controles = () => [...nodo.querySelectorAll<HTMLElement>('button:not(:disabled), input:not(:disabled):not([hidden]), select:not(:disabled), textarea:not(:disabled), a[href]')];
  queueMicrotask(() => controles()[0]?.focus());
  function teclado(e: KeyboardEvent) {
    if (e.key === 'Escape') { e.preventDefault(); cerrar(); return; }
    if (e.key !== 'Tab') return;
    const elementos = controles(), primero = elementos[0], ultimo = elementos.at(-1);
    if (!primero) { e.preventDefault(); nodo.focus(); }
    else if (e.shiftKey && (document.activeElement === primero || document.activeElement === nodo)) { e.preventDefault(); ultimo?.focus(); }
    else if (!e.shiftKey && document.activeElement === ultimo) { e.preventDefault(); primero.focus(); }
  }
  nodo.addEventListener('keydown', teclado);
  // Devolver al iniciar la salida evita robar un clic posterior al terminar la animación.
  nodo.addEventListener('outrostart', devolverFoco);
  return { destroy() { nodo.removeEventListener('keydown', teclado); nodo.removeEventListener('outrostart', devolverFoco); devolverFoco(); } };
}
