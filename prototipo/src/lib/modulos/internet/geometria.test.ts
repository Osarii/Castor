import { expect, test } from 'bun:test';
import { areaWeb, seguirVista } from './geometria';

test('la vista nativa usa el rectángulo transformado en píxeles lógicos', () => {
  const rect = { x: 23.5, y: 89, width: 700, height: 450 };
  expect(areaWeb(rect, 1024, 768)).toEqual(rect);
});
test('oculta vistas vacías o recortadas para no desplazar sus eventos', () => {
  for (const rect of [
    { x: NaN, y: 0, width: 20, height: 20 },
    { x: -1, y: 0, width: 20, height: 20 },
    { x: 0, y: 0, width: 0, height: 20 },
    { x: 1000, y: 0, width: 40, height: 20 },
  ]) expect(areaWeb(rect, 1024, 768)).toBeNull();
});

test('WebKit sin popover no lanza y el menú visible oculta la webview', () => {
  const originales = new Map<string, PropertyDescriptor | undefined>();
  const sustituir = (k: string, value: unknown) => {
    originales.set(k, Object.getOwnPropertyDescriptor(globalThis, k));
    Object.defineProperty(globalThis, k, { configurable: true, writable: true, value });
  };
  let medir!: FrameRequestCallback, menu = false, oculta = false, inerte = false, acordeon = false, cuadros = 0;
  let soportaPopover = false, portal = false, seccionEnMovimiento = false;
  let mutar!: MutationCallback;
  const escuchas = new Map<string, EventListener>();
  const eventos = { addEventListener(tipo: string, f: EventListener) { escuchas.set(tipo, f); }, removeEventListener(tipo: string) { escuchas.delete(tipo); } };
  const doc = { ...eventos, body: {}, hidden: false, querySelector(s: string) {
    if (s.includes(':popover-open')) {
      if (!soportaPopover) throw new SyntaxError('Selector no soportado');
      expect(s).toContain(':not([data-acordeon])');
      return portal ? {} : null;
    }
    return (s.includes('.velo-menu') && s.includes('.popover-vista[open]') && menu) || (s.includes('[data-superpuesta]') && acordeon) ? {} : null;
  } };
  const observador = class { constructor(f: MutationCallback) { mutar = f; } observe() {} disconnect() {} };
  const tamano = class { observe() {} disconnect() {} };
  class Elemento {
    contains() { return false; }
    matches() { return false; }
    closest(selector: string) {
      return ((selector.includes('[inert]') && inerte) || (selector.includes('[data-seccion-en-movimiento]') && seccionEnMovimiento)) ? {} : null;
    }
    querySelector() { return null; }
    getBoundingClientRect() { return rect; }
    checkVisibility() { return !oculta; }
  }
  const rect = { x: 0, y: 0, width: 100, height: 100 };
  let area: unknown;
  try {
    for (const [k, v] of Object.entries({ document: doc, window: eventos, innerWidth: 500, innerHeight: 500,
      CSS: { supports: () => soportaPopover }, Element: Elemento, MutationObserver: observador, ResizeObserver: tamano,
      requestAnimationFrame: (f: FrameRequestCallback) => { cuadros++; medir = f; return 1; }, cancelAnimationFrame() {} })) sustituir(k, v);
    const detener = seguirVista(new Elemento() as unknown as HTMLElement, a => { area = a; });
    try {
      medir(0); expect(area).toEqual(rect);
      seccionEnMovimiento = true; medir(0); expect(area).toBeNull();
      seccionEnMovimiento = false; medir(0); expect(area).toEqual(rect);
      // La superficie nativa se oculta también sin soporte de popover.
      acordeon = true; medir(0); expect(area).toBeNull();
      acordeon = false; medir(0); expect(area).toEqual(rect);
      menu = true; medir(0); expect(area).toBeNull();
      menu = false; oculta = true; medir(0); expect(area).toBeNull();
      oculta = false; inerte = true; medir(0); expect(area).toBeNull();
      inerte = false; medir(0); expect(area).toEqual(rect);
      const anteriores = cuadros;
      mutar([{ type: 'attributes', target: new Elemento() } as unknown as MutationRecord], {} as MutationObserver);
      expect(cuadros).toBe(anteriores);
      // Scroll en un panel ajeno no reprograma la medición.
      escuchas.get('scroll')!({ target: new Elemento() } as unknown as Event);
      expect(cuadros).toBe(anteriores);
      // Scroll en un ancestro del visor sí reprograma la medición.
      const ancestro = new Elemento();
      ancestro.contains = () => true;
      escuchas.get('scroll')!({ target: ancestro } as unknown as Event);
      expect(cuadros).toBe(anteriores + 1);
      doc.hidden = true;
      escuchas.get('visibilitychange')!(new Event('visibilitychange'));
      expect(area).toBeNull();
    } finally { detener(); }
    soportaPopover = true;
    const detenerPopover = seguirVista(new Elemento() as unknown as HTMLElement, a => { area = a; });
    try {
      doc.hidden = false;
      medir(0); expect(area).toEqual(rect);
      acordeon = true; medir(0); expect(area).toBeNull();
      acordeon = false; medir(0); expect(area).toEqual(rect);
      portal = true; medir(0); expect(area).toBeNull();
    } finally { detenerPopover(); }
    expect(escuchas.size).toBe(0);
  } finally {
    for (const [k, descriptor] of originales) {
      if (descriptor) Object.defineProperty(globalThis, k, descriptor); else Reflect.deleteProperty(globalThis, k);
    }
  }
});
