import { expect, test } from 'bun:test';
import { parse } from 'svelte/compiler';

test('diálogos y menús HTML tienen entrada/salida y los details comparten la acción nativa', async () => {
  const raiz = new URL('../../', import.meta.url).pathname;
  const faltantes:string[] = [];
  let superficies = 0, plegables = 0;
  for await (const archivo of new Bun.Glob('**/*.svelte').scan(raiz)) {
    if (/EntradaAsistente|\/terminal\//.test(archivo)) continue;
    const fuente = await Bun.file(`${raiz}/${archivo}`).text();
    const ast = parse(fuente, { modern:true });
    function visitar(valor:unknown) {
      if (!valor || typeof valor !== 'object') return;
      if (Array.isArray(valor)) { valor.forEach(visitar); return; }
      const n = valor as Record<string,any>;
      if (n.type === 'RegularElement') {
        const rol = n.attributes.find((a:any) => a.type === 'Attribute' && a.name === 'role')?.value?.[0]?.data;
        if (rol === 'dialog' || rol === 'menu') {
          superficies++;
          if (!n.attributes.some((a:any) => a.type === 'TransitionDirective' && a.intro && a.outro)) faltantes.push(`${archivo}: ${rol}`);
        }
        if (n.name === 'details') {
          plegables++;
          if (!n.attributes.some((a:any) => a.type === 'UseDirective' && a.name === 'plegable')) faltantes.push(`${archivo}: details`);
        }
      }
      for (const [clave,hijo] of Object.entries(n)) if (!['attributes','instance','module','css','metadata'].includes(clave)) visitar(hijo);
    }
    visitar(ast.fragment);
  }
  expect(superficies).toBeGreaterThan(15); expect(plegables).toBeGreaterThan(40);
  expect(faltantes).toEqual([]);
});
