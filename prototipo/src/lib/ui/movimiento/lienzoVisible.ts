// Un lienzo conserva un solo cuadro pendiente y no avanza oculto.
import { porCuadro } from './cuadro';

export function lienzoVisible(elemento: Element, dibujar: (ahora: number) => boolean, soloConFoco = false) {
  let visible = false;
  const activo = () => visible && !document.hidden &&
    (!soloConFoco || (document.hasFocus() && !document.documentElement.hasAttribute('data-ventana-inactiva')));
  const cuadro = porCuadro(ahora => { if (activo() && dibujar(ahora)) pedir(); });
  function pedir() {
    if (activo()) cuadro.pedir();
  }
  function sincronizar() {
    if (activo()) pedir();
    else cuadro.cancelar();
  }
  const observador = new IntersectionObserver(([entrada]) => {
    visible = entrada.isIntersecting;
    sincronizar();
  });
  observador.observe(elemento);
  document.addEventListener('visibilitychange', sincronizar);
  const foco = soloConFoco ? new MutationObserver(sincronizar) : undefined;
  if (foco) {
    foco.observe(document.documentElement, { attributes: true, attributeFilter: ['data-ventana-inactiva'] });
    window.addEventListener('focus', sincronizar);
    window.addEventListener('blur', sincronizar);
  }
  return {
    pedir,
    destruir() {
      cuadro.cancelar();
      observador.disconnect();
      document.removeEventListener('visibilitychange', sincronizar);
      if (foco) {
        foco.disconnect();
        window.removeEventListener('focus', sincronizar);
        window.removeEventListener('blur', sincronizar);
      }
    },
  };
}
