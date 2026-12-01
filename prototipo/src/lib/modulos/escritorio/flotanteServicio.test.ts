import { expect, test } from 'bun:test';
import { seguirCapsula, entrarFlotante, esperarSalida } from './flotanteServicio';

test('la webview espera la salida y una salida vieja nunca retira la protección de una reapertura', async () => {
  for (const cancelar of [false, true]) {
    let terminar!: () => void, finales = 0;
    const finished = new Promise<void>(r => terminar = r);
    const capa = { getAnimations: () => [{ finished }] } as unknown as HTMLElement;
    const invalidar = esperarSalida(capa, () => finales++);
    await Bun.sleep(0); expect(finales).toBe(0);
    if (cancelar) invalidar();
    terminar(); await Bun.sleep(0);
    expect(finales).toBe(cancelar ? 0 : 1);
  }
  // Movimiento reducido, abrir/cerrar antes de pintar y cancelación de una transición.
  for (const cancelar of [false, true]) {
    let finales = 0;
    esperarSalida({ getAnimations: () => cancelar ? [{ finished: Promise.reject(new Error('cancelada')) }] : [] } as unknown as HTMLElement, () => finales++);
    await Bun.sleep(0); expect(finales).toBe(1);
  }
});

test('ancla al borde de la cápsula, limita el ancho y solo mide cambios de geometría', () => {
  const originales = new Map<string, PropertyDescriptor | undefined>();
  const sustituir = (k: string, value: unknown) => {
    originales.set(k, Object.getOwnPropertyDescriptor(globalThis, k));
    Object.defineProperty(globalThis, k, { configurable: true, value });
  };
  const eventos = new Map<string, (e: Event) => void>();
  const observados: unknown[] = [];
  let lecturas = 0, mostrado = 0, desconectado = false, cambio!: () => void;
  let rect = { left: 700, top: 650, width: 300 };
  const capsula = { getBoundingClientRect: () => { lecturas++; return rect; } };
  const barra = {};
  const ancla = { parentElement: capsula, closest: () => barra } as unknown as HTMLElement;
  const capa = { style: {}, showPopover: () => mostrado++ } as unknown as HTMLElement;
  class Elemento { constructor(private contiene = false) {} contains() { return this.contiene; } }
  try {
    sustituir('innerWidth', 800); sustituir('innerHeight', 720); sustituir('Element', Elemento);
    sustituir('window', {
      addEventListener: (k: string, f: (e: Event) => void) => eventos.set(k, f),
      removeEventListener: (k: string) => eventos.delete(k),
    });
    sustituir('ResizeObserver', class {
      constructor(f: () => void) { cambio = f; }
      observe(e: unknown) { observados.push(e); }
      disconnect() { desconectado = true; }
    });
    const detener = seguirCapsula(ancla, capa);
    expect(observados).toEqual([barra, capsula]);
    expect(mostrado).toBe(1);
    expect([capa.style.left, capa.style.bottom, capa.style.width, capa.style.maxHeight])
      .toEqual(['492px', '76px', '300px', 'max(0px, calc(100dvh - 84px - var(--borde-barra-superior,72px)))']);
    expect(lecturas).toBe(1);
    // Desplazar el contenido flotante no vuelve a medir la barra.
    eventos.get('scroll')!({ target: new Elemento() } as unknown as Event);
    expect(lecturas).toBe(1);
    eventos.get('scroll')!({ target: new Elemento(true) } as unknown as Event);
    expect(lecturas).toBe(2);
    rect = { left: 0, top: 500, width: 1000 }; cambio();
    expect(capa.style.width).toBe('784px'); expect(capa.style.left).toBe('8px');
    expect(capa.style.bottom).toBe('226px');
    detener(); expect(desconectado).toBe(true); expect(eventos.size).toBe(0);
  } finally {
    for (const [k, descriptor] of originales) {
      if (descriptor) Object.defineProperty(globalThis, k, descriptor); else Reflect.deleteProperty(globalThis, k);
    }
  }
});

test('las flechas entran al contenido abierto y Tab conserva su recorrido nativo', () => {
  const original = Object.getOwnPropertyDescriptor(globalThis, 'document');
  let focos = 0, prevenidos = 0;
  Object.defineProperty(globalThis, 'document', { configurable: true, value: {
    getElementById: () => ({ querySelector: () => ({ focus: () => focos++ }) }),
  } });
  try {
    for (const abierta of [false, true]) for (const key of ['ArrowUp', 'ArrowDown', 'Tab']) {
      entrarFlotante({ key, preventDefault: () => prevenidos++ } as unknown as KeyboardEvent, abierta, 'contenido');
    }
    expect(focos).toBe(2); expect(prevenidos).toBe(2);
  } finally {
    if (original) Object.defineProperty(globalThis, 'document', original); else Reflect.deleteProperty(globalThis, 'document');
  }
});
