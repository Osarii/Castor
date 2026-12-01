import { tick } from 'svelte';

/** Deja pintar el marco antes de montar contenido; cancelar también evita montar ventanas ya cerradas. */
export function despuesDePintar(montar: () => void): () => void {
  let cuadro = requestAnimationFrame(() => { cuadro = requestAnimationFrame(montar); });
  return () => cancelAnimationFrame(cuadro);
}
/** Espera también la cancelación; una inversión invalida el finalizador anterior. */
export function esperarSalida(capa: HTMLElement, terminar: () => void) {
  let vigente = true;
  void tick().then(async () => {
    if (!vigente) return;
    await Promise.allSettled(capa.getAnimations().map(a => a.finished));
    if (vigente) terminar();
  });
  return () => { vigente = false; };
}

/** La superficie nativa permanece cubierta solo mientras una capa HTML está saliendo. */
export function cubrirSalida(nodo: HTMLElement, visible = true) {
  let cancelar = () => {};
  const limpiar = () => { cancelar(); delete nodo.dataset.superpuesta; };
  const iniciar = () => { nodo.dataset.superpuesta = ''; };
  function update(abierta: boolean) {
    limpiar();
    if (!abierta) { iniciar(); cancelar = esperarSalida(nodo, limpiar); }
  }
  nodo.addEventListener('outrostart', iniciar);
  nodo.addEventListener('outroend', limpiar);
  nodo.addEventListener('introstart', limpiar);
  update(visible);
  return { update, destroy() { limpiar(); nodo.removeEventListener('outrostart', iniciar); nodo.removeEventListener('outroend', limpiar); nodo.removeEventListener('introstart', limpiar); } };
}
