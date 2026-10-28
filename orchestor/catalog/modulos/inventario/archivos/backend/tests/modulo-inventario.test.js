import test from 'node:test';
import assert from 'node:assert/strict';
import { abrirApp } from './modulos-apoyo.js';

test('inventario: movimientos actualizan el stock, nunca negativo, con historial, alertas y reporte', async (t) => {
  const { api } = await abrirApp(t, ['inventario']);
  const creado = await api('POST', '/api/articulos', { nombre: 'Leche 1 L', sku: 'LEC-1L', costo: 900, stock_minimo: 6 });
  assert.equal(creado.status, 201);
  assert.equal(creado.data.stock, 0, 'el stock inicial es 0: entra con un movimiento');
  assert.equal((await api('POST', '/api/articulos', { nombre: 'Otra', sku: 'LEC-1L' })).status, 409, 'SKU único');

  const id = creado.data.id;
  assert.equal((await api('POST', `/api/articulos/${id}/movimientos`, { tipo: 'entrada', cantidad: 10, nota: 'Compra a Dos Pinos' })).data.articulo.stock, 10);
  const sinStock = await api('POST', `/api/articulos/${id}/movimientos`, { tipo: 'salida', cantidad: 11 });
  assert.equal(sinStock.status, 409);
  assert.equal(sinStock.data.campos.cantidad, 'Máximo 10');
  assert.equal((await api('POST', `/api/articulos/${id}/movimientos`, { tipo: 'salida', cantidad: 5 })).data.articulo.stock, 5);
  assert.equal((await api('PUT', `/api/articulos/${id}`, { nombre: 'Leche entera 1 L', stock: 999 })).data.stock, 5, 'el stock no se edita a mano');

  const historial = (await api('GET', `/api/articulos/${id}/movimientos`)).data;
  assert.deepEqual(historial.map((m) => [m.tipo, m.cantidad, m.stock_resultante]), [['salida', 5, 5], ['entrada', 10, 10]]);

  const alertas = (await api('GET', '/api/inventario-alertas')).data.map((a) => a.titulo);
  assert.ok(alertas.includes('Leche entera 1 L: quedan 5'));
  assert.ok(alertas.includes('Queso Turrialba 400 g: agotado'));
  assert.equal((await api('GET', '/api/inventario-resumen')).data.bajo_minimo, 3);

  const hoy = new Date().toISOString().slice(0, 10);
  const reporte = (await api('GET', `/api/inventario-reporte?desde=${hoy}&hasta=${hoy}&periodo=dia`)).data;
  assert.equal(reporte.total, 5);
});
