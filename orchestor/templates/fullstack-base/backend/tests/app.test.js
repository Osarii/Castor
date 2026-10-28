import test from 'node:test';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { createServer, request } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createApp } from '../src/app.js';

async function serve(t) {
  const socketPath = join(process.env.ORCHESTOR_TEST_SOCKET_DIR ?? tmpdir(), `orch-${randomUUID().slice(0, 8)}.sock`);
  const server = createServer(createApp());
  await new Promise((resolve, reject) => { server.once('error', reject); server.listen(socketPath, resolve); });
  t.after(() => new Promise(resolve => server.close(resolve)));
  return socketPath;
}

function get(socketPath, path) {
  return new Promise((resolve, reject) => {
    request({ socketPath, path, method: 'GET' }, res => {
      let body = '';
      res.setEncoding('utf8');
      res.on('data', chunk => body += chunk);
      res.on('end', () => resolve({ status: res.statusCode, data: JSON.parse(body) }));
    }).on('error', reject).end();
  });
}

test('GET /api/health retorna 200 con { ok: true }', async (t) => {
  const res = await get(await serve(t), '/api/health');
  assert.equal(res.status, 200);
  assert.deepEqual(res.data, { ok: true });
});

test('Ruta inexistente retorna 404 con { error }', async (t) => {
  const res = await get(await serve(t), '/api/ruta-inexistente');
  assert.equal(res.status, 404);
  assert.ok(typeof res.data.error === 'string' && res.data.error.length > 0);
});

test('con frontendDist sirve la SPA y deja /api con JSON', async (t) => {
  const { mkdtempSync, writeFileSync, rmSync } = await import('node:fs');
  const dist = mkdtempSync(join(tmpdir(), 'dist-'));
  t.after(() => rmSync(dist, { recursive: true, force: true }));
  writeFileSync(join(dist, 'index.html'), '<!doctype html><title>App</title>');
  const socketPath = join(process.env.ORCHESTOR_TEST_SOCKET_DIR ?? tmpdir(), `orch-${randomUUID().slice(0, 8)}.sock`);
  const server = createServer(createApp(null, { frontendDist: dist }));
  await new Promise((resolve, reject) => { server.once('error', reject); server.listen(socketPath, resolve); });
  t.after(() => new Promise(resolve => server.close(resolve)));
  const pedir = (path) => new Promise((resolve, reject) => {
    request({ socketPath, path, method: 'GET' }, res => {
      let body = '';
      res.setEncoding('utf8');
      res.on('data', chunk => body += chunk);
      res.on('end', () => resolve({ status: res.statusCode, body, tipo: res.headers['content-type'] }));
    }).on('error', reject).end();
  });
  const pagina = await pedir('/tickets/4');
  assert.equal(pagina.status, 200);
  assert.match(pagina.body, /<title>App<\/title>/);
  const api = await pedir('/api/no-existe');
  assert.equal(api.status, 404);
  assert.match(api.tipo, /json/);
});
