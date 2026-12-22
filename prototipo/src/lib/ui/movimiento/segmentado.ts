import { diferencia, flip } from './flip';
import { cancelar, fotogramas, llevar, type Movimiento } from './motor';
import { porCuadro } from './cuadro';
import { duracionPestana } from './cambioVistaModelo';

import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';

export function segmentado(nodo: HTMLElement, seleccion: unknown) {
  const leer = (valor: unknown) => valor && typeof valor === 'object' && 'valor' in valor
    ? { valor: valor.valor, lateral: 'lateral' in valor && valor.lateral === true, subrayado: 'subrayado' in valor && valor.subrayado === true,
        rapido: 'rapido' in valor && valor.rapido === true, actual: 'actual' in valor && valor.actual === true }
    : { valor, lateral: false, subrayado: false, rapido: false, actual: false };
  const pastilla = document.createElement('span');
  pastilla.className = 'pastilla-movimiento';
  pastilla.setAttribute('aria-hidden', 'true');
  const subrayado = leer(seleccion).subrayado;
  if (subrayado) pastilla.classList.add('subrayado-movimiento');
  nodo.prepend(pastilla);
  let puntero: HTMLButtonElement | undefined;
  let movimiento: Movimiento | undefined;
  let pose = '';
  let animarSubrayado = false;
  const cuadro = porCuadro(() => {
    ubicar(elegido(), animarSubrayado);
    animarSubrayado = false;
  });
  const medirSubrayado = (animar = false) => {
    animarSubrayado = animar;
    cuadro.pedir();
  };
  function ubicar(boton: HTMLButtonElement | null, animar = false) {
    if (boton) {
      const marco = nodo.getBoundingClientRect();
      const caja = boton.getBoundingClientRect();
      const x = caja.left - marco.left + nodo.scrollLeft - nodo.clientLeft;
      const y = caja.top - marco.top + nodo.scrollTop - nodo.clientTop;
      if (subrayado) {
        const destino = `translate(${x}px, ${y + caja.height - 2}px) scaleX(${caja.width})`;
        if (destino !== pose) {
          pose = destino;
          if (animar) movimiento = llevar(pastilla, { transform: pose }, leer(seleccion).rapido ? duracionPestana + .04 : .34, 'resorte.vivo');
          else {
            cancelar(pastilla);
            pastilla.style.transform = pose;
          }
        }
      } else {
        const css = getComputedStyle(boton);
        Object.assign(pastilla.style, {
          left: `${x}px`, top: `${y}px`,
          width: `${boton.offsetWidth}px`, height: `${boton.offsetHeight}px`,
          borderRadius: css.borderRadius,
          background: nodo.classList.contains('segmentado-vista') ? 'var(--segmento-activo)' : leer(seleccion).rapido ? 'var(--sel)' : leer(seleccion).lateral ? 'var(--sidebar-activo)' : css.background,
          boxShadow: nodo.classList.contains('segmentado-vista') ? '0 1px 2px var(--linea2), inset 0 0 0 1px var(--linea)' : leer(seleccion).rapido ? 'none' : css.boxShadow,
        });
      }
    } else {
      cancelar(pastilla);
      pose = '';
    }
    pastilla.hidden = !boton;
    nodo.toggleAttribute('data-pastilla', !!boton);
  }
  const atributo = leer(seleccion).actual ? 'aria-current' : nodo.getAttribute('role') === 'tablist' ? 'aria-selected' : 'aria-pressed';
  const elegido = () => nodo.querySelector<HTMLButtonElement>(`button[${atributo}]:not([${atributo}="false"])`);
  const captar = (e: MouseEvent) => {
    const boton = e.target instanceof Element ? e.target.closest('button') : null;
    const valorAttr = boton?.getAttribute(atributo);
    puntero = e.detail && boton && (!valorAttr || valorAttr === 'false') ? boton : undefined;
    if (puntero && !subrayado) setTimeout(() => { if (puntero === boton) puntero = undefined; }, 0);
  };
  nodo.classList.add('grupo-movimiento');
  if (subrayado) medirSubrayado();
  else ubicar(elegido());
  const medir = new ResizeObserver(() => {
    if (subrayado) cuadro.pedir();
    else ubicar(elegido());
  });
  medir.observe(nodo);
  // Los grupos pueden cambiar por dentro sin alterar el alto del nav (flex:1).
  // Renovar las observaciones también libera las filas que dejaron de existir.
  const observarFilas = () => {
    medir.disconnect();
    medir.observe(nodo);
    if (subrayado || leer(seleccion).lateral) {
      for (const boton of nodo.querySelectorAll('button')) medir.observe(boton);
      for (const grupo of nodo.children) if (grupo !== pastilla) medir.observe(grupo);
    }
  };
  observarFilas();
  const filas = new MutationObserver(() => { observarFilas(); cuadro.pedir(); });
  filas.observe(nodo, { childList: true, subtree: true, attributes: true,
    attributeFilter: [atributo, 'hidden', 'aria-expanded'] });
  const limpiarPuntero = () => { puntero = undefined; };
  nodo.addEventListener('click', captar, true);
  nodo.addEventListener('keydown', limpiarPuntero, true);
  return {
    update(siguiente: unknown) {
      if (leer(siguiente).valor === leer(seleccion).valor) return;
      seleccion = siguiente;
      const boton = elegido();
      const animar = !!boton && (leer(siguiente).rapido || puntero === boton) && !pastilla.hidden && !movimientoReducido();
      if (subrayado) medirSubrayado(animar);
      else if (animar) {
        if (leer(siguiente).rapido) movimiento = flip(pastilla, () => ubicar(boton), { dur: duracionPestana + .04, curva: 'resorte.vivo' });
        else if (leer(siguiente).lateral) {
          const antes = pastilla.getBoundingClientRect();
          cancelar(pastilla);
          ubicar(boton);
          const delta = diferencia(antes, pastilla.getBoundingClientRect(), .5);
          if (delta) movimiento = fotogramas(pastilla, [
            { transform: `translate(${delta.x}px,${delta.y}px) scale(${delta.escalaX},${delta.escalaY})` },
            { transform: `translate(${delta.x * .45}px,${delta.y * .45}px) scaleY(1.09)` },
            { transform: 'none' },
          ], .46, 'resorte.suave');
        } else movimiento = flip(pastilla, () => ubicar(boton), { dur: .34, curva: 'resorte.vivo' });
      }
      else { cancelar(pastilla); ubicar(boton); }
      puntero = undefined;
    },
    destroy() {
      cuadro.cancelar();
      movimiento?.matar();
      medir.disconnect();
      filas?.disconnect();
      nodo.removeEventListener('click', captar, true);
      nodo.removeEventListener('keydown', limpiarPuntero, true);
      nodo.classList.remove('grupo-movimiento');
      delete nodo.dataset.pastilla;
      pastilla.remove();
    },
  };
}
