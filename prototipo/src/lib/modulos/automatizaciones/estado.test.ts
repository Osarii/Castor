import { expect, test } from 'bun:test';
import { iniciarAutomatizaciones } from './estado';

test('no lee ni programa automatizaciones ocultas y limpia los eventos al desmontar', async () => {
  const doc = Object.assign(new EventTarget(), { hidden: true });
  const ventana = new EventTarget();
  let lecturas = 0;
  const anteriores = new Map<string, PropertyDescriptor | undefined>();
  const entorno = {
    document: doc, window: ventana,
    navigator: { locks: { request: (_clave: string, fn: () => unknown) => fn() } },
    localStorage: { getItem: () => { lecturas++; return '[]'; } },
  };
  for (const [clave, valor] of Object.entries(entorno)) {
    anteriores.set(clave, Object.getOwnPropertyDescriptor(globalThis, clave));
    Object.defineProperty(globalThis, clave, { configurable: true, value: valor });
  }
  const detener = iniciarAutomatizaciones();
  try {
    await Bun.sleep(0); expect(lecturas).toBe(0);
    doc.hidden = false; doc.dispatchEvent(new Event('visibilitychange'));
    await Bun.sleep(0); expect(lecturas).toBe(1);
    doc.hidden = true; doc.dispatchEvent(new Event('visibilitychange'));
    ventana.dispatchEvent(new Event('focus'));
    await Bun.sleep(0); expect(lecturas).toBe(1);
    detener();
    doc.hidden = false; doc.dispatchEvent(new Event('visibilitychange'));
    ventana.dispatchEvent(new Event('focus'));
    await Bun.sleep(0); expect(lecturas).toBe(1);
  } finally {
    detener();
    for (const [clave, descriptor] of anteriores) {
      if (descriptor) Object.defineProperty(globalThis, clave, descriptor);
      else Reflect.deleteProperty(globalThis, clave);
    }
  }
});
