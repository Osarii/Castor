import test from 'node:test';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { createServer, request } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';
import express from 'express';
import { prepararAuth, crearUsuario, rutasAuth, requiereSesion, requiereRol, verificarClave } from '../src/lib/auth.js';
import { prepararHistorial, leerHistorial } from '../src/lib/historial.js';
import { crearFlujo, rutasFlujo } from '../src/lib/estados.js';
import { sinTraslapes } from '../src/lib/agenda.js';
import { crearRecurso } from '../src/lib/recurso.js';
import { crearReporte } from '../src/lib/reportes.js';
import { crearAlertas } from '../src/lib/alertas.js';
import { manejadorErrores, rutaNoEncontrada } from '../src/lib/errores.js';

// App de prueba tipo mesa de ayuda + agenda: usuarios con roles, tickets con flujo, citas sin traslapes.
function baseDeDatos() {
  const db = new DatabaseSync(':memory:');
  db.exec('PRAGMA foreign_keys = ON;');
  prepararAuth(db);
  prepararHistorial(db);
  db.exec(`
    CREATE TABLE tickets (id INTEGER PRIMARY KEY, titulo TEXT NOT NULL, estado TEXT NOT NULL DEFAULT 'abierto',
      prioridad TEXT NOT NULL DEFAULT 'media', creado TEXT NOT NULL DEFAULT (date('now')), cerrado TEXT);
    CREATE TABLE citas (id INTEGER PRIMARY KEY, profesional_id INTEGER NOT NULL, paciente TEXT NOT NULL,
      inicio TEXT NOT NULL, fin TEXT NOT NULL, estado TEXT NOT NULL DEFAULT 'confirmada');
  `);
  crearUsuario(db, { nombre: 'Ana Admin', correo: 'ana@correo.cr', clave: 'clave-segura-1', rol: 'admin' });
  crearUsuario(db, { nombre: 'Beto Agente', correo: 'beto@correo.cr', clave: 'clave-segura-2', rol: 'agente' });
  return db;
}

const flujoTickets = crearFlujo({
  tabla: 'tickets',
  nombre: 'Ticket',
  transiciones: { abierto: ['en_proceso'], en_proceso: ['resuelto', 'abierto'], resuelto: ['cerrado', 'en_proceso'], cerrado: [] },
  roles: { cerrado: ['admin'] },
  alCambiar: (db, ticket, nuevo) => {
    if (nuevo === 'cerrado') db.prepare("UPDATE tickets SET cerrado = date('now') WHERE id = ?").run(ticket.id);
  },
});

async function servir(t, db) {
  const app = express();
  app.use(express.json());
  app.use('/api/auth', rutasAuth(db));
  app.use('/api/tickets', requiereSesion(db), rutasFlujo(db, flujoTickets), crearRecurso(db, {
    tabla: 'tickets', nombre: 'Ticket',
    esquema: { titulo: { tipo: 'texto', requerido: true, etiqueta: 'Título' }, prioridad: { tipo: 'opcion', opciones: ['baja', 'media', 'alta'], defecto: 'media', etiqueta: 'Prioridad' } },
  }));
  app.use('/api/usuarios-admin', requiereSesion(db), requiereRol('admin'), (req, res) => res.json({ ok: true }));
  app.use('/api/citas', crearRecurso(db, {
    tabla: 'citas', nombre: 'Cita',
    esquema: {
      profesional_id: { tipo: 'id', requerido: true, etiqueta: 'Profesional' },
      paciente: { tipo: 'texto', requerido: true, etiqueta: 'Paciente' },
      inicio: { tipo: 'fechahora', requerido: true, etiqueta: 'Inicio' },
      fin: { tipo: 'fechahora', requerido: true, etiqueta: 'Fin' },
    },
    reglas: sinTraslapes({ tabla: 'citas', recurso: 'profesional_id', ignorarEstados: ['cancelada'] }),
  }));
  app.use('/api/reportes/tickets', crearReporte(db, { tabla: 'tickets', fecha: 'creado' }));
  app.use('/api/alertas', crearAlertas(db, [{
    tipo: 'ticket_alta', tono: 'error', sql: "SELECT id, titulo FROM tickets WHERE prioridad = 'alta' AND estado <> 'cerrado'",
    titulo: (f) => f.titulo, enlace: (f) => `/tickets?id=${f.id}`,
  }]));
  app.use(rutaNoEncontrada);
  app.use(manejadorErrores);
  const socketPath = join(process.env.ORCHESTOR_TEST_SOCKET_DIR ?? tmpdir(), `orch-${randomUUID().slice(0, 8)}.sock`);
  const server = createServer(app);
  await new Promise((resolve, reject) => { server.once('error', reject); server.listen(socketPath, resolve); });
  t.after(() => new Promise((resolve) => server.close(resolve)));
  return (method, path, body, token) => new Promise((resolve, reject) => {
    const headers = { 'content-type': 'application/json', ...(token ? { authorization: `Bearer ${token}` } : {}) };
    const req = request({ socketPath, path, method, headers }, (res) => {
      let texto = '';
      res.setEncoding('utf8');
      res.on('data', (c) => { texto += c; });
      res.on('end', () => resolve({ status: res.statusCode, data: texto ? JSON.parse(texto) : null }));
    });
    req.on('error', reject);
    if (body !== undefined) req.write(JSON.stringify(body));
    req.end();
  });
}

const entrar = async (api, correo, clave) => (await api('POST', '/api/auth/login', { correo, clave })).data.token;

test('login, sesión, roles y cierre de sesión', async (t) => {
  const db = baseDeDatos();
  const api = await servir(t, db);
  assert.equal((await api('GET', '/api/tickets')).status, 401);

  const fallo = await api('POST', '/api/auth/login', { correo: 'ana@correo.cr', clave: 'incorrecta' });
  assert.equal(fallo.status, 401);

  const ana = await entrar(api, 'ANA@correo.cr', 'clave-segura-1');
  const beto = await entrar(api, 'beto@correo.cr', 'clave-segura-2');
  assert.equal((await api('GET', '/api/auth/yo', undefined, ana)).data.usuario.rol, 'admin');
  assert.equal((await api('GET', '/api/usuarios-admin', undefined, ana)).status, 200);
  assert.equal((await api('GET', '/api/usuarios-admin', undefined, beto)).status, 403);

  const guardada = db.prepare("SELECT clave FROM usuarios WHERE correo = 'ana@correo.cr'").get().clave;
  assert.match(guardada, /^scrypt\$/);
  assert.ok(verificarClave('clave-segura-1', guardada));
  assert.equal(db.prepare('SELECT COUNT(*) AS n FROM sesiones WHERE token = ?').get(ana).n, 0, 'el token no se guarda en claro');

  assert.equal((await api('POST', '/api/auth/logout', undefined, ana)).status, 204);
  assert.equal((await api('GET', '/api/auth/yo', undefined, ana)).status, 401);
});

test('bloquea tras varios intentos fallidos', async (t) => {
  const api = await servir(t, baseDeDatos());
  for (let i = 0; i < 5; i += 1) await api('POST', '/api/auth/login', { correo: 'beto@correo.cr', clave: 'mala' });
  assert.equal((await api('POST', '/api/auth/login', { correo: 'beto@correo.cr', clave: 'clave-segura-2' })).status, 429);
});

test('flujo de estados con transiciones válidas, roles e historial', async (t) => {
  const db = baseDeDatos();
  const api = await servir(t, db);
  const beto = await entrar(api, 'beto@correo.cr', 'clave-segura-2');
  const ana = await entrar(api, 'ana@correo.cr', 'clave-segura-1');
  const ticket = (await api('POST', '/api/tickets', { titulo: 'Impresora sin papel' }, beto)).data;
  assert.equal(ticket.estado, 'abierto');

  assert.equal((await api('POST', `/api/tickets/${ticket.id}/estado`, { estado: 'cerrado' }, beto)).status, 409);
  assert.equal((await api('POST', `/api/tickets/${ticket.id}/estado`, { estado: 'en_proceso', nota: 'Revisando' }, beto)).status, 200);
  assert.equal((await api('POST', `/api/tickets/${ticket.id}/estado`, { estado: 'resuelto' }, beto)).status, 200);
  assert.equal((await api('POST', `/api/tickets/${ticket.id}/estado`, { estado: 'cerrado' }, beto)).status, 403);
  const cerrado = await api('POST', `/api/tickets/${ticket.id}/estado`, { estado: 'cerrado' }, ana);
  assert.equal(cerrado.data.estado, 'cerrado');
  assert.ok(cerrado.data.cerrado);

  const historial = (await api('GET', `/api/tickets/${ticket.id}/historial`, undefined, ana)).data;
  assert.equal(historial.length, 3);
  assert.equal(historial[0].detalle, 'resuelto → cerrado');
  assert.equal(historial[0].usuario, 'Ana Admin');
  assert.equal(historial[2].detalle, 'abierto → en_proceso · Revisando');
  assert.equal(leerHistorial(db, 'tickets', ticket.id).length, 3);
});

test('agenda rechaza traslapes del mismo recurso', async (t) => {
  const api = await servir(t, baseDeDatos());
  const base = { profesional_id: 1, paciente: 'Laura Mora', inicio: '2026-11-02T09:00', fin: '2026-11-02T09:30' };
  assert.equal((await api('POST', '/api/citas', base)).status, 201);
  const choque = await api('POST', '/api/citas', { ...base, paciente: 'Otro', inicio: '2026-11-02T09:15', fin: '2026-11-02T09:45' });
  assert.equal(choque.status, 409);
  assert.match(choque.data.error, /ocupado \(09:00–09:30\)/);
  assert.equal((await api('POST', '/api/citas', { ...base, inicio: '2026-11-02T09:30', fin: '2026-11-02T10:00' })).status, 201, 'contiguas sí');
  assert.equal((await api('POST', '/api/citas', { ...base, profesional_id: 2 })).status, 201, 'otro profesional sí');
  const invertida = await api('POST', '/api/citas', { ...base, inicio: '2026-11-03T10:00', fin: '2026-11-03T09:00' });
  assert.equal(invertida.status, 400);
  assert.equal((await api('PUT', '/api/citas/1', { fin: '2026-11-02T09:40' })).status, 409, 'editar tampoco puede traslapar');
});

test('reportes por periodo y alertas', async (t) => {
  const db = baseDeDatos();
  db.exec(`INSERT INTO tickets (titulo, creado, prioridad) VALUES
    ('A', '2026-10-01', 'alta'), ('B', '2026-10-01', 'baja'), ('C', '2026-10-15', 'media'), ('D', '2026-11-02', 'alta')`);
  const api = await servir(t, db);
  const dia = (await api('GET', '/api/reportes/tickets?desde=2026-10-01&hasta=2026-10-31&periodo=dia')).data;
  assert.deepEqual(dia.filas, [{ periodo: '2026-10-01', valor: 2 }, { periodo: '2026-10-15', valor: 1 }]);
  assert.equal(dia.total, 3);
  const mes = (await api('GET', '/api/reportes/tickets?desde=2026-10-01&hasta=2026-11-30&periodo=mes')).data;
  assert.deepEqual(mes.filas.map((f) => f.valor), [3, 1]);
  assert.equal((await api('GET', '/api/reportes/tickets?desde=2026-10-31&hasta=2026-10-01')).status, 400);

  const alertas = (await api('GET', '/api/alertas')).data;
  assert.equal(alertas.length, 2);
  assert.deepEqual(alertas[0], { id: 'ticket_alta-1', tipo: 'ticket_alta', tono: 'error', icono: 'alerta', titulo: 'A', descripcion: null, to: '/tickets?id=1' });
});
