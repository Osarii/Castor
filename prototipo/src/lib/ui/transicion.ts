import { a, apertura, cancelar, desde, desdeRelativo, duraciones, duracionSalida, grupo, linea, menu, puedeAnimar, veloNativo, type Efecto, type Movimiento } from './movimiento';

/** Abre el diálogo en la capa modal nativa y libera esa capa al desmontarlo. */
export function modalNativo(nodo: HTMLDialogElement) {
  nodo.showModal();
  const fondo = typeof nodo.animate === 'function' ? veloNativo(nodo) : undefined;
  return { destroy() { fondo?.destroy(); nodo.close(); } };
}

/** Mantiene details y summary nativos y permite cerrar sus menús con el teclado. */
export function plegable(nodo: HTMLDetailsElement, opciones?: { popover?: boolean; efecto?: Efecto; origen?: string }) {
  const resumen = nodo.querySelector('summary');
  function opcionesPopover(panel: HTMLElement) {
    const boton = resumen?.getBoundingClientRect();
    const caja = panel.getBoundingClientRect();
    const origen = boton ? `${boton.left + boton.width / 2 - caja.left}px ${boton.top + boton.height / 2 - caja.top}px` : 'top right';
    return { ...(opciones?.efecto ?? menu), origen: opciones?.origen ?? origen };
  }
  const propio = resumen?.querySelector<HTMLElement>('[data-chevron]');
  const nativo = !propio && !opciones?.popover && resumen && getComputedStyle(resumen).listStyleType !== 'none' &&
    ['none', 'normal'].includes(getComputedStyle(resumen, '::before').content) ? document.createElement('span') : undefined;
  const chevron = propio ?? nativo;
  if (nativo) {
    resumen!.classList.add('resumen-movimiento');
    nativo.className = 'chevron-movimiento';
    nativo.setAttribute('aria-hidden', 'true');
    resumen!.prepend(nativo);
  }
  const contenido = () => Array.from(nodo.children).filter((hijo): hijo is HTMLElement => hijo instanceof HTMLElement && hijo !== resumen);
  const pivotes = new WeakMap<HTMLElement, ReturnType<typeof opcionesPopover>>();
  let anterior = nodo.open;
  let porTeclado = false;
  let cierre: Movimiento | undefined;
  let restaurar: ((reabrir?: boolean) => void) | undefined;
  function alternar() {
    if (nodo.open === anterior) return;
    anterior = nodo.open;
    if (porTeclado) {
      porTeclado = false;
      if (chevron) cancelar(chevron);
      contenido().forEach(cancelar);
      return;
    }
    if (anterior) {
      if (opciones?.popover) {
        for (const panel of contenido()) {
          const efecto = opcionesPopover(panel);
          pivotes.set(panel, efecto);
          desde(panel, efecto.vars, efecto);
        }
      }
      else if (chevron) linea({ dur: duraciones.control })
        .desde(chevron, { rotar: propio ? -45 : 45 }, { curva: 'resorte' })
        .desde(contenido(), apertura.vars, apertura, '<0.03')
        .reproducir();
      else desde(contenido(), apertura.vars, apertura);
    } else {
      if (chevron) desdeRelativo(chevron, { rotar: 90 }, { dur: duraciones.control, curva: 'resorte' });
      contenido().forEach(cancelar);
    }
  }
  function cerrar(instantaneo = false) {
    if (!nodo.open || cierre) return;
    if (instantaneo || !puedeAnimar(nodo)) { nodo.open = false; return; }
    const paneles = contenido();
    const estados = paneles.map(el => ({ el, inert: el.inert, transform: el.style.transform, opacity: el.style.opacity }));
    for (const el of paneles) el.inert = true;
    const efectos = paneles.map(el => ({ el, efecto: pivotes.get(el) ?? opcionesPopover(el) }));
    const movimiento = cierre = grupo(efectos.map(({ el, efecto }) =>
      a(el, efecto.vars, { ...efecto, dur: duracionSalida(efecto), curva: 'power2.in' }),
    ));
    restaurar = (reabrir = false) => {
      if (!reabrir) movimiento.matar();
      for (const { el, inert, transform, opacity } of estados) {
        el.inert = inert; el.style.transform = transform; el.style.opacity = opacity;
      }
      cierre = restaurar = undefined;
      if (reabrir) for (const { el, efecto } of efectos) desde(el, efecto.vars, efecto);
    };
    void movimiento.terminado.then(() => {
      if (cierre !== movimiento) return;
      nodo.open = false;
      restaurar?.();
    });
  }
  function enfocarResumen(evento: MouseEvent) {
    if (evento.defaultPrevented || !(evento.target instanceof Element)) return;
    if (opciones?.popover && evento.target.closest('[data-cierra-popover]')) {
      resumen?.focus();
      cerrar(evento.detail === 0);
      return;
    }
    if (evento.target.closest('summary') !== resumen || evento.target.closest('a,button,input,select,textarea')) return;
    porTeclado = evento.detail === 0;
    if (!nodo.open) return;
    if (nodo.contains(document.activeElement)) resumen?.focus();
    if (opciones?.popover) {
      evento.preventDefault();
      if (cierre) {
        restaurar?.(!porTeclado);
      } else cerrar(evento.detail === 0);
    }
  }
  function pulsarFuera(evento: PointerEvent) {
    if (nodo.open && !evento.composedPath().includes(nodo)) cerrar();
  }
  function perderFoco(evento: FocusEvent) {
    if (nodo.open && evento.relatedTarget instanceof Node && !nodo.contains(evento.relatedTarget)) cerrar();
  }
  function escapar(evento: KeyboardEvent) {
    if (evento.key !== 'Escape' || !nodo.open) return;
    evento.preventDefault();
    evento.stopPropagation();
    if (cierre) restaurar?.();
    nodo.querySelector('summary')?.focus();
    porTeclado = true;
    cerrar(true);
  }
  nodo.addEventListener('click', enfocarResumen);
  nodo.addEventListener('toggle', alternar);
  if (opciones?.popover) {
    window.addEventListener('pointerdown', pulsarFuera, true);
    nodo.addEventListener('focusout', perderFoco);
    nodo.addEventListener('keydown', escapar);
  }
  return { destroy() {
    nodo.removeEventListener('click', enfocarResumen);
    nodo.removeEventListener('toggle', alternar);
    restaurar?.();
    if (chevron) cancelar(chevron);
    if (nativo) {
      nativo.remove();
      resumen?.classList.remove('resumen-movimiento');
    }
    if (nodo instanceof HTMLElement) contenido().forEach(cancelar);
    if (opciones?.popover) {
      window.removeEventListener('pointerdown', pulsarFuera, true);
      nodo.removeEventListener('focusout', perderFoco);
      nodo.removeEventListener('keydown', escapar);
    }
  } };
}
