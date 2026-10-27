import test from 'node:test';
import assert from 'node:assert/strict';
import { abrirApp } from './modulos-apoyo.js';

test('citas: reserva sin traslapes, cancelación libera el horario y agenda por rango', async (t) => {
  const { api } = await abrirApp(t, ['citas']);
  const dia = '2030-03-04';
  const base = { profesional_id: 1, cliente: 'Ana Mora', inicio: `${dia}T10:00`, fin: `${dia}T10:30` };

  const primera = await api('POST', '/api/citas', base);
  assert.equal(primera.status, 201);
  assert.equal(primera.data.profesional, 'Dra. Paula Céspedes');

  const choque = await api('POST', '/api/citas', { ...base, cliente: 'Otro', inicio: `${dia}T10:15`, fin: `${dia}T10:45` });
  assert.equal(choque.status, 409);
  assert.ok(choque.data.campos.inicio);

  assert.equal((await api('POST', `/api/citas/${primera.data.id}/estado`, { estado: 'cancelada' })).status, 200);
  assert.equal((await api('POST', '/api/citas', { ...base, cliente: 'Otro' })).status, 201, 'el hueco cancelado se puede reservar');
  assert.equal((await api('POST', `/api/citas/${primera.data.id}/estado`, { estado: 'atendida' })).status, 409, 'cancelada es final');

  const agenda = (await api('GET', `/api/citas?desde=${dia}&hasta=${dia}&profesional_id=1`)).data;
  assert.equal(agenda.total, 2);
  assert.equal((await api('GET', '/api/citas?desde=04-03-2030')).status, 400);
  assert.equal((await api('DELETE', `/api/citas/${primera.data.id}`)).status, 409);
});
