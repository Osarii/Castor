import { expect, test } from 'bun:test';
import { parse } from 'svelte/compiler';
import { fileURLToPath } from 'node:url';

test('diálogos y menús HTML tienen entrada/salida y los details comparten la acción nativa', async () => {
  const raiz = fileURLToPath(new URL('../../', import.meta.url));
  const faltantes:string[] = [];
  let superficies = 0, plegables = 0;
  for await (const archivo of new Bun.Glob('**/*.svelte').scan(raiz)) {
    if (/EntradaAsistente/.test(archivo)) continue;
    const fuente = await Bun.file(`${raiz}/${archivo}`).text();
    const ast = parse(fuente, { modern:true });
    function visitar(valor:unknown) {
      if (!valor || typeof valor !== 'object') return;
      if (Array.isArray(valor)) { valor.forEach(visitar); return; }
      const n = valor as Record<string,any>;
      if (n.type === 'RegularElement') {
        const rol = n.attributes.find((a:any) => a.type === 'Attribute' && a.name === 'role')?.value?.[0]?.data;
        if (rol === 'dialog' || rol === 'menu' || n.name === 'dialog') {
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

test('controles propios y summaries comparten respuesta sin transformar velos ni estados ARIA en reposo', async () => {
  const css = await Bun.file(new URL('../../app.css', import.meta.url)).text();
  const respuesta = css.slice(css.indexOf('/* Respuesta transitoria:'));
  expect(respuesta).toContain(':root:root :is(button,summary)');
  expect(respuesta).toContain('[data-superficie-cierre],.fuera,.fondo');
  expect(respuesta).toContain(':where(.terminal-panel .pantalla, .internet .pagina)');
  expect(respuesta).not.toContain(':where(.terminal-panel, .internet, .sin-movimiento)');
  expect(respuesta).toContain('(hover:hover) and (pointer:fine)');
  expect(respuesta).toContain('(prefers-reduced-motion:reduce)');
  expect(respuesta).toContain("[data-estimulacion='reducida']");
  expect(respuesta).not.toMatch(/aria-(?:expanded|pressed|selected|current)/);
});

test('las cuotas usan superficies opacas y el índice conserva modal y cierre por Escape', async () => {
  const leer = (ruta:string) => Bun.file(new URL(ruta, import.meta.url)).text();
  const uso = await leer('../shell/UsoIa.svelte');
  const cuotas = await leer('../modulos/cuotas/PanelCuotas.svelte');
  const cristal = await leer('./glass.css');
  expect(uso).toMatch(/\.detalle\{[^}]*background:var\(--panel\)/);
  expect(cuotas).toMatch(/section \{[^}]*background:var\(--panel\)/);
  expect(cristal).not.toMatch(/--cuotas-(fondo|tarjeta)/);
  expect(uso).toContain('transition:suave|global');
  const trabajos = await leer('../modulos/trabajos/Trabajos.svelte');
  expect(trabajos).toContain('use:modalNativo transition:suave|global');
  expect(trabajos).toContain('oncancel={(e) => { e.preventDefault(); indiceAbierto = false; }}');
  expect(trabajos).not.toContain('dialogo?.close()');
});
