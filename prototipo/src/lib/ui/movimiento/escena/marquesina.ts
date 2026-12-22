import { ms } from '../curvas';
import { bucleLineal } from '../motor';
import { velocidadScroll } from './scroll';

/**
 * Banda de texto sin fin. El primer hijo es el grupo que se repite; las copias quedan fuera de la lectura.
 * Con `reaccionar`, acelera con el scroll y toma su dirección.
 */
export function marquesina(el: HTMLElement, { segundos = 18, reaccionar = true }: { segundos?: number; reaccionar?: boolean } = {}) {
  const grupo = el.firstElementChild as HTMLElement | null;
  if (!grupo) return { destroy() {} };
  el.style.display = 'flex';
  el.style.overflow = 'clip';
  grupo.style.flexShrink = '0';
  const copias = Math.max(1, Math.ceil(el.clientWidth / Math.max(1, grupo.offsetWidth)));
  const clones = Array.from({ length: copias }, () => {
    const copia = grupo.cloneNode(true) as HTMLElement;
    copia.setAttribute('aria-hidden', 'true');
    copia.inert = true;
    return copia;
  });
  el.append(...clones);
  const ciclos = [grupo, ...clones].flatMap(nodo => bucleLineal(nodo, [
    { offset: 0, transform: 'translate3d(0, 0, 0)' }, { offset: 1, transform: 'translate3d(-100%, 0, 0)' },
  ], segundos) ?? []);
  // Con mucho recorrido por detrás, el ciclo puede ir hacia atrás sin llegar a su inicio.
  for (const ciclo of ciclos) ciclo.currentTime = ms(segundos) * 10_000;
  const vista = new IntersectionObserver(([e]) => ciclos.forEach(c => e.isIntersecting ? c.play() : c.pause()));
  if (ciclos.length) vista.observe(el);
  let ritmo = 1, sentido = 1;
  const medidor = reaccionar && ciclos.length ? velocidadScroll(el, v => {
    if (Math.abs(v) > 40) sentido = Math.sign(v);
    const nuevo = sentido * (1 + Math.min(4, Math.abs(v) / 600));
    // Cambios menores no se notan y cada uno obliga a coordinarse con el compositor.
    if (Math.abs(nuevo - ritmo) < .06 && v) return;
    ritmo = nuevo;
    for (const ciclo of ciclos) ciclo.updatePlaybackRate(ritmo);
  }) : undefined;
  return { destroy() {
    medidor?.destroy(); vista.disconnect();
    ciclos.forEach(c => c.cancel()); clones.forEach(c => c.remove());
  } };
}
