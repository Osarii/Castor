import { expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';
import { compile } from 'svelte/compiler';
import { render } from 'svelte/server';

function compilarServidor(file) {
  const { js } = compile(readFileSync(file, 'utf8'), { generate: 'server', filename: file.pathname });
  const code = js.code.replace(/(['"])(\.\.?\/[^'"]+\.svelte|\.\.\/\.\.\/api\.js)\1/g, (_, __, ruta) => {
    const dependencia = new URL(ruta, file);
    return JSON.stringify(ruta.endsWith('.svelte') ? compilarServidor(dependencia) : dependencia.href);
  });
  return `data:text/javascript;base64,${Buffer.from(code).toString('base64')}`;
}

test('objetivos explica autorización y pausa antes de ejecutar', async () => {
  const file = new URL('./Objetivos.svelte', import.meta.url);
  const mod = await import(compilarServidor(file));
  const html = render(mod.default).body;
  expect(html).toContain('Trabajo persistente');
  expect(html).toContain('Guardar objetivo en pausa');
  expect(html).toContain('El servicio debe permanecer encendido');
  expect(html).toContain('No hay objetivos persistentes guardados');
});
