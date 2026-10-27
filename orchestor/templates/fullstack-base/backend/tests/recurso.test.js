import test from 'node:test';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { createServer, request } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';
import express from 'express';
import { crearRecurso, crearResumen } from '../src/lib/recurso.js';
import { manejadorErrores, rutaNoEncontrada, crearError } from '../src/lib/errores.js';
import { validar } from '../src/lib/validar.js';
import { aCsv } from '../src/lib/csv.js';

function baseDeDatos() {
  const db = new DatabaseSync(':memory:');
  db.exec('PRAGMA foreign_keys = ON;');
  db.exec(`
    CREATE TABLE categorias (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL UNIQUE);
    CREATE TABLE productos (
      id INTEGER PRIMARY KEY,
      nombre TEXT NOT NULL,
      precio REAL NOT NULL CHECK (precio > 0),
      categoria_id INTEGER NOT NULL REFERENCES categorias(id)
    );
    INSERT INTO categorias (nombre) VALUES ('Bebidas'), ('Snacks');
  `);
  return db;
}

const ESQUEMA = {
  nombre: { tipo: 'texto', requerido: true, max: 80, etiqueta: 'Nombre' },
  precio: { tipo: 'numero', requerido: true, min: 1, etiqueta: 'Precio' },
  categoria_id: { tipo: 'id', requerido: true, etiqueta: 'Categoría' },
};

async function servir(t, db) {
  const app = express();
  app.use(express.json());
  app.use('/api/categorias', crearRecurso(db, { tabla: 'categorias', nombre: 'Categoría', esquema: { nombre: { tipo: 'texto', requerido: true, etiqueta: 'Nombre' } } }));
  app.use('/api/productos', crearRecurso(db, {
    tabla: 'productos',
    nombre: 'Producto',
    esquema: ESQUEMA,
    seleccion: 'productos.*, categorias.nombre AS categoria',
    desde: 'productos JOIN categorias ON categorias.id = productos.categoria_id',
    buscarEn: ['productos.nombre', 'categorias.nombre'],
    ordenables: ['productos.nombre', 'productos.precio'],
    filtros: ['productos.categoria_id'],
    reglas: {
      alCrear: (_db, datos) => { if (datos.nombre === 'Prohibido') throw crearError(409, 'Nombre reservado'); },
    },
  }));
  app.use('/api/resumen', crearResumen(db, { productos: 'SELECT COUNT(*) AS valor FROM productos' }));
  app.use(rutaNoEncontrada);
  app.use(manejadorErrores);
  const socketPath = join(process.env.ORCHESTOR_TEST_SOCKET_DIR ?? tmpdir(), `orch-${randomUUID().slice(0, 8)}.sock`);
  const server = createServer(app);
  await new Promise((resolve, reject) => { server.once('error', reject); server.listen(socketPath, resolve); });
  t.after(() => new Promise((resolve) => server.close(resolve)));
  return (method, path, body) => new Promise((resolve, reject) => {
    const req = request({ socketPath, path, method, headers: { 'content-type': 'application/json' } }, (res) => {
      let texto = '';
      res.setEncoding('utf8');
      res.on('data', (c) => { texto += c; });
      res.on('end', () => {
        const json = res.headers['content-type']?.includes('json') && texto ? JSON.parse(texto) : texto;
        resolve({ status: res.statusCode, data: json, headers: res.headers });
      });
    });
    req.on('error', reject);
    if (body !== undefined) req.write(typeof body === 'string' ? body : JSON.stringify(body));
    req.end();
  });
}

test('crea, lee, actualiza y elimina un registro', async (t) => {
  const api = await servir(t, baseDeDatos());
  const creado = await api('POST', '/api/productos', { nombre: '  Café Tarrazú ', precio: 4500, categoria_id: 1 });
  assert.equal(creado.status, 201);
  assert.equal(creado.data.nombre, 'Café Tarrazú');
  assert.equal(creado.data.categoria, 'Bebidas');

  const editado = await api('PUT', `/api/productos/${creado.data.id}`, { precio: 5200 });
  assert.equal(editado.status, 200);
  assert.equal(editado.data.precio, 5200);
  assert.equal(editado.data.nombre, 'Café Tarrazú');

  assert.equal((await api('DELETE', `/api/productos/${creado.data.id}`)).status, 204);
  assert.equal((await api('GET', `/api/productos/${creado.data.id}`)).status, 404);
});

test('valida la entrada y devuelve errores por campo', async (t) => {
  const api = await servir(t, baseDeDatos());
  const res = await api('POST', '/api/productos', { nombre: '', precio: -3 });
  assert.equal(res.status, 400);
  assert.equal(res.data.campos.nombre, 'Nombre es obligatorio');
  assert.equal(res.data.campos.precio, 'Precio debe ser mayor o igual a 1');
  assert.equal(res.data.campos.categoria_id, 'Selecciona categoría');
  assert.equal((await api('POST', '/api/productos', '{malo')).status, 400);
});

test('busca, filtra, ordena y pagina', async (t) => {
  const db = baseDeDatos();
  const api = await servir(t, db);
  for (let i = 1; i <= 25; i += 1) {
    await api('POST', '/api/productos', { nombre: `Producto ${String(i).padStart(2, '0')}`, precio: i * 100, categoria_id: i % 2 ? 1 : 2 });
  }
  const pagina2 = await api('GET', '/api/productos?pagina=2&porPagina=10&orden=nombre&dir=asc');
  assert.equal(pagina2.data.total, 25);
  assert.equal(pagina2.data.paginas, 3);
  assert.equal(pagina2.data.datos[0].nombre, 'Producto 11');

  const busqueda = await api('GET', '/api/productos?q=snack');
  assert.equal(busqueda.data.total, 12);

  const filtro = await api('GET', '/api/productos?categoria_id=1&todos=1');
  assert.equal(filtro.data.datos.length, 13);

  const comodines = await api('GET', `/api/productos?q=${encodeURIComponent('%')}`);
  assert.equal(comodines.data.total, 0);
});

test('no elimina un registro en uso y aplica reglas de negocio', async (t) => {
  const api = await servir(t, baseDeDatos());
  await api('POST', '/api/productos', { nombre: 'Agua', precio: 600, categoria_id: 1 });
  const borrar = await api('DELETE', '/api/categorias/1');
  assert.equal(borrar.status, 409);
  assert.match(borrar.data.error, /en uso/);

  const regla = await api('POST', '/api/productos', { nombre: 'Prohibido', precio: 10, categoria_id: 1 });
  assert.equal(regla.status, 409);

  const duplicado = await api('POST', '/api/categorias', { nombre: 'Bebidas' });
  assert.equal(duplicado.status, 409);
  assert.ok(duplicado.data.campos.nombre);
});

test('exporta CSV y resume para el tablero', async (t) => {
  const api = await servir(t, baseDeDatos());
  await api('POST', '/api/productos', { nombre: 'Leche; entera', precio: 1200, categoria_id: 1 });
  const csv = await api('GET', '/api/productos/exportar.csv');
  assert.equal(csv.status, 200);
  assert.match(csv.headers['content-type'], /text\/csv/);
  assert.match(csv.data, /Nombre;Precio;Categoría/);
  assert.match(csv.data, /"Leche; entera";1200;1/);
  assert.deepEqual((await api('GET', '/api/resumen')).data, { productos: 1 });
});

test('validar y aCsv funcionan sin servidor', () => {
  assert.deepEqual(validar({ correo: 'ana@correo.cr' }, { correo: { tipo: 'correo' }, activo: { tipo: 'booleano', defecto: 1 } }), { correo: 'ana@correo.cr', activo: 1 });
  assert.throws(() => validar({ correo: 'no-es-correo' }, { correo: { tipo: 'correo', etiqueta: 'Correo' } }), (e) => e.campos.correo === 'Correo no es un correo válido');
  assert.equal(aCsv([{ a: 'x"y' }], [{ campo: 'a', titulo: 'A' }]), '﻿A\r\n"x""y"\r\n');
  assert.throws(() => crearRecurso(new DatabaseSync(':memory:'), { tabla: 'x; DROP', esquema: {} }), /Identificador SQL inválido/);
});
