import { expect, test } from 'bun:test';
import { migrarImagen, operarImagen } from './fondoImagenServicio';
import type { ImagenGuardada } from './fondoImagenModelo';

test('migración confirma antes de publicar, conserva el original y no pisa elecciones nuevas ni borrados', async () => {
  const previo = Object.getOwnPropertyDescriptor(globalThis, 'indexedDB');
  const imagen = new Blob(['GIF89a'], { type: 'image/gif' }), fija = new Blob(['fija']);
  const original: ImagenGuardada = { imagen, fija };
  let actual: ImagenGuardada | undefined = original;
  let abortar = false, cierres = 0;
  const db = {
    close: () => cierres++,
    transaction: () => {
      let pendiente = actual;
      const tx = {
        error: new Error('Sin espacio'), oncomplete: () => {}, onabort: () => {}, onerror: () => {},
        objectStore: () => ({
          get: () => {
            const escuchas: (() => void)[] = [];
            const req = { result: actual, onsuccess: () => {}, addEventListener: (_: string, f: () => void) => escuchas.push(f) };
            queueMicrotask(() => {
              req.onsuccess(); escuchas.forEach(f => f());
              queueMicrotask(() => {
                if (abortar) tx.onabort();
                else { actual = pendiente; tx.oncomplete(); }
              });
            });
            return req;
          },
          put: (registro: ImagenGuardada) => { pendiente = registro; return {}; },
        }),
      };
      return tx;
    },
  };
  Object.defineProperty(globalThis, 'indexedDB', { configurable: true, value: { open: () => {
    const req = { result: db, onsuccess: () => {} };
    queueMicrotask(() => req.onsuccess());
    return req;
  } } });
  try {
    const migrada = await migrarImagen(original);
    expect(migrada?.preparada).toBe(1);
    expect(actual).toBe(migrada!);
    expect(actual?.imagen).toBe(imagen);
    expect(actual?.fija).toBe(fija);
    expect(await migrarImagen(original)).toBeNull();
    const nueva: ImagenGuardada = { imagen: new Blob(['nueva']), fija, preparada: 1 };
    actual = nueva;
    expect(await migrarImagen(original)).toBeNull();
    expect(actual).toBe(nueva);
    actual = undefined;
    expect(await migrarImagen(original)).toBeNull();
    expect(actual).toBeUndefined();
    actual = original; abortar = true;
    await expect(migrarImagen(original)).rejects.toThrow('Sin espacio');
    expect(actual).toBe(original);
    expect(cierres).toBe(5);
    await expect(operarImagen('readonly', () => { throw new Error('Lectura fallida'); })).rejects.toThrow('Lectura fallida');
    expect(cierres).toBe(6);
  } finally {
    if (previo) Object.defineProperty(globalThis, 'indexedDB', previo);
    else Reflect.deleteProperty(globalThis, 'indexedDB');
  }
});
