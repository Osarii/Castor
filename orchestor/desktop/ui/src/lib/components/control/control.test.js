import { expect, test } from 'bun:test';
import { plugin } from 'bun';
import { compile } from 'svelte/compiler';
import { render } from 'svelte/server';

plugin({
  name: 'svelte-ssr-test',
  setup(build) {
    build.onLoad({ filter: /\.svelte$/ }, async ({ path }) => ({
      contents: compile(await Bun.file(path).text(), { filename: path, generate: 'server' }).js.code,
      loader: 'js',
    }));
  },
});

test('Servicios conserva latencias reales tras separar Mission Control', async () => {
  const { default: Inicio } = await import('./Inicio.svelte');
  const { body } = render(Inicio, { props: { model: {
    servicios: {
      motor: { checkpoint: 'abc', agentes_configurados: [] },
      castor: {},
      pc: { ollama: { disponible: true, latencia_ms: 12.4 }, reranker: { disponible: true, latencia_ms: 8.7 } },
    },
    infoMotor: {}, infoCastor: {}, infoPc: {}, proyectos: [], misiones: [],
    formatearNumero: String,
  } } });
  expect(body).toContain('(12 ms)');
  expect(body).toContain('(9 ms)');
  expect(body).toContain('Encender puente');
});

test('Servicios oculta latencias de la PC sin respuesta', async () => {
  const { default: Inicio } = await import('./Inicio.svelte');
  const { body } = render(Inicio, { props: { model: {
    servicios: {
      motor: { checkpoint: 'abc', agentes_configurados: [] }, castor: {},
      pc: { ollama: { disponible: false, latencia_ms: 715 }, reranker: { disponible: false, latencia_ms: 0 } },
    },
    infoMotor: {}, infoCastor: {}, infoPc: {}, proyectos: [], misiones: [], formatearNumero: String,
  } } });
  expect(body).toContain('Sin respuesta');
  expect(body).not.toContain('(715 ms)');
  expect(body).not.toContain('(0 ms)');
});
