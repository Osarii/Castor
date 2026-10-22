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
