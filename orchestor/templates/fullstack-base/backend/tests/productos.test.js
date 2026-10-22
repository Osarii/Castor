import test from 'node:test';
import assert from 'node:assert/strict';
import { openDatabase } from '../src/db.js';
import { listar, crear, descontarStock } from '../src/services/productos.js';

test('crear y listar productos', () => {
  const db = openDatabase(':memory:');
  db.prepare('INSERT INTO categorias (nombre) VALUES (?)').run('Electrónica');

  const nuevo = crear(db, {
    nombre: 'Laptop',
    precio: 1200.5,
    stock: 10,
    categoria_id: 1,
  });

  assert.equal(nuevo.id, 1);
  assert.equal(nuevo.nombre, 'Laptop');
  assert.equal(nuevo.precio, 1200.5);
  assert.equal(nuevo.stock, 10);
  assert.equal(nuevo.categoria_id, 1);

  const lista = listar(db);
  assert.equal(lista.length, 1);
  assert.deepEqual(lista[0], nuevo);
});

test('CHECK de precio: rechaza precio menor o igual a cero', () => {
  const db = openDatabase(':memory:');
  db.prepare('INSERT INTO categorias (nombre) VALUES (?)').run('Hogar');

  assert.throws(
    () => crear(db, { nombre: 'Lámpara', precio: 0, stock: 5, categoria_id: 1 }),
    (err) => {
      assert.equal(err.status, 400);
      return true;
    }
  );

  assert.throws(
    () => crear(db, { nombre: 'Silla', precio: -15.5, stock: 2, categoria_id: 1 }),
    (err) => {
      assert.equal(err.status, 400);
      return true;
    }
  );

  assert.throws(
    () =>
      db
        .prepare(
          'INSERT INTO productos (nombre, precio, stock, categoria_id) VALUES (?, ?, ?, ?)'
        )
        .run('Directo Inválido', -10, 1, 1),
    /CHECK constraint failed/
  );
});

test('precio no finito (Infinity, -Infinity, NaN) da 400 y no inserta nada (listar sigue vacío)', () => {
  const db = openDatabase(':memory:');
  db.prepare('INSERT INTO categorias (nombre) VALUES (?)').run('Electrónica');

  for (const precioInvalido of [Infinity, -Infinity, NaN]) {
    assert.throws(
      () => crear(db, { nombre: 'Gadget', precio: precioInvalido, stock: 5, categoria_id: 1 }),
      (err) => {
        assert.equal(err.status, 400);
        return true;
      }
    );
  }

  const items = listar(db);
  assert.equal(items.length, 0);
});

test('FK inexistente lanza error 409', () => {
  const db = openDatabase(':memory:');
  assert.throws(
    () => crear(db, { nombre: 'Monitor', precio: 300, stock: 4, categoria_id: 999 }),
    (err) => {
      assert.equal(err.status, 409);
      return true;
    }
  );
});

test('descuento sin stock hace ROLLBACK y no modifica el stock', () => {
  const db = openDatabase(':memory:');
  db.prepare('INSERT INTO categorias (nombre) VALUES (?)').run('Libros');
  const producto = crear(db, { nombre: 'Novela', precio: 25, stock: 5, categoria_id: 1 });

  assert.throws(
    () => descontarStock(db, producto.id, 10),
    (err) => {
      assert.equal(err.status, 409);
      return true;
    }
  );

  const actual = db.prepare('SELECT stock FROM productos WHERE id = ?').get(producto.id);
  assert.equal(actual.stock, 5);
});

test('descuento con stock suficiente actualiza el inventario', () => {
  const db = openDatabase(':memory:');
  db.prepare('INSERT INTO categorias (nombre) VALUES (?)').run('Alimentos');
  const producto = crear(db, { nombre: 'Café', precio: 8.5, stock: 10, categoria_id: 1 });

  const actualizado = descontarStock(db, producto.id, 3);
  assert.equal(actualizado.stock, 7);

  const enDb = db.prepare('SELECT stock FROM productos WHERE id = ?').get(producto.id);
  assert.equal(enDb.stock, 7);
});
