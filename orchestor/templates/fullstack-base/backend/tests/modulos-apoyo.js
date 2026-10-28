// Apoyo para las pruebas de módulos del catálogo: levanta la app con los módulos pedidos
// en un socket Unix (nunca TCP) y devuelve un cliente HTTP simple.
import { randomUUID } from 'node:crypto';
import { createServer, request } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { openDatabase } from '../src/db.js';
import { createApp } from '../src/app.js';
import { cargarModulos, prepararModulos } from '../src/modulos.js';

export async function abrirApp(t, ids) {
  const todos = await cargarModulos();
  const faltan = ids.filter((id) => !todos.some((m) => m.id === id));
  if (faltan.length) throw new Error(`Módulos no instalados: ${faltan.join(', ')}`);
  const necesarios = new Set(ids);
  // Incluye dependencias de los módulos pedidos.
  let creció = true;
  while (creció) {
    creció = false;
    for (const m of todos) {
      if (necesarios.has(m.id)) {
        for (const dep of m.dependencias || []) if (!necesarios.has(dep)) { necesarios.add(dep); creció = true; }
      }
    }
  }
  const modulos = todos.filter((m) => necesarios.has(m.id));
  const db = openDatabase(':memory:');
  prepararModulos(db, modulos, { conDatos: true });
  const socketPath = join(process.env.ORCHESTOR_TEST_SOCKET_DIR ?? tmpdir(), `orch-${randomUUID().slice(0, 8)}.sock`);
  const server = createServer(createApp(db, { modulos }));
  await new Promise((resolve, reject) => { server.once('error', reject); server.listen(socketPath, resolve); });
  t.after(() => new Promise((resolve) => server.close(resolve)));

  const api = (method, path, body, token) => new Promise((resolve, reject) => {
    const headers = { 'content-type': 'application/json', ...(token ? { authorization: `Bearer ${token}` } : {}) };
    const req = request({ socketPath, path, method, headers }, (res) => {
      let texto = '';
      res.setEncoding('utf8');
      res.on('data', (c) => { texto += c; });
      res.on('end', () => {
        const json = res.headers['content-type']?.includes('json') && texto ? JSON.parse(texto) : texto;
        resolve({ status: res.statusCode, data: json, headers: res.headers });
      });
    });
    req.on('error', reject);
    if (body !== undefined) req.write(JSON.stringify(body));
    req.end();
  });
  const entrar = async (correo, clave) => (await api('POST', '/api/auth/login', { correo, clave })).data.token;
  return { db, api, entrar };
}
