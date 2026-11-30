import { expect, test } from 'bun:test';
import { compile } from 'svelte/compiler';
import { render } from 'svelte/server';

// Renderiza el componente real sin un navegador ni solicitudes de favicon.
const fuente = await Bun.file(new URL('./Pestanas.svelte', import.meta.url)).text();
const codigo = compile(fuente, { generate: 'server' }).js.code
  .replace("import Icono from '$lib/ui/Icono.svelte';", 'const Icono = () => {};')
  .replace(/^import .*;$/gm, '')
  .replace('export default function', 'return function');
const Pestanas = new Function('$', codigo)(await import(import.meta.resolve('svelte/internal/server')));
const base = {
  tabs: [{ id: 'a', title: 'Proyecto <local>', url: 'http://localhost:5199', active: true },
    { id: 'b', title: '', url: 'http://localhost:5200', active: false }],
  ocupado: false, limite: 12, puedeCrear: true,
  alAbrir() {}, alCerrar() {}, alCrear() {},
};
function botones(props = {}) {
  return [...render(Pestanas, { props: { ...base, ...props } }).body.matchAll(/<button\b((?:"[^"]*"|'[^']*'|[^>])*)>/g)].map(m => m[1]);
}

test('pestañas con nombre accesible, selección y título vacío; escapa contenido externo', () => {
  const html = render(Pestanas, { props: base }).body;
  expect(html).toContain('Proyecto &lt;local>');
  expect(html).not.toContain('Proyecto <local>');
  expect(html).toContain('Abrir pestaña http://localhost:5200');
  expect(html.match(/aria-current="page"/g)).toHaveLength(1);
  expect(botones().filter(b => /Cerrar pestaña/.test(b))).toHaveLength(2);
});

test('mantiene límites y bloqueo de acciones sin bloquear la contracción', () => {
  for (const props of [{ puedeCrear: false }, { limite: 2 }, { ocupado: true }]) {
    const lista = botones(props);
    expect(lista.find(b => b.includes('Duplicar pestaña actual'))).toContain('disabled');
    expect(lista.find(b => b.includes('Contraer pestañas'))).not.toContain('disabled');
  }
  expect(botones({ ocupado: true }).filter(b => b.includes('disabled'))).toHaveLength(5);
  expect(botones({ puedeCerrar: false }).filter(b => b.includes('Cerrar pestaña')).every(b => b.includes('disabled'))).toBe(true);
});
