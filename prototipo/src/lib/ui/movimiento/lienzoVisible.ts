// Un lienzo conserva un solo cuadro pendiente y no avanza oculto.
import { porCuadro } from './cuadro';

export function lienzoVisible(elemento: Element, dibujar: () => boolean) {
  let visible = false;
  const cuadro = porCuadro(() => { if (dibujar()) pedir(); });
  function pedir() {
    if (visible && !document.hidden) cuadro.pedir();
  }
  function sincronizar() {
    if (visible && !document.hidden) pedir();
    else cuadro.cancelar();
  }
  const observador = new IntersectionObserver(([entrada]) => {
    visible = entrada.isIntersecting;
    sincronizar();
  });
  observador.observe(elemento);
  document.addEventListener('visibilitychange', sincronizar);
  return {
    pedir,
    destruir() {
      cuadro.cancelar();
      observador.disconnect();
      document.removeEventListener('visibilitychange', sincronizar);
    },
  };
}
