import { expect, test } from 'bun:test';

const fuente = await Bun.file(new URL('./tema.svelte.ts', import.meta.url)).text();
const codigo = new Bun.Transpiler({ loader: 'ts' }).transformSync(
  fuente.replace(/^import .*$/gm, '').replaceAll('export ', ''),
);

test('el tema cambia al instante, actualiza el color de la ventana y conserva la preferencia', () => {
  const raiz = { dataset: { theme: 'dark' } };
  const meta = { content: '' };
  const document = {
    documentElement: raiz, querySelectorAll: () => [meta],
    startViewTransition: () => { throw new Error('El tema debe cambiar de inmediato'); },
  };
  const guardar = new Map([['castor-tema', 'dark']]);
  const crear = new Function('document', 'localStorage', '$state', 'flushSync', 'getComputedStyle', `${codigo}; return { tema, cambiarTema };`);
  const { cambiarTema, tema } = crear(document, {
    getItem: (clave: string) => guardar.get(clave),
    setItem: (clave: string, valor: string) => guardar.set(clave, valor),
  }, (valor: unknown) => valor, () => {}, () => ({ getPropertyValue: () => raiz.dataset.theme === 'light' ? '#f4f2ee' : '#191a1b' }));
  cambiarTema();
  expect([tema.actual, raiz.dataset.theme, guardar.get('castor-tema'), meta.content]).toEqual(['light', 'light', 'light', '#f4f2ee']);
  cambiarTema();
  expect([tema.actual, raiz.dataset.theme, guardar.get('castor-tema'), meta.content]).toEqual(['dark', 'dark', 'dark', '#191a1b']);
});
