import { expect, test } from 'bun:test';
import { crearUrlsFondo, liberarUrlsFondo } from './imagenesFondo';

test('la foto comparte recurso al pausarse y se libera al descartarla', async () => {
  const imagen = new Blob(['foto'], { type: 'image/png' });
  const { url, quieto } = crearUrlsFondo(imagen, imagen);
  expect(quieto).toBe(url);
  expect(await (await fetch(url)).text()).toBe('foto');
  liberarUrlsFondo(url, quieto);
  await expect(fetch(url)).rejects.toThrow();
});

test('el GIF conserva su fotograma independiente y libera ambos recursos', async () => {
  const { url, quieto } = crearUrlsFondo(new Blob(['animado']), new Blob(['quieto']));
  expect(quieto).not.toBe(url);
  expect(await (await fetch(url)).text()).toBe('animado');
  expect(await (await fetch(quieto)).text()).toBe('quieto');
  liberarUrlsFondo(url, quieto);
  await expect(fetch(url)).rejects.toThrow();
  await expect(fetch(quieto)).rejects.toThrow();
  expect(() => liberarUrlsFondo('', '')).not.toThrow();
});
