import test from 'node:test';
import assert from 'node:assert/strict';
import { abrirApp } from './modulos-apoyo.js';

test('auth: login con usuarios sembrados y gestión de usuarios solo para admin', async (t) => {
  const { api, entrar } = await abrirApp(t, ['auth']);
  const admin = await entrar('admin@correo.cr', 'clave-admin-1');
  const agente = await entrar('agente@correo.cr', 'clave-agente-1');

  assert.equal((await api('GET', '/api/usuarios', undefined, agente)).status, 403);
  const lista = await api('GET', '/api/usuarios', undefined, admin);
  assert.equal(lista.data.total, 2);
  assert.equal(lista.data.datos[0].clave, undefined, 'nunca expone el hash');

  const nuevo = await api('POST', '/api/usuarios', { nombre: 'Ana Vargas', correo: 'ana@correo.cr', rol: 'agente', clave: 'clave-ana-123' }, admin);
  assert.equal(nuevo.status, 201);
  assert.ok(await entrar('ana@correo.cr', 'clave-ana-123'));

  assert.equal((await api('PUT', '/api/usuarios/1', { rol: 'agente' }, admin)).status, 409, 'queda al menos un admin');
  assert.equal((await api('DELETE', `/api/usuarios/${nuevo.data.id}`, undefined, admin)).status, 409, 'se desactiva, no se borra');
  assert.equal((await api('PUT', `/api/usuarios/${nuevo.data.id}`, { activo: false }, admin)).status, 200);
  assert.equal((await api('POST', '/api/auth/login', { correo: 'ana@correo.cr', clave: 'clave-ana-123' })).status, 401, 'inactivo no entra');
});
