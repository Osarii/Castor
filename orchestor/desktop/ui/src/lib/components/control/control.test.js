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

test('Servicios advierte cuando Castor usa otro servidor de modelos', async () => {
  const { default: Inicio } = await import('./Inicio.svelte');
  const { body } = render(Inicio, { props: { model: {
    servicios: {
      motor: { checkpoint: 'abc', agentes_configurados: [] },
      castor: { detalle: 'Castor usa otro servidor de modelos' },
      pc: { ollama: {}, reranker: {} },
    },
    infoMotor: {}, infoCastor: {}, infoPc: {}, proyectos: [], misiones: [], formatearNumero: String,
  } } });
  expect(body).toContain('Castor usa otro servidor de modelos');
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

test('Servicios muestra sección de configuración de Ollama con botones de probar y guardar', async () => {
  const { default: Inicio } = await import('./Inicio.svelte');
  const { body } = render(Inicio, { props: { model: {
    servicios: {
      motor: { checkpoint: 'abc', agentes_configurados: [] }, castor: {},
      pc: { ollama: { disponible: true, url: 'http://100.64.0.10:11434', latencia_ms: 15 }, reranker: { disponible: false } },
    },
    infoMotor: {}, infoCastor: {}, infoPc: {}, proyectos: [], misiones: [], formatearNumero: String,
    urlOllamaInput: 'http://100.64.0.10:11434',
    origenOllama: 'archivo',
    avisoOllamaEntorno: false,
    resultadoPruebaOllama: { disponible: true, latencia_ms: 14.5, version: '0.5.4' },
  } } });
  expect(body).toContain('Servidor de modelos (Ollama)');
  expect(body).toContain('Probar conexión');
  expect(body).toContain('Guardar');
  expect(body).toContain('Archivo de configuración');
  expect(body).toContain('Latencia: 14.5 ms');
  expect(body).toContain('v0.5.4');
});

test('Servicios muestra el ajuste de Castor y su origen', async () => {
  const { default: Inicio } = await import('./Inicio.svelte');
  const { body } = render(Inicio, { props: { model: {
    servicios: { motor: { checkpoint: 'abc', agentes_configurados: [] }, castor: {}, pc: { ollama: {}, reranker: {} } },
    infoMotor: {}, infoCastor: {}, infoPc: {}, proyectos: [], misiones: [], formatearNumero: String,
    urlCastorInput: 'http://100.64.0.10:8080', origenCastor: 'archivo',
    resultadoPruebaCastor: { disponible: true, latencia_ms: 12, version: '1' },
  } } });
  expect(body).toContain('Servidor de Castor');
  expect(body).toContain('Token de Castor');
  expect(body).toContain('type="password"');
  expect(body).toContain('http://100.64.0.10:8080');
  expect(body).toContain('Archivo de configuración');
  expect(body).toContain('Latencia: 12 ms');
});
