import { expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { compile } from 'svelte/compiler';
import { render } from 'svelte/server';

test('objetivos explica autorización y pausa antes de ejecutar', async () => {
  const file = new URL('./Objetivos.svelte', import.meta.url);
  const { js } = compile(readFileSync(file, 'utf8'), { generate: 'server', filename: file.pathname });
  const code = js.code.replace(/(['"])\.\.\/\.\.\/api\.js\1/, JSON.stringify(new URL('../../api.js', file).href));
  const mod = await import(`data:text/javascript;base64,${Buffer.from(code).toString('base64')}`);
  const html = render(mod.default).body;
  expect(html).toContain('Trabajo persistente');
  expect(html).toContain('Guardar objetivo en pausa');
  expect(html).toContain('El servicio debe permanecer encendido');
  expect(html).toContain('No hay objetivos persistentes guardados');
});
