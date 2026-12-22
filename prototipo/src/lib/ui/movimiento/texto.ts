import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
import { porCuadro } from './cuadro';
import { armazonQuieto, ms, type NombreCurva } from './curvas';
import { linea } from './linea';
import type { Movimiento, Vars } from './motor';
import { agruparRenglones, letrasDe, textoMezclado } from './textoModelo';

export type Division = {
  palabras: HTMLElement[];
  letras: HTMLElement[];
  /** Palabras agrupadas por el renglón que ocupan ahora. */
  renglones: () => HTMLElement[][];
  /** Devuelve los nodos originales a su lugar. */
  revertir: () => void;
};

const OCULTO = 'position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap';
// El margen negativo compensa el relleno que evita cortar tildes y letras como la g.
const MASCARA = 'display:inline-block;overflow:clip;vertical-align:top;padding:.14em .06em;margin:-.14em -.06em';

function tapar(el: HTMLElement) {
  const originales = [...el.childNodes];
  const lectura = document.createElement('span'), visible = document.createElement('span');
  lectura.style.cssText = OCULTO;
  lectura.textContent = el.textContent;
  visible.setAttribute('aria-hidden', 'true');
  visible.append(...originales.map(nodo => nodo.cloneNode(true)));
  el.replaceChildren(lectura, visible);
  return { visible, revertir: () => { if (lectura.parentNode === el) el.replaceChildren(...originales); } };
}

/** Avance real de cada letra, con su kerning, en em. Así el texto no salta al dividirse ni al volver. */
function medirLetras(texto: Text) {
  const cuerpo = parseFloat(getComputedStyle(texto.parentElement!).fontSize) || 16, rango = document.createRange();
  const medidas: { letra: string; ancho: number }[][] = [];
  for (const { 0: palabra, index } of texto.data.matchAll(/\S+/g)) {
    let posicion = index;
    const cajas = letrasDe(palabra).map(letra => {
      rango.setStart(texto, posicion);
      rango.setEnd(texto, posicion += letra.length);
      return { letra, caja: rango.getBoundingClientRect() };
    });
    medidas.push(cajas.map(({ letra, caja }, i) => {
      const siguiente = cajas[i + 1]?.caja;
      // Si la palabra se parte entre renglones, la letra usa su propio ancho.
      const ancho = siguiente && siguiente.top === caja.top ? siguiente.left - caja.left : caja.width;
      return { letra, ancho: ancho / cuerpo };
    }));
  }
  return medidas;
}

/**
 * Parte un texto en palabras, y en letras si se piden, sin perder su formato interno.
 * El lector de pantalla recibe el texto completo. No usar en textos con enlaces o controles.
 */
export function dividirTexto(el: HTMLElement, { letras: conLetras = false, mascara = true } = {}): Division {
  const { visible, revertir } = tapar(el);
  const palabras: HTMLElement[] = [], letras: HTMLElement[] = [];
  const recorrido = document.createTreeWalker(visible, NodeFilter.SHOW_TEXT);
  const textos: Text[] = [];
  while (recorrido.nextNode()) textos.push(recorrido.currentNode as Text);
  // Todas las medidas se toman antes de cambiar el DOM para calcular el diseño una sola vez.
  const medidas = conLetras ? textos.map(medirLetras) : [];
  for (const [i, texto] of textos.entries()) {
    let turno = 0;
    const trozos = texto.data.split(/(\s+)/).filter(Boolean).map(trozo => {
      if (!trozo.trim()) return document.createTextNode(trozo);
      const palabra = document.createElement('span');
      palabra.style.display = 'inline-block';
      if (conLetras) for (const { letra: signo, ancho } of medidas[i][turno++]) {
        const letra = document.createElement('span');
        letra.style.display = 'inline-block';
        if (ancho > 0) letra.style.width = `${ancho.toFixed(4)}em`;
        letra.textContent = signo;
        palabra.append(letra);
        letras.push(letra);
      } else palabra.textContent = trozo;
      palabras.push(palabra);
      if (!mascara) return palabra;
      const marco = document.createElement('span');
      marco.style.cssText = MASCARA;
      marco.append(palabra);
      return marco;
    });
    texto.replaceWith(...trozos);
  }
  return { palabras, letras, revertir, renglones: () => agruparRenglones(palabras, p => (mascara ? p.parentElement! : p).offsetTop) };
}

type OpcionesTexto = {
  por?: 'letras' | 'palabras' | 'renglones';
  dur?: number; cada?: number; curva?: NombreCurva; vars?: Vars; mascara?: boolean;
  /** Deja el texto oculto y en pausa hasta llamar a continuar(). */
  esperar?: boolean;
  /** Segundos con el texto oculto antes de empezar. */
  retraso?: number;
};
const separacion = { letras: .014, palabras: .035, renglones: .09 };

/** El texto sube desde una máscara. Al terminar, el DOM vuelve a quedar como estaba. */
export function revelarTexto(el: HTMLElement, opciones: OpcionesTexto = {}) {
  const { por = 'palabras', dur = 1, curva = 'expoPura.out', vars = { yPct: 125 }, mascara = true, esperar, retraso = 0 } = opciones;
  const cada = opciones.cada ?? separacion[por];
  const secuencia = linea({ dur, curva, libre: true });
  if (movimientoReducido() || armazonQuieto(el)) return Object.assign(secuencia, { revertir() {} });
  const division = dividirTexto(el, { letras: por === 'letras', mascara });
  if (por === 'renglones') division.renglones().forEach((renglon, i) => secuencia.desde(renglon, vars, {}, retraso + i * cada));
  else secuencia.desde(por === 'letras' ? division.letras : division.palabras, vars, { escalonar: cada }, retraso);
  void secuencia.terminado.then(division.revertir);
  if (esperar) secuencia.preparar(); else secuencia.reproducir();
  return Object.assign(secuencia, { revertir() { secuencia.matar(); division.revertir(); } });
}

/** Resuelve un texto de izquierda a derecha entre signos al azar. Conviene con letra monoespaciada. */
export function mezclarTexto(el: HTMLElement, { dur = .8, siguiente = el.textContent ?? '' } = {}): Movimiento {
  if (movimientoReducido() || armazonQuieto(el)) {
    el.textContent = siguiente;
    return { terminado: Promise.resolve(), matar() {} };
  }
  el.textContent = siguiente;
  const { visible } = tapar(el);
  const fin = Promise.withResolvers<void>();
  const inicio = performance.now();
  let tanda = -1, vivo = true;
  const matar = () => {
    if (!vivo) return;
    vivo = false;
    cuadro.cancelar();
    el.textContent = siguiente;
    fin.resolve();
  };
  const cuadro = porCuadro(ahora => {
    const progreso = (ahora - inicio) / ms(dur);
    if (progreso >= 1) return matar();
    // Los signos cambian 20 veces por segundo: más rápido solo se ve como ruido.
    const nueva = Math.floor((ahora - inicio) / 50);
    if (nueva !== tanda) { tanda = nueva; visible.textContent = textoMezclado(siguiente, progreso, tanda + 1); }
    cuadro.pedir();
  });
  cuadro.pedir();
  return { terminado: fin.promise, matar };
}
