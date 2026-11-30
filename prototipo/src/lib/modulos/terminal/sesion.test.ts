import { expect, mock, spyOn, test } from 'bun:test';
import * as servicioTerminal from './servicio';

// Solo el adaptador gráfico se sustituye: se ejecutan la sesión y el sondeador reales.
mock.module('@xterm/xterm', () => ({ Terminal: class {
  cols = 80; rows = 24; options = {};
  loadAddon() {} open() {} attachCustomKeyEventHandler() {} focus() {} dispose() {}
  onData() { return { dispose() {} }; }
  write(_bytes: Uint8Array, terminar: () => void) { terminar(); }
} }));
mock.module('@xterm/addon-fit', () => ({ FitAddon: class { proposeDimensions() { return undefined; } } }));
const { montarSesion } = await import('./sesion');

test('terminal oculta pausa lecturas, restaura sin solapar y cerrar libera la sesión', async () => {
  const doc = Object.assign(new EventTarget(), { hidden: false, documentElement: {} });
  const anteriores = new Map<string, PropertyDescriptor | undefined>();
  const entorno: Record<string, unknown> = {
    document: doc, window: {},
    getComputedStyle: () => ({ fontSize: '14px', getPropertyValue: () => '#000' }),
    requestAnimationFrame: () => 1, cancelAnimationFrame: () => {},
    MutationObserver: class { observe() {} disconnect() {} },
    ResizeObserver: class { observe() {} disconnect() {} },
  };
  for (const [clave, valor] of Object.entries(entorno)) {
    anteriores.set(clave, Object.getOwnPropertyDescriptor(globalThis, clave));
    Object.defineProperty(globalThis, clave, { configurable: true, value: valor });
  }
  let lecturas = 0, cierres = 0, abiertas = 0, finalizadas = 0;
  let resolver: ((salida: { bytes: number[]; fin: boolean }) => void) | undefined;
  const errores: string[] = [];
  const servicio = {
    abrir: async () => ({ id: 'sesion', titulo: 'Terminal', carpeta: '/proyecto', cli: null }),
    leer: async () => {
      lecturas++;
      return new Promise<{ bytes: number[]; fin: boolean }>(resolve => { resolver = resolve; });
    },
    cerrar: async () => { cierres++; },
    escribir: async () => {}, redimensionar: async () => {},
  };
  const espias = [
    spyOn(servicioTerminal, 'abrir').mockImplementation(servicio.abrir),
    spyOn(servicioTerminal, 'leer').mockImplementation(servicio.leer),
    spyOn(servicioTerminal, 'cerrar').mockImplementation(servicio.cerrar),
    spyOn(servicioTerminal, 'escribir').mockImplementation(servicio.escribir),
    spyOn(servicioTerminal, 'redimensionar').mockImplementation(servicio.redimensionar),
  ];
  const sesion = montarSesion(Object.assign(new EventTarget(), { clientWidth: 100, clientHeight: 100 }) as unknown as HTMLDivElement,
    { clave: 'solicitud', repo: '/proyecto' }, {
      alAbrir: () => abiertas++, alError: e => errores.push(e), alFinalizar: () => finalizadas++,
    });
  try {
    await Bun.sleep(10);
    expect(abiertas).toBe(1); expect(lecturas).toBe(0);
    sesion.actualizarVisibilidad(true);
    await Bun.sleep(10);
    expect(lecturas).toBe(1);
    sesion.actualizarVisibilidad(false);
    sesion.actualizarVisibilidad(true);
    await Bun.sleep(10);
    expect(lecturas).toBe(1);
    sesion.actualizarVisibilidad(false);
    resolver!({ bytes: [65], fin: false });
    await Bun.sleep(80);
    expect(lecturas).toBe(1); expect(cierres).toBe(0);
    sesion.actualizarVisibilidad(true);
    await Bun.sleep(10);
    expect(lecturas).toBe(2);
    doc.hidden = true; doc.dispatchEvent(new Event('visibilitychange'));
    resolver!({ bytes: [], fin: false });
    await Bun.sleep(80);
    expect(lecturas).toBe(2);
    doc.hidden = false; doc.dispatchEvent(new Event('visibilitychange'));
    await Bun.sleep(10);
    expect(lecturas).toBe(3);
    resolver!({ bytes: [], fin: true });
    await Bun.sleep(80);
    expect(finalizadas).toBe(1); expect(cierres).toBe(1); expect(lecturas).toBe(3);
    expect(errores).toEqual([]);
  } finally {
    sesion.destruir();
    for (const espia of espias) espia.mockRestore();
    for (const [clave, descriptor] of anteriores) {
      if (descriptor) Object.defineProperty(globalThis, clave, descriptor);
      else Reflect.deleteProperty(globalThis, clave);
    }
  }
});
