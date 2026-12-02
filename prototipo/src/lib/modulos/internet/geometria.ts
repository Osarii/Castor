export interface AreaWeb { x: number; y: number; width: number; height: number }

export function areaWeb(rect: AreaWeb, ancho: number, alto: number): AreaWeb | null {
  if (![rect.x, rect.y, rect.width, rect.height, ancho, alto].every(Number.isFinite)) return null;
  const x = Math.max(0, rect.x), y = Math.max(0, rect.y);
  const width = Math.min(ancho, rect.x + rect.width) - x;
  const height = Math.min(alto, rect.y + rect.height) - y;
  // No recortar desplazando el contenido: ocultar hasta que quepa la vista completa.
  if (width < 1 || height < 1 || x !== rect.x || y !== rect.y || width !== rect.width || height !== rect.height) return null;
  return { x, y, width, height };
}

/** Solo observa cambios; no mantiene un bucle de render ni sondea imágenes. */
export function seguirVista(elemento: HTMLElement, cambio: (area: AreaWeb | null) => void) {
  let cuadro = 0, gesto = false;
  const ventana = elemento.closest('.ventana-escritorio');
  const superposicion = '[aria-modal="true"], dialog, [role="menu"], [popover], .ventana > .cuerpo > aside';
  const admitePopover = typeof CSS !== 'undefined' && CSS.supports('selector(:popover-open)');
  const medir = () => {
    cuadro = 0;
    const animando = ventana?.getAnimations().some(a => a.playState === 'running');
    const tapada = document.querySelector('[data-superpuesta], [aria-modal="true"], dialog[open], [role="menu"], .ventana > .cuerpo > aside:not([inert])')
      || (admitePopover && document.querySelector('[popover]:popover-open:not([data-acordeon]) > :not(.resplandor)'));
    const area = areaWeb(elemento.getBoundingClientRect(), innerWidth, innerHeight);
    const admiteVisibilidad = typeof elemento.checkVisibility === 'function';
    const estilo = admiteVisibilidad ? null : getComputedStyle(elemento);
    const oculta = admiteVisibilidad ? !elemento.checkVisibility({ checkVisibilityCSS: true, checkOpacity: true }) : estilo?.visibility !== 'visible' || estilo?.opacity === '0';
    cambio(gesto || animando || tapada || oculta || document.hidden || elemento.closest('[inert], [hidden], [aria-hidden="true"]') || ventana?.matches('.minimizada, .en-gesto, .vuelo, .inactiva-estrecha') ? null : area);
    if (animando) programar();
  };
  const programar = () => { if (!cuadro) cuadro = requestAnimationFrame(medir); };
  const empezar = (evento: PointerEvent) => {
    if (!(evento.target instanceof Element) || !evento.target.closest('.ventana-arrastre, .ventana-tamano')) return;
    gesto = true; cambio(null);
  };
  const terminar = () => { gesto = false; programar(); };
  const visibilidad = () => { if (document.hidden) cambio(null); else terminar(); };
  const relevanteAtributo = (nodo: Node) => nodo instanceof Element && (nodo.contains(elemento) || nodo.matches(superposicion) || nodo.hasAttribute?.('data-superpuesta'));
  const relevanteNodo = (nodo: Node) => nodo instanceof Element && (nodo.contains(elemento) || nodo.matches(superposicion) || (nodo.childElementCount !== 0 && !!nodo.querySelector(superposicion)));
  const cambios = new MutationObserver(registros => {
    if (registros.some(r => r.type === 'attributes' ? relevanteAtributo(r.target) : [...r.addedNodes, ...r.removedNodes].some(relevanteNodo))) programar();
  });
  cambios.observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ['open', 'aria-modal', 'data-superpuesta'] });
  for (let actual: Element | null = elemento; actual && actual !== document.body && actual !== document.documentElement; actual = actual.parentElement) {
    cambios.observe(actual, { attributes: true, attributeFilter: ['class', 'style', 'inert', 'hidden', 'aria-hidden'] });
  }
  const barraArbol = document.querySelector('.ventana > .cuerpo > aside');
  if (barraArbol instanceof Element) {
    cambios.observe(barraArbol, { attributes: true, attributeFilter: ['inert', 'aria-hidden', 'hidden', 'class'] });
  }
  const alDesplazar = (evento: Event) => {
    const blanco = evento.target;
    if (blanco === document || blanco === window || (blanco instanceof Element && blanco.contains(elemento))) programar();
  };
  const alAlternar = (evento: Event) => {
    if (evento.target instanceof Element && evento.target.matches('[popover]')) programar();
  };
  const tamano = new ResizeObserver(programar);
  tamano.observe(elemento);
  window.addEventListener('resize', programar);
  window.addEventListener('scroll', alDesplazar, true);
  document.addEventListener('toggle', alAlternar, true);
  document.addEventListener('visibilitychange', visibilidad);
  window.addEventListener('blur', terminar);
  document.addEventListener('pointerdown', empezar, true);
  document.addEventListener('pointerup', terminar, true);
  document.addEventListener('pointercancel', terminar, true);
  programar();
  return () => {
    cancelAnimationFrame(cuadro); cambios.disconnect(); tamano.disconnect();
    window.removeEventListener('resize', programar);
    window.removeEventListener('scroll', alDesplazar, true);
    document.removeEventListener('toggle', alAlternar, true);
    document.removeEventListener('visibilitychange', visibilidad);
    window.removeEventListener('blur', terminar);
    document.removeEventListener('pointerdown', empezar, true);
    document.removeEventListener('pointerup', terminar, true);
    document.removeEventListener('pointercancel', terminar, true);
  };
}
