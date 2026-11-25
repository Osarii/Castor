import { expect, test } from 'bun:test';
import { readFileSync, readdirSync } from 'node:fs';

const directorio = new URL('../../.github/workflows/', import.meta.url);
function leer(nombre: string): any {
  return Bun.YAML.parse(readFileSync(new URL(nombre, directorio), 'utf8'));
}

test('los workflows tienen sintaxis YAML válida', () => {
  for (const nombre of readdirSync(directorio).filter((n) => n.endsWith('.yml'))) {
    expect(leer(nombre).jobs).toBeDefined();
  }
});

test('publicación serializa plataformas y corridas sin cancelar releases activos', () => {
  const flujo = leer('lanzamiento.yml');
  expect(flujo.jobs['compilar-y-firmar'].strategy['max-parallel']).toBe(1);
  expect(flujo.concurrency.group).toBe('castor-publicacion');
  expect(flujo.concurrency['cancel-in-progress']).toBe(false);
});

test('los workflows revisados restringen el token automático a lectura', () => {
  for (const nombre of ['lanzamiento', 'windows', 'navegador-host', 'seguridad']) {
    expect(leer(`${nombre}.yml`).permissions).toEqual({ contents: 'read' });
  }
});

test('el preparador rechaza versiones que podrían inyectar código', async () => {
  const paso = leer('lanzamiento.yml').jobs['crear-release'].steps.find((s: any) => s.id === 'preparar');
  const AsyncFunction = Object.getPrototypeOf(async () => {}).constructor;
  const ejecutar = new AsyncFunction('process', 'github', 'core', 'console', paso.with.script);
  const github = { rest: { repos: { getReleaseByTag: async () => ({ data: { id: 1, draft: true } }) } } };
  const salida: Record<string, string> = {};
  const core = { setOutput: (clave: string, valor: string) => { salida[clave] = valor; } };
  for (const version of ["0.1.2'; throw 1; //", '0.1.2\nmalicioso', '1.0.0']) {
    await expect(ejecutar({ env: { INPUT_VERSION: version } }, github, core, { log() {} })).rejects.toThrow('formato');
  }
  await ejecutar({ env: { INPUT_VERSION: 'v0.1.9' } }, github, core, { log() {} });
  expect(salida.version).toBe('0.1.9');
  expect(salida.tag_name).toBe('v0.1.9');
});
