import { expect, mock, test } from 'bun:test';
import { activarDesdeTexto } from './tarjetaAccion';

let reducido = false;
mock.module('$lib/estado/accesibilidad.svelte', () => ({ movimientoReducido: () => reducido }));
const { arcoCuota, fundirSeleccion, superficieHover, superficieTarjeta } = await import('./movimiento/detalles');

type Oyente = (evento: unknown) => void;

class ElementoSimulado {
  className = '';
  disabled = false;
  style: Record<string, string> = { transform: '', opacity: '', transformOrigin: '', willChange: '' };
  atributos = new Map<string, string>();
  hijos: ElementoSimulado[] = [];
  padre: ElementoSimulado | null = null;
  oyentes = new Map<string, Set<Oyente>>();
  animaciones: { cuadros: Keyframe[]; opciones: KeyframeAnimationOptions }[] = [];
  ownerDocument: DocumentoSimulado;
  etiqueta: string;
  alClick?: () => void;

  constructor(etiqueta: string, doc: DocumentoSimulado, clase = '') {
    this.etiqueta = etiqueta.toLowerCase();
    this.ownerDocument = doc;
    this.className = clase;
  }

  append(...nodos: ElementoSimulado[]) {
    for (const n of nodos) { n.padre = this; this.hijos.push(n); }
  }
  prepend(...nodos: ElementoSimulado[]) {
    for (const n of [...nodos].reverse()) { n.padre = this; this.hijos.unshift(n); }
  }
  remove() {
    if (!this.padre) return;
    this.padre.hijos = this.padre.hijos.filter(h => h !== this);
    this.padre = null;
  }
  setAttribute(k: string, v: string) { this.atributos.set(k, v); }
  addEventListener(tipo: string, fn: Oyente) {
    const lista = this.oyentes.get(tipo) ?? new Set();
    lista.add(fn);
    this.oyentes.set(tipo, lista);
  }
  removeEventListener(tipo: string, fn: Oyente) { this.oyentes.get(tipo)?.delete(fn); }
  despachar(tipo: string, evento: Record<string, unknown> = {}) {
    const payload = { type: tipo, target: this, ...evento };
    for (let actual: ElementoSimulado | null = this; actual; actual = actual.padre) {
      for (const fn of actual.oyentes.get(tipo) ?? []) fn(payload);
    }
  }
  click() {
    if (this.disabled) return;
    this.alClick?.();
    this.despachar('click');
  }
  tecla(key: 'Enter' | ' ') {
    if (this.disabled || this.etiqueta !== 'button') return;
    this.click();
  }
  contains(otro: unknown): boolean {
    for (let actual = otro as ElementoSimulado | null; actual; actual = actual.padre) {
      if (actual === this) return true;
    }
    return false;
  }
  matches(selector: string): boolean {
    return selector.split(',').some(parte => {
      const s = parte.trim();
      if (s === ':focus-visible') return this.ownerDocument.focoVisible && this.ownerDocument.activeElement === this;
      if (s === '.abrir-tarjeta:not(:disabled)') return this.tieneClase('abrir-tarjeta') && !this.disabled;
      if (s.startsWith('.')) return this.tieneClase(s.slice(1));
      if (s.startsWith('[')) return this.atributos.has(s.slice(1, -1));
      return this.etiqueta === s;
    });
  }
  tieneClase(c: string) { return this.className.split(/\s+/).includes(c); }
  closest(selector: string): ElementoSimulado | null {
    for (let actual: ElementoSimulado | null = this; actual; actual = actual.padre) {
      if (actual.matches(selector)) return actual;
    }
    return null;
  }
  querySelector(selector: string): ElementoSimulado | null {
    for (const h of this.hijos) {
      if (h.matches(selector)) return h;
      const dentro = h.querySelector(selector);
      if (dentro) return dentro;
    }
    return null;
  }
  animate(cuadros: Keyframe[], opciones: KeyframeAnimationOptions) {
    this.animaciones.push({ cuadros, opciones });
    const fin = Promise.withResolvers<void>();
    return { finished: fin.promise, cancel() { fin.reject(new Error('cancelada')); } };
  }
}

class DocumentoSimulado {
  seleccion: { isCollapsed: boolean; containsNode: (n: unknown) => boolean } | null = null;
  activeElement: ElementoSimulado | null = null;
  focoVisible = false;
  documentElement = { hasAttribute: () => false };
  createElement(tag: string) { return new ElementoSimulado(tag, this); }
  getSelection() { return this.seleccion; }
}

function conEntornoDom(fn: (doc: DocumentoSimulado) => void) {
  const prevElement = globalThis.Element;
  const prevComputed = globalThis.getComputedStyle;
  (globalThis as unknown as { Element: unknown }).Element = ElementoSimulado;
  globalThis.getComputedStyle = (el => {
    const s = (el as unknown as ElementoSimulado).style;
    return { transform: s.transform || 'none', opacity: s.opacity || '1', transformOrigin: '0 0' } as CSSStyleDeclaration;
  });
  try { fn(new DocumentoSimulado()); }
  finally {
    (globalThis as unknown as { Element: unknown }).Element = prevElement;
    globalThis.getComputedStyle = prevComputed;
  }
}

test('la tarjeta abre el proyecto por clic y teclado, y los controles internos no disparan la apertura', () => {
  conEntornoDom(doc => {
    let aperturas = 0;
    let opciones = 0;
    let recorrido = 0;

    const tarjeta = new ElementoSimulado('li', doc, 'proyecto tarjeta-accion');
    const abrir = new ElementoSimulado('button', doc, 'nombre abrir-tarjeta');
    abrir.alClick = () => { aperturas++; };
    const flecha = new ElementoSimulado('span', doc, 'flecha-tarjeta');
    abrir.append(flecha);
    const detalle = new ElementoSimulado('small', doc, 'detalle-proyecto seleccionable');
    const btnOpciones = new ElementoSimulado('button', doc, 'control-vista');
    btnOpciones.alClick = () => { opciones++; };
    const btnRecorrido = new ElementoSimulado('button', doc, 'control-vista');
    btnRecorrido.alClick = () => { recorrido++; };
    const enlaceWeb = new ElementoSimulado('a', doc, 'control-vista');

    tarjeta.append(abrir, detalle, btnOpciones, btnRecorrido, enlaceWeb);
    const accion = activarDesdeTexto(tarjeta as unknown as HTMLElement);

    // Clic y teclado (Enter / Espacio) sobre el enlace estirado abren el proyecto.
    abrir.click();
    abrir.tecla('Enter');
    abrir.tecla(' ');
    expect(aperturas).toBe(3);

    // Clic simple sobre texto seleccionable (sin selección activa) también abre la tarjeta.
    doc.seleccion = { isCollapsed: true, containsNode: () => true };
    detalle.despachar('click');
    expect(aperturas).toBe(4);

    // Si el usuario seleccionó texto para copiarlo, no dispara la apertura.
    doc.seleccion = { isCollapsed: false, containsNode: () => true };
    detalle.despachar('click');
    expect(aperturas).toBe(4);

    // Controles internos independientes (Opciones, Ver recorrido, enlaces) no disparan la apertura.
    btnOpciones.click();
    btnRecorrido.click();
    enlaceWeb.despachar('click');
    expect(opciones).toBe(1);
    expect(recorrido).toBe(1);
    expect(aperturas).toBe(4);

    // Si el botón principal está deshabilitado, no se dispara.
    abrir.disabled = true;
    doc.seleccion = { isCollapsed: true, containsNode: () => true };
    detalle.despachar('click');
    expect(aperturas).toBe(4);

    accion.destroy();
  });
});

test('superficieTarjeta, superficieHover, fundirSeleccion y arcoCuota respetan duraciones y reducir movimiento', () => {
  conEntornoDom(doc => {
    reducido = false;
    const tarjeta = new ElementoSimulado('li', doc, 'proyecto tarjeta-accion');
    const abrir = new ElementoSimulado('button', doc, 'nombre abrir-tarjeta');
    const flecha = new ElementoSimulado('span', doc, 'flecha-tarjeta');
    const btnOpciones = new ElementoSimulado('button', doc, 'control-vista');
    abrir.append(flecha);
    tarjeta.append(abrir, btnOpciones);

    const hoverTarjeta = superficieTarjeta(tarjeta as unknown as HTMLElement);
    const capa = tarjeta.querySelector('.superficie-hover')!;
    expect(capa).toBeDefined();

    // Hover sobre la tarjeta eleva la superficie y revela la flecha en 140 ms.
    abrir.despachar('pointerover', { pointerType: 'mouse' });
    expect(capa.style.opacity).toBe('1');
    expect(flecha.style.opacity).toBe('1');
    expect(capa.animaciones.length).toBe(1);
    expect(capa.animaciones[0].opciones.duration).toBe(140);
    expect(flecha.animaciones.length).toBe(1);
    expect(flecha.animaciones[0].opciones.duration).toBe(140);

    // Al pasar al control interno Opciones, se apaga el hover de la tarjeta.
    btnOpciones.despachar('pointerover', { pointerType: 'mouse' });
    expect(capa.style.opacity).toBe('0');
    expect(flecha.style.opacity).toBe('0');

    // Con reducir movimiento, el estado final se aplica inmediato y sin animaciones.
    reducido = true;
    const prevCapa = capa.animaciones.length;
    const prevFlecha = flecha.animaciones.length;
    abrir.despachar('pointerover', { pointerType: 'mouse' });
    expect(capa.style.opacity).toBe('1');
    expect(flecha.style.opacity).toBe('1');
    expect(capa.animaciones.length).toBe(prevCapa);
    expect(flecha.animaciones.length).toBe(prevFlecha);
    hoverTarjeta.destroy();

    // superficieHover en filas/plantillas: 120 ms normal, 0 animaciones en reducido.
    reducido = false;
    const fila = new ElementoSimulado('button', doc, 'fila-escritorio seleccion-suave');
    const hoverFila = superficieHover(fila as unknown as HTMLElement);
    const capaFila = fila.querySelector('.superficie-hover')!;
    fila.despachar('pointerenter', { pointerType: 'mouse' });
    expect(capaFila.style.opacity).toBe('1');
    expect(capaFila.animaciones[0].opciones.duration).toBe(120);
    reducido = true;
    fila.despachar('pointerleave', { pointerType: 'mouse' });
    expect(capaFila.style.opacity).toBe('0');
    expect(capaFila.animaciones.length).toBe(1);
    hoverFila.destroy();

    // fundirSeleccion: anima en 140 ms al cambiar selección, nunca en reducido ni con foco visible de teclado.
    reducido = false;
    const sel = fundirSeleccion(fila as unknown as HTMLElement, false);
    sel.update(true);
    expect(fila.animaciones.length).toBe(1);
    expect(fila.animaciones[0].opciones.duration).toBe(140);
    reducido = true;
    sel.update(false);
    expect(fila.animaciones.length).toBe(1);
    sel.destroy();

    // arcoCuota: en reposo no anima; solo anima al cambiar de valor, y nunca con reducir movimiento.
    reducido = false;
    const arco = new ElementoSimulado('span', doc, 'arco');
    const cuota = arcoCuota(arco as unknown as HTMLElement, 45);
    expect(arco.style.transform).toBe('rotate(45deg)');
    expect(arco.animaciones.length).toBe(0);
    cuota.update(45);
    expect(arco.animaciones.length).toBe(0);
    cuota.update(90);
    expect(arco.style.transform).toBe('rotate(90deg)');
    expect(arco.animaciones.length).toBe(1);
    expect(arco.animaciones[0].opciones.duration).toBe(160);
    reducido = true;
    cuota.update(135);
    expect(arco.style.transform).toBe('rotate(135deg)');
    expect(arco.animaciones.length).toBe(1);
    cuota.destroy();
  });
});
