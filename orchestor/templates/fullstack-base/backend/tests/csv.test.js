import test from 'node:test';
import assert from 'node:assert/strict';
import { randomUUID } from 'node:crypto';
import { createServer, request } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import express from 'express';
import { openDatabase } from '../src/db.js';
import { crearRecurso } from '../src/lib/recurso.js';
import { manejadorErrores } from '../src/lib/errores.js';
import { aCsv } from '../src/lib/csv.js';

// --- Pruebas unitarias de aCsv ---

test('aCsv neutraliza prefijos peligrosos (=, +, -, @, \t, \r) uno por uno', () => {
  const columnas = [{ campo: 'val', titulo: 'Valor' }];

  // 1. Prefijo =
  const csvIgual = aCsv([{ val: '=1+1' }], columnas);
  assert.equal(csvIgual, '\uFEFFValor\r\n\'=1+1\r\n');

  // 2. Prefijo +
  const csvMas = aCsv([{ val: '+100' }], columnas);
  assert.equal(csvMas, '\uFEFFValor\r\n\'+100\r\n');

  // 3. Prefijo -
  const csvMenos = aCsv([{ val: '-comando' }], columnas);
  assert.equal(csvMenos, '\uFEFFValor\r\n\'-comando\r\n');

  // 4. Prefijo @
  const csvArroba = aCsv([{ val: '@SUM(A1:B2)' }], columnas);
  assert.equal(csvArroba, '\uFEFFValor\r\n\'@SUM(A1:B2)\r\n');

  // 5. Prefijo \t (tabulador)
  const csvTab = aCsv([{ val: '\tdato' }], columnas);
  assert.equal(csvTab, '\uFEFFValor\r\n\'\tdato\r\n');

  // 6. Prefijo \r (retorno de carro) - al contener \r se neutraliza y va entre comillas
  const csvRetorno = aCsv([{ val: '\rret' }], columnas);
  assert.equal(csvRetorno, '\uFEFFValor\r\n\"\'\rret\"\r\n');
});

test('aCsv neutraliza fórmula con comillas y punto y coma con apóstrofo y entre comillas', () => {
  const columnas = [{ campo: 'val', titulo: 'Formula' }];
  const res = aCsv([{ val: '=HYPERLINK("http://x";"y")' }], columnas);
  // Prefijo '=' antepone apóstrofo, y al contener '"' y ';' se envuelve entre comillas duplicándolas
  assert.equal(res, '\uFEFFFormula\r\n\"\'=HYPERLINK(\"\"http://x\"\";\"\"y\"\")\"\r\n');
});

test('aCsv no toca números de verdad: -5 y 0 sin apóstrofo', () => {
  const columnas = [
    { campo: 'negativo', titulo: 'Negativo' },
    { campo: 'cero', titulo: 'Cero' },
    { campo: 'decimal', titulo: 'Decimal' },
  ];
  const res = aCsv([{ negativo: -5, cero: 0, decimal: -3.14 }], columnas);
  assert.equal(res, '\uFEFFNegativo;Cero;Decimal\r\n-5;0;-3.14\r\n');
});

test('aCsv neutraliza el texto "-5" con apóstrofo', () => {
  const columnas = [{ campo: 'val', titulo: 'Texto' }];
  const res = aCsv([{ val: '-5' }], columnas);
  assert.equal(res, '\uFEFFTexto\r\n\'-5\r\n');
});

test('aCsv preserva textos normales, null y undefined', () => {
  const columnas = [
    { campo: 'normal', titulo: 'Normal' },
    { campo: 'nulo', titulo: 'Nulo' },
    { campo: 'indefinido', titulo: 'Indefinido' },
    { campo: 'puntuacion', titulo: 'Puntuacion' },
  ];
  const filas = [
    { normal: 'Texto normal', nulo: null, indefinido: undefined, puntuacion: 'Leche; con "marca"' },
  ];
  const res = aCsv(filas, columnas);
  assert.equal(res, '\uFEFFNormal;Nulo;Indefinido;Puntuacion\r\nTexto normal;;;\"Leche; con \"\"marca\"\"\"\r\n');
});

test('aCsv neutraliza títulos de columna peligrosos', () => {
  const columnas = [
    { campo: 'a', titulo: '=TOTAL' },
    { campo: 'b', titulo: '+EXTRA' },
    { campo: 'c', titulo: '-DESCUENTO' },
    { campo: 'd', titulo: '@FORMULA' },
    { campo: 'e', titulo: '\tTAB' },
    { campo: 'f', titulo: '\rRET' },
  ];
  const res = aCsv([{ a: 1, b: 2, c: 3, d: 4, e: 5, f: 6 }], columnas);
  assert.equal(
    res,
    '\uFEFF\'=TOTAL;\'+EXTRA;\'-DESCUENTO;\'@FORMULA;\'\tTAB;\"\'\rRET\"\r\n1;2;3;4;5;6\r\n',
  );
});

test('aCsv incluye el BOM (\\uFEFF) y el \\r\\n final', () => {
  const columnas = [{ campo: 'x', titulo: 'Cabecera' }];
  const res = aCsv([{ x: 100 }], columnas);
  assert.equal(res.charCodeAt(0), 0xFEFF, 'debe iniciar con el carácter BOM');
  assert.ok(res.endsWith('\r\n'), 'debe finalizar con \\r\\n');
});

// --- Prueba de punta a punta con servidor HTTP en socket Unix (sin TCP) ---

function baseDeDatos() {
  const db = openDatabase(':memory:');
  db.exec("INSERT INTO categorias (id, nombre) VALUES (1, 'Lácteos');");
  return db;
}

async function servir(t, db) {
  const app = express();
  app.use(express.json());
  app.use('/api/productos', crearRecurso(db, {
    tabla: 'productos',
    nombre: 'Producto',
    esquema: {
      nombre: { tipo: 'texto', requerido: true, max: 80, etiqueta: 'Nombre' },
      precio: { tipo: 'numero', requerido: true, min: 1, etiqueta: 'Precio' },
      categoria_id: { tipo: 'id', requerido: true, etiqueta: 'Categoría' },
    },
    buscarEn: ['productos.nombre'],
    ordenables: ['productos.nombre', 'productos.precio'],
  }));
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

test('punta a punta: exportar CSV neutraliza fórmulas y devuelve Content-Type text/csv', async (t) => {
  const api = await servir(t, baseDeDatos());
  const postRes = await api('POST', '/api/productos', { nombre: '=1+1', precio: 1200, categoria_id: 1 });
  assert.equal(postRes.status, 201);

  const csv = await api('GET', '/api/productos/exportar.csv');
  assert.equal(csv.status, 200);
  assert.match(csv.headers['content-type'], /text\/csv/);
  assert.ok(csv.data.includes("'=1+1"), "la fila debe decir '=1+1");
});
