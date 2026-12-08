import { tick, untrack } from 'svelte';
import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
import { cambiosVigentes, duracionVista, entradaCola, retrasoFila } from './cambioVistaModelo';
import { desde, fotogramas, grupo, type Movimiento } from './motor';
import { puedeAnimar } from './curvas';

function copiaVisual(nodo: HTMLElement, fondo: string) {
  // shortcut: en vistas extensas o con medios en vivo, conserva solo la entrada para limitar el trabajo de navegación.
  const originales: Element[] = [nodo];
  const recorrido = nodo.ownerDocument.createTreeWalker(nodo, NodeFilter.SHOW_ELEMENT);
  for (let hijo = recorrido.nextNode() as Element | null; hijo; hijo = recorrido.nextNode() as Element | null) {
    if (originales.length > 350 || hijo.matches('iframe,video,dialog[open],[aria-modal="true"]')) return;
    originales.push(hijo);
  }
  const caja = nodo.getBoundingClientRect();
  if (!caja.width || !caja.height) return;
  const copia = nodo.cloneNode(true) as HTMLElement;
  const elementos = [copia, ...copia.querySelectorAll('*')];
  const desplazadas = originales.flatMap((el, i) => {
    const { scrollTop, scrollLeft } = el;
    return scrollTop || scrollLeft ? [{ i, scrollTop, scrollLeft }] : [];
  });
  for (const el of elementos) el.removeAttribute('id');
  copia.inert = true;
  copia.setAttribute('aria-hidden', 'true');
  Object.assign(copia.style, {
    position: 'fixed', inset: 'auto', left: `${caja.left}px`, top: `${caja.top}px`,
    width: `${caja.width}px`, height: `${caja.height}px`, margin: '0', zIndex: '8',
    pointerEvents: 'none', background: fondo, overflow: 'hidden', contain: 'strict',
  });
  for (const [i, el] of originales.entries()) {
    if (el instanceof HTMLCanvasElement && el.width && el.height) {
      (elementos[i] as HTMLCanvasElement).getContext('2d')?.drawImage(el, 0, 0);
    }
  }
  nodo.ownerDocument.body.append(copia);
  for (const { i, scrollTop, scrollLeft } of desplazadas) elementos[i].scrollTo(scrollLeft, scrollTop);
  return copia;
}

let medirCambio: typeof import('./medidorCuadros').medirCambioVista | undefined;
function prepararMedidor() {
  if (import.meta.env?.DEV) void import('./medidorCuadros').then(m => {
    if (m.habilitado) medirCambio = m.medirCambioVista;
  });
}

export function usarCambioVista(
  elemento: () => HTMLElement | undefined, clave: () => unknown, nombre: string,
  { desplazar = true, activa = () => true, fondo = 'var(--centro)' }: {
    desplazar?: boolean; activa?: () => boolean; fondo?: string;
  } = {},
) {
  const cambios = cambiosVigentes();
  let anterior: unknown;
  let iniciada = false;
  $effect.pre(() => {
    const siguiente = clave();
    const visible = activa();
    if (!visible) { iniciada = false; return; }
    if (iniciada && siguiente === anterior) return;
    anterior = siguiente;
    if (!iniciada) {
      iniciada = true;
      prepararMedidor();
      return;
    }
    const vigente = cambios.iniciar();
    const inicio = performance.now();
    const reducido = untrack(movimientoReducido);
    const nodo = untrack(elemento);
    const copia = nodo && !reducido && puedeAnimar(nodo) ? copiaVisual(nodo, fondo) : undefined;
    let movimiento: Movimiento | undefined;
    let medicion: ReturnType<NonNullable<typeof medirCambio>>;
    let animado: HTMLElement | undefined;
    void tick().then(() => {
      const actual = untrack(elemento);
      if (vigente.aborted || !actual?.isConnected || actual.closest('[hidden], [inert]')) { copia?.remove(); return; }
      medicion = medirCambio?.(nombre, inicio);
      animado = actual;
      actual.dataset.seccionEnMovimiento = '';
      const entrada = desde(actual, reducido || !desplazar ? { opacidad: copia ? .55 : .72 } : { y: 6, opacidad: copia ? .25 : .55 },
        { dur: reducido ? .06 : duracionVista, curva: 'power2.out', fundirReducido: true });
      movimiento = grupo(copia ? [entrada, fotogramas(copia, [{ opacity: 1 }, { opacity: 0 }], duracionVista)] : [entrada]);
      void movimiento.terminado.then(() => {
        if (vigente.aborted) return;
        copia?.remove();
        delete actual.dataset.seccionEnMovimiento;
        medicion?.terminar();
      });
    });
    return () => {
      cambios.cancelar();
      movimiento?.matar();
      copia?.remove();
      if (animado) delete animado.dataset.seccionEnMovimiento;
      medicion?.cancelar();
    };
  });
}

export function entrarFilas(nodo: HTMLElement, espera: number | 'cola') {
  const reducido = movimientoReducido();
  if (reducido || (espera !== 'cola' && retrasoFila(0, espera, false) === undefined)) return;
  const cola = espera === 'cola';
  const movimientos = [...nodo.querySelectorAll<HTMLElement>(cola ? '[data-clave-hoy]' : '[data-fila], .fila-escritorio')]
    .filter(fila => !fila.closest('[inert], [hidden]') && fila.getClientRects().length)
    .slice(0, cola ? entradaCola.limite : 8).map((fila, i) => {
      const retraso = cola ? i * entradaCola.intervalo : retrasoFila(i, espera, false);
      return desde(fila, { y: 4, opacidad: .55 }, { dur: cola ? entradaCola.duracion : .13, retraso });
  });
  return { destroy: grupo(movimientos).matar };
}
