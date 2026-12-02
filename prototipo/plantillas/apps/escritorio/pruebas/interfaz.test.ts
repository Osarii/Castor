import { expect, test } from 'bun:test';

test('declara un punto de montaje para la interfaz', async () => {
  const html = await Bun.file(new URL('../index.html', import.meta.url)).text();
  expect(html).toContain('<div id="app"></div>');
  expect(html).toContain('lang="es"');
});
