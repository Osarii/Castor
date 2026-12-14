import { puedeAnimar } from './curvas';
import { flip } from './flip';
import { cancelar, fotogramas, lectura, llevar, type Movimiento } from './motor';

type Estado = { abierto: boolean; animar: () => boolean; duracion?: number };

export function desplegarAcordeon(nodo: HTMLElement, { abierto }: Estado) {
  const contenido = nodo.firstElementChild?.firstElementChild as HTMLElement;
  const fila = nodo.parentElement!;
  const superficie = fila.querySelector<HTMLElement>(':scope > [data-superficie-acordeon]');
  const chevron = nodo.previousElementSibling?.querySelector<HTMLElement>('[data-chevron]');
  let movimiento: Movimiento | undefined;
  let filas: Movimiento | undefined;
  let giro: Movimiento | undefined;

  function aplicar() {
    nodo.toggleAttribute('data-abierto', abierto);
  }

  aplicar();
  if (chevron) chevron.style.transform = `rotate(${abierto ? 90 : 0}deg)`;

  return {
    update(siguiente: Estado) {
      if (abierto === siguiente.abierto) return;
      const suave = siguiente.animar() && puedeAnimar(nodo);
      const vecinas: HTMLElement[] = [];
      for (let vecina = fila.nextElementSibling; vecina instanceof HTMLElement; vecina = vecina.nextElementSibling) {
        vecinas.push(vecina);
      }
      if (superficie) vecinas.push(superficie);

      const origen = suave && (abierto || nodo.hasAttribute('data-saliendo'))
        ? lectura(contenido) : { transform: 'translateY(-8px)', opacity: 0 };
      movimiento?.matar();
      abierto = siguiente.abierto;
      nodo.toggleAttribute('data-saliendo', suave && !abierto);

      const dur = siguiente.duracion ?? (abierto ? .30 : .22);
      if (suave) {
        filas = flip(vecinas, aplicar, { dur, eje: superficie ? undefined : 'y', curva: 'resorte.suave' });
        const corrida = movimiento = fotogramas(contenido, [origen, abierto
          ? { transform: 'translateY(0)', opacity: 1 }
          : { transform: 'translateY(-6px)', opacity: 0 }], dur, 'power4.out');
        void corrida.terminado.then(() => {
          if (movimiento === corrida) nodo.removeAttribute('data-saliendo');
        });
      } else {
        filas?.matar();
        vecinas.forEach(cancelar);
        aplicar();
      }
      if (chevron) giro = llevar(chevron, { transform: `rotate(${abierto ? 90 : 0}deg)` }, suave ? .28 : 0, 'resorte.suave');
    },
    destroy() { movimiento?.matar(); filas?.matar(); giro?.matar(); },
  };
}
