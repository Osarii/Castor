import { expect, test } from 'bun:test';
import { sinSolapar, sondear } from './sondeo';

test('restaurar un panel comparte el pedido pendiente y permite reintentar tras un fallo', async () => {
  let llamadas = 0;
  let rechazar!: (e: Error) => void;
  const leer = sinSolapar(() => {
    llamadas++;
    return new Promise<void>((_, reject) => rechazar = reject);
  });
  const primera = leer();
  expect(leer()).toBe(primera);
  await Promise.resolve();
  expect(llamadas).toBe(1);
  rechazar(new Error('Fallo transitorio'));
  await expect(primera).rejects.toThrow('Fallo transitorio');
  const segunda = leer();
  expect(segunda).not.toBe(primera);
  await Promise.resolve();
  expect(llamadas).toBe(2);
  rechazar(new Error('Segundo fallo'));
  await expect(segunda).rejects.toThrow('Segundo fallo');
});

test('pausa oculta, reanuda sin solapar y limpia incluso con un pedido pendiente', async () => {
  const anterior = Object.getOwnPropertyDescriptor(globalThis, 'document');
  const doc = Object.assign(new EventTarget(), { hidden: true });
  Object.defineProperty(globalThis, 'document', { configurable: true, value: doc });
  let llamadas = 0;
  let terminar: () => void = () => {};
  const detener = sondear(() => {
    llamadas++;
    return new Promise<void>(resolve => terminar = resolve);
  }, 5);
  try {
    expect(llamadas).toBe(0);
    doc.hidden = false;
    doc.dispatchEvent(new Event('visibilitychange'));
    expect(llamadas).toBe(1);
    doc.hidden = true;
    doc.dispatchEvent(new Event('visibilitychange'));
    doc.hidden = false;
    doc.dispatchEvent(new Event('visibilitychange'));
    expect(llamadas).toBe(1);
    terminar();
    await Bun.sleep(20);
    expect(llamadas).toBe(2);
    detener();
    terminar();
    doc.dispatchEvent(new Event('visibilitychange'));
    await Bun.sleep(20);
    expect(llamadas).toBe(2);
  } finally {
    detener();
    if (anterior) Object.defineProperty(globalThis, 'document', anterior);
    else Reflect.deleteProperty(globalThis, 'document');
  }
});

test('un fallo permite reintentar, pero no deja un temporizador al ocultarse', async () => {
  const anterior = Object.getOwnPropertyDescriptor(globalThis, 'document');
  const doc = Object.assign(new EventTarget(), { hidden: false });
  Object.defineProperty(globalThis, 'document', { configurable: true, value: doc });
  let llamadas = 0;
  let listo: () => void = () => {};
  const segunda = new Promise<void>(resolve => listo = resolve);
  const detener = sondear(async () => {
    llamadas++;
    if (llamadas === 1) throw new Error('Fallo transitorio');
    doc.hidden = true;
    doc.dispatchEvent(new Event('visibilitychange'));
    listo();
  }, 5, false);
  try {
    expect(llamadas).toBe(0);
    await segunda;
    await Bun.sleep(20);
    expect(llamadas).toBe(2);
  } finally {
    detener();
    if (anterior) Object.defineProperty(globalThis, 'document', anterior);
    else Reflect.deleteProperty(globalThis, 'document');
  }
});

test('el sondeo de la barra de menú puede empezar con la ventana oculta', () => {
  const previo = Object.getOwnPropertyDescriptor(globalThis, 'document');
  Object.defineProperty(globalThis, 'document', { configurable: true, value: Object.assign(new EventTarget(), { hidden: true }) });
  let llamadas = 0;
  const detener = sondear(() => llamadas++, 1000, true, true);
  try { expect(llamadas).toBe(1); }
  finally {
    detener();
    if (previo) Object.defineProperty(globalThis, 'document', previo);
    else Reflect.deleteProperty(globalThis, 'document');
  }
});
