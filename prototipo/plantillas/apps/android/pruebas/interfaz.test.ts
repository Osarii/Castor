import { expect, test } from 'bun:test';

test('declara una interfaz adaptable y un punto de montaje', async () => {
  const html = await Bun.file(new URL('../index.html', import.meta.url)).text();
  expect(html).toContain('viewport-fit=cover');
  expect(html).toContain('<div id="app"></div>');
});
