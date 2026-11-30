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

test('WebKit sin popover no lanza y el árbol visible oculta la webview', () => {
  const originales = new Map<string, PropertyDescriptor | undefined>();
  const sustituir = (k: string, value: unknown) => {
    originales.set(k, Object.getOwnPropertyDescriptor(globalThis, k));
    Object.defineProperty(globalThis, k, { configurable: true, writable: true, value });
  };
  let medir!: FrameRequestCallback, arbol = false;
  const eventos = { addEventListener() {}, removeEventListener() {} };
  const doc = { ...eventos, body: {}, hidden: false, querySelector(s: string) {
    if (s.includes(':popover-open')) throw new SyntaxError('Selector no soportado');
    return s.includes('aside') && arbol ? {} : null;
  } };
  const observador = class { observe() {} disconnect() {} };
  const rect = { x: 0, y: 0, width: 100, height: 100 };
  let area: unknown;
  try {
    for (const [k, v] of Object.entries({ document: doc, window: eventos, innerWidth: 500, innerHeight: 500,
      CSS: { supports: () => false }, MutationObserver: observador, ResizeObserver: observador,
      requestAnimationFrame: (f: FrameRequestCallback) => { medir = f; return 1; }, cancelAnimationFrame() {} })) sustituir(k, v);
    const detener = seguirVista({ closest: () => null, getBoundingClientRect: () => rect } as unknown as HTMLElement, a => { area = a; });
    try {
      medir(0); expect(area).toEqual(rect);
      arbol = true; medir(0); expect(area).toBeNull();
    } finally { detener(); }
  } finally {
    for (const [k, descriptor] of originales) {
      if (descriptor) Object.defineProperty(globalThis, k, descriptor); else Reflect.deleteProperty(globalThis, k);
    }
  }
});
