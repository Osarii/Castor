import test from 'node:test';
import assert from 'node:assert/strict';
import { createApp } from '../src/app.js';

test('GET /api/health retorna 200 con { ok: true }', async (t) => {
  const app = createApp();
  const server = app.listen(0);
  t.after(() => new Promise((resolve) => server.close(resolve)));

  const { port } = server.address();
  const res = await fetch(`http://127.0.0.1:${port}/api/health`);
  assert.equal(res.status, 200);
  const data = await res.json();
  assert.deepEqual(data, { ok: true });
});

test('Ruta inexistente retorna 404 con { error }', async (t) => {
  const app = createApp();
  const server = app.listen(0);
  t.after(() => new Promise((resolve) => server.close(resolve)));

  const { port } = server.address();
  const res = await fetch(`http://127.0.0.1:${port}/api/ruta-inexistente`);
  assert.equal(res.status, 404);
  const data = await res.json();
  assert.ok(typeof data.error === 'string' && data.error.length > 0);
});
