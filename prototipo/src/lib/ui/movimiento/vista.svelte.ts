import { tick, untrack } from 'svelte';
import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
import {
  cambiosVigentes,
  desplazamientoPestana,
  desplazamientoVista,
  duracionPestana,
  duracionSalidaCopia,
  duracionTransicionVista,
  entradaCola,
  entradasPorSesion,
  entradaTarjetas,
  retrasoFila,
} from './cambioVistaModelo';
import { desde, fotogramas, grupo, type Movimiento } from './motor';
import { puedeAnimar } from './curvas';

function copiaVisual(nodo: HTMLElement, fondo: string) {
  // shortcut: en vistas extensas o con medios en vivo, conserva solo la entrada para limitar el trabajo de navegación.
  const originales: Element[] = [nodo];
  const recorrido = nodo.ownerDocument.createTreeWalker(nodo, NodeFilter.SHOW_ELEMENT);
  for (let hijo = recorrido.nextNode() as Element | null; hijo; hijo = recorrido.nextNode() as Element | null) {
    if (originales.length > 500 || hijo.matches('iframe,video,dialog[open],[aria-modal="true"]')) return;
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
  { desplazar = true, activa = () => true, fondo = 'var(--centro)', copiar = () => true, quietaAlReducir = false, direccion }: {
    desplazar?: boolean; activa?: () => boolean; fondo?: string; copiar?: () => boolean; quietaAlReducir?: boolean;
    direccion?: (anterior: unknown, siguiente: unknown) => number;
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
    const previa = anterior;
    anterior = siguiente;
    if (!iniciada) {
      iniciada = true;
      prepararMedidor();
      return;
    }
    const sentido = direccion ? Math.sign(direccion(previa, siguiente)) : 0;
    const vigente = cambios.iniciar();
    const inicio = performance.now();
    const reducido = untrack(movimientoReducido);
    const nodo = untrack(elemento);
    const copia = nodo && !reducido && puedeAnimar(nodo) && untrack(copiar) ? copiaVisual(nodo, fondo) : undefined;
    let movimiento: Movimiento | undefined;
    let medicion: ReturnType<NonNullable<typeof medirCambio>>;
    let animado: HTMLElement | undefined;
    void tick().then(() => {
      const actual = untrack(elemento);
      if (vigente.aborted || !actual?.isConnected || actual.closest('[hidden], [inert]')) { copia?.remove(); return; }
      medicion = medirCambio?.(nombre, inicio);
      if (reducido && quietaAlReducir) { medicion?.terminar(); return; }
      animado = actual;
      actual.dataset.seccionEnMovimiento = '';
      const dur = reducido ? .09 : sentido ? duracionPestana : duracionTransicionVista;
      const varsEntrada = reducido || !desplazar
        ? { opacidad: copia ? .8 : .65 }
        : sentido
          ? { x: sentido * desplazamientoPestana, opacidad: copia ? .75 : .55 }
          : { y: desplazamientoVista, opacidad: copia ? .75 : .55 };
      const entrada = desde(actual, varsEntrada, { dur, curva: reducido ? 'power2.out' : 'resorte.suave', fundirReducido: true });
      const salidaCopia = copia
        ? fotogramas(
            copia,
            sentido
              ? [
                  { transform: 'translate(0px, 0px)', opacity: 1 },
                  { transform: `translate(${-sentido * 12}px, 0px)`, opacity: 0 },
                ]
              : desplazar
                ? [
                    { transform: 'translate(0px, 0px)', opacity: 1 },
                    { transform: 'translate(0px, -8px)', opacity: 0 },
                  ]
                : [{ opacity: 1 }, { opacity: 0 }],
            duracionSalidaCopia,
            'power3.out',
          )
        : undefined;
      if (salidaCopia && copia) {
        void salidaCopia.terminado.then(() => {
          copia.style.opacity = '0';
          copia.remove();
        });
      }
      movimiento = grupo(salidaCopia ? [entrada, salidaCopia] : [entrada]);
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

const pantallasAbiertas = entradasPorSesion();

/** Primera presentación de tarjetas visibles. La disponibilidad puede llegar después de montarse la vista. */
export function escalonarTarjetas(nodo: HTMLElement, datos: { pantalla: string; lista: boolean; visible: boolean }) {
  let movimiento: Movimiento | undefined;
  function update({ pantalla, lista, visible }: typeof datos) {
    if (!visible) { movimiento?.matar(); return; }
    if (!pantallasAbiertas.iniciar(pantalla, lista, !puedeAnimar(nodo))) return;
    const tarjetas: HTMLElement[] = [];
    for (const tarjeta of nodo.querySelectorAll<HTMLElement>('[data-entrada-tarjeta]')) {
      if (!tarjeta.closest('[hidden], [inert]') && tarjeta.getClientRects().length) tarjetas.push(tarjeta);
      if (tarjetas.length === entradaTarjetas.limite) break;
    }
    movimiento = grupo(tarjetas.map((tarjeta, i) => desde(tarjeta, { opacidad: .72 }, {
      dur: entradaTarjetas.duracion, retraso: i * entradaTarjetas.intervalo, curva: 'power2.out',
    })));
  }
  update(datos);
  return { update, destroy: () => movimiento?.matar() };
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
