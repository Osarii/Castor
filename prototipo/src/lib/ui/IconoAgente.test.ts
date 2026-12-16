import { expect, test } from 'bun:test';
import { compile } from 'svelte/compiler';
import { render } from 'svelte/server';
import { resolverAgenteIcono } from './iconoAgenteModelo';

async function cargarIconoAgenteServidor() {
  const ruta = new URL('./IconoAgente.svelte', import.meta.url);
  const fuente = await Bun.file(ruta).text();
  const { js } = compile(fuente, { generate: 'server', filename: ruta.pathname });
  const rutaModelo = new URL('./iconoAgenteModelo.ts', import.meta.url).href;
  const codigo = js.code.replaceAll('./iconoAgenteModelo', rutaModelo);
  const mod = await import(`data:text/javascript;base64,${Buffer.from(codigo).toString('base64')}`);
  return { componente: mod.default, fuente };
}

test('resuelve agentes conocidos, desconocidos y variaciones de mayúsculas/minúsculas', () => {
  expect(resolverAgenteIcono('codex')).toBe('codex');
  expect(resolverAgenteIcono('claude')).toBe('claude');
  expect(resolverAgenteIcono('agy')).toBe('antigravity');
  expect(resolverAgenteIcono('gravity')).toBe('antigravity');
  expect(resolverAgenteIcono('antigravity')).toBe('antigravity');

  expect(resolverAgenteIcono('CODEX')).toBe('codex');
  expect(resolverAgenteIcono('  ClAuDe  ')).toBe('claude');
  expect(resolverAgenteIcono('Antigravity')).toBe('antigravity');
  expect(resolverAgenteIcono('GRAVITY')).toBe('antigravity');
  expect(resolverAgenteIcono('OpenAI')).toBe('codex');

  expect(resolverAgenteIcono('desconocido')).toBe('generico');
  expect(resolverAgenteIcono('mistral')).toBe('generico');
  expect(resolverAgenteIcono('')).toBe('generico');
  expect(resolverAgenteIcono(null)).toBe('generico');
  expect(resolverAgenteIcono(undefined)).toBe('generico');
});

test('IconoAgente renderiza la silueta correcta para agentes conocidos, desconocidos y con mayúsculas mixtas', async () => {
  const { componente } = await cargarIconoAgenteServidor();

  const codex = render(componente, { props: { agente: 'codex' } }).body;
  const claude = render(componente, { props: { agente: 'claude' } }).body;
  const antigravity = render(componente, { props: { agente: 'agy' } }).body;
  const desconocido = render(componente, { props: { agente: 'proveedor-raro' } }).body;

  expect(codex).toContain('data-agente-icono="codex"');
  expect(claude).toContain('data-agente-icono="claude"');
  expect(antigravity).toContain('data-agente-icono="antigravity"');
  expect(desconocido).toContain('data-agente-icono="generico"');

  // Cada agente tiene su propia silueta SVG decorativa en currentColor
  expect(new Set([codex, claude, antigravity, desconocido]).size).toBe(4);
  for (const html of [codex, claude, antigravity, desconocido]) {
    expect(html).toContain('<svg');
    expect(html).toContain('aria-hidden="true"');
    expect(html).toContain('currentColor');
    expect(html).toContain('width="16"');
    expect(html).toContain('height="16"');
  }

  // Mayúsculas y minúsculas distintas producen el mismo resultado que el nombre canónico
  expect(render(componente, { props: { agente: 'CoDeX' } }).body).toBe(codex);
  expect(render(componente, { props: { agente: 'CLAUDE' } }).body).toBe(claude);
  expect(render(componente, { props: { agente: 'Gravity' } }).body).toBe(antigravity);
  expect(render(componente, { props: { agente: 'ANTIGRAVITY' } }).body).toBe(antigravity);
});

test('IconoAgente cumple el estilo de Quimera, documenta cada marca y se usa en CuotasHoySimple', async () => {
  const { fuente } = await cargarIconoAgenteServidor();

  expect(fuente).not.toMatch(/#[\da-f]{3,8}\b|\brgba?\s*\(|linearGradient|radialGradient|drop-shadow|box-shadow/i);
  expect(fuente).toMatch(/<\/svg>\s*<!--\s*Marca de OpenAI \/ Codex\s*-->/);
  expect(fuente).toMatch(/<\/svg>\s*<!--\s*Marca de Claude \(Anthropic\)\s*-->/);
  expect(fuente).toMatch(/<\/svg>\s*<!--\s*Marca de Google Antigravity\s*-->/);
  expect(fuente).toMatch(/<\/svg>\s*<!--\s*Ícono genérico para proveedor desconocido\s*-->/);

  const cuotasHoy = await Bun.file(new URL('../modulos/hoy/CuotasHoySimple.svelte', import.meta.url)).text();
  expect(cuotasHoy).toContain("import IconoAgente from '$lib/ui/IconoAgente.svelte'");
  expect(cuotasHoy).toContain('<IconoAgente');
});
