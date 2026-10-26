import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { openDatabase } from '../src/db.js';
import { createApp } from '../src/app.js';

test('openDatabase() y createApp() no cargan datos de seed (base vacía)', () => {
  const db = openDatabase(':memory:');
  const categorias = db.prepare('SELECT COUNT(*) as total FROM categorias').get();
  assert.equal(Number(categorias.total), 0, 'openDatabase() debe iniciar con 0 categorías');

  const app = createApp();
  assert.ok(app, 'createApp() debe instanciarse limpiamente sin sembrar datos');
});

test('seed.sql inserta las 3 categorías por defecto con INSERT OR IGNORE', () => {
  const db = openDatabase(':memory:');
  const seed = readFileSync(new URL('../src/seed.sql', import.meta.url), 'utf8');

  db.exec(seed);

  const categorias = db.prepare('SELECT id, nombre FROM categorias ORDER BY id ASC').all();
  assert.equal(categorias.length, 3);
  assert.deepEqual(categorias.map(c => ({ id: Number(c.id), nombre: String(c.nombre) })), [
    { id: 1, nombre: 'Bebidas' },
    { id: 2, nombre: 'Snacks' },
    { id: 3, nombre: 'Limpieza' },
  ]);

  // Idempotencia: volver a ejecutar seed no duplica ni lanza error
  assert.doesNotThrow(() => db.exec(seed));
  const trasReintento = db.prepare('SELECT COUNT(*) as total FROM categorias').get();
  assert.equal(Number(trasReintento.total), 3);
});
