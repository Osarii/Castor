import { expect, test } from 'bun:test';
import { tamanoFondo, usarReducida, type ImagenGuardada } from './fondoImagenModelo';
import { prepararImagen } from './fondoImagenPreparacion';

test('Cubrir conserva proporción y resolución física, incluso en retratos y panoramas', () => {
  expect(tamanoFondo({ ancho: 6000, alto: 4000 }, { ancho: 2880, alto: 1800 })).toEqual({ ancho: 2880, alto: 1920 });
  expect(tamanoFondo({ ancho: 4000, alto: 6000 }, { ancho: 2880, alto: 1800 })).toEqual({ ancho: 2880, alto: 4320 });
  expect(tamanoFondo({ ancho: 8000, alto: 2000 }, { ancho: 2880, alto: 1800 })).toEqual({ ancho: 7200, alto: 1800 });
  expect(tamanoFondo({ ancho: 800, alto: 600 }, { ancho: 2880, alto: 1800 })).toEqual({ ancho: 800, alto: 600 });
});

test('Centrar y una pantalla mayor usan el original; Contener reutiliza la copia', () => {
  const imagen = new Blob();
  const registro: ImagenGuardada = { imagen, fija: imagen, reducida: { pixeles: { ancho: 2880, alto: 1920 }, pantalla: { ancho: 2880, alto: 1800 } } };
  expect(usarReducida(registro, 'cubrir', { ancho: 2880, alto: 1800 })).toBe(true);
  expect(usarReducida(registro, 'contener', { ancho: 1440, alto: 900 })).toBe(true);
  expect(usarReducida(registro, 'centrar', { ancho: 1440, alto: 900 })).toBe(false);
  expect(usarReducida(registro, 'cubrir', { ancho: 3840, alto: 2160 })).toBe(false);
  expect(usarReducida({ imagen, fija: imagen }, 'cubrir', { ancho: 1440, alto: 900 })).toBe(false);
});

test('las animaciones guardadas conservan sus bytes sin decodificar ni rasterizar', async () => {
  const gif = new Blob(['GIF89a'], { type: 'image/gif' }), fija = new Blob(['fotograma']);
  expect(await prepararImagen(gif, fija)).toEqual({ imagen: gif, fija, preparada: 1 });
  const apng = new Blob([new Uint8Array(8), new Uint8Array([0, 0, 0, 8]), 'acTL', new Uint8Array(12)], { type: 'image/png' });
  expect((await prepararImagen(apng)).imagen).toBe(apng);
  const webp = new Blob(['RIFF', new Uint8Array(4), 'WEBP', 'ANIM', new Uint8Array(8)], { type: 'image/webp' });
  expect((await prepararImagen(webp)).imagen).toBe(webp);
});

test('preparación acota la copia, conserva el original y libera bitmap/canvas también al fallar', async () => {
  const claves = ['window', 'screen', 'innerWidth', 'innerHeight', 'document', 'createImageBitmap'];
  const previos = claves.map(k => Object.getOwnPropertyDescriptor(globalThis, k));
  let cerrado = 0, fallo = false, grande = false;
  let ancho = 6000, alto = 4000, destino = [2880, 1920];
  const canvas = { width: 0, height: 0,
    getContext: () => fallo ? null : { drawImage: (_: unknown, _x: number, _y: number, w: number, h: number) => expect([w, h]).toEqual(destino) },
    toBlob: (cb: (b: Blob) => void) => cb(new Blob([new Uint8Array(grande ? 200 : 10)], { type: 'image/png' })),
  };
  const valores = [{ devicePixelRatio: 2 }, { width: 1440, height: 900 }, 1200, 800,
    { createElement: () => canvas }, async () => ({ width: ancho, height: alto, close: () => cerrado++ })];
  claves.forEach((k, i) => Object.defineProperty(globalThis, k, { configurable: true, value: valores[i] }));
  try {
    const imagen = new Blob([new Uint8Array(100)], { type: 'image/jpeg' });
    const preparada = await prepararImagen(imagen);
    expect(preparada.imagen).toBe(imagen);
    expect(preparada.fija.size).toBeLessThan(imagen.size);
    expect(preparada.reducida?.pixeles).toEqual({ ancho: 2880, alto: 1920 });
    expect(canvas.width).toBe(0);
    grande = true;
    expect((await prepararImagen(imagen)).reducida).toBeUndefined();
    fallo = true;
    await expect(prepararImagen(imagen)).rejects.toThrow('No se pudo preparar');
    expect(cerrado).toBe(3);
    expect(canvas.height).toBe(0);
    expect(imagen.size).toBe(100);
    fallo = grande = false; ancho = 4000; alto = 3000; destino = [2880, 2160];
    expect((await prepararImagen(imagen)).reducida?.pixeles).toEqual({ ancho: 2880, alto: 2160 });
    ancho = 1000; alto = 500; destino = [1000, 500];
    const gif = new Blob(['GIF89a'], { type: 'image/gif' });
    const animada = await prepararImagen(gif);
    expect(animada.imagen).toBe(gif);
    expect(animada.fija).not.toBe(gif);
    expect(animada.reducida).toBeUndefined();
    ancho = 8000; alto = 4000;
    await expect(prepararImagen(gif)).rejects.toThrow('16 megapíxeles');
    expect(cerrado).toBe(6);
  } finally {
    claves.forEach((k, i) => { if (previos[i]) Object.defineProperty(globalThis, k, previos[i]!); else Reflect.deleteProperty(globalThis, k); });
  }
});
