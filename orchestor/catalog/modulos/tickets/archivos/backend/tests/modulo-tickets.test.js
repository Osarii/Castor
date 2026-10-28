import test from 'node:test';
import assert from 'node:assert/strict';
import { abrirApp } from './modulos-apoyo.js';

test('tickets: crear, asignar, comentar, avanzar el flujo y medir SLA', async (t) => {
  const { api, entrar } = await abrirApp(t, ['tickets']);
  const admin = await entrar('admin@correo.cr', 'clave-admin-1');
  const agente = await entrar('agente@correo.cr', 'clave-agente-1');

  assert.equal((await api('GET', '/api/tickets')).status, 401, 'requiere sesión');
  const sembrados = await api('GET', '/api/tickets?estado=abierto', undefined, agente);
  assert.equal(sembrados.data.total, 2);

  const nuevo = (await api('POST', '/api/tickets', { titulo: 'Pantalla parpadea', solicitante: 'Soda La Esquina', prioridad: 'alta' }, agente)).data;
  assert.equal(nuevo.estado, 'abierto');
  assert.equal((await api('POST', `/api/tickets/${nuevo.id}/asignar`, { agente_id: 2 }, agente)).status, 403, 'solo admin asigna');
  const asignado = await api('POST', `/api/tickets/${nuevo.id}/asignar`, { agente_id: 2 }, admin);
  assert.equal(asignado.data.agente_id, 2);

  assert.equal((await api('POST', `/api/tickets/${nuevo.id}/comentarios`, { texto: 'Reviso el cable HDMI' }, agente)).status, 201);
  assert.equal((await api('POST', `/api/tickets/${nuevo.id}/estado`, { estado: 'resuelto' }, agente)).status, 409, 'no salta etapas');
  await api('POST', `/api/tickets/${nuevo.id}/estado`, { estado: 'en_proceso' }, agente);
  const resuelto = await api('POST', `/api/tickets/${nuevo.id}/estado`, { estado: 'resuelto' }, agente);
  assert.ok(resuelto.data.resuelto, 'guarda la fecha de resolución');
  assert.equal((await api('POST', `/api/tickets/${nuevo.id}/estado`, { estado: 'cerrado' }, agente)).status, 403, 'solo admin cierra');
  assert.equal((await api('POST', `/api/tickets/${nuevo.id}/estado`, { estado: 'cerrado' }, admin)).status, 200);
  assert.equal((await api('POST', `/api/tickets/${nuevo.id}/comentarios`, { texto: 'Otro' }, agente)).status, 409, 'cerrado no admite comentarios');

  const historial = (await api('GET', `/api/tickets/${nuevo.id}/historial`, undefined, admin)).data;
  assert.deepEqual(historial.map((h) => h.accion), ['estado', 'estado', 'estado', 'comentario', 'asignacion']);

  const resumen = (await api('GET', '/api/tickets-resumen', undefined, admin)).data;
  assert.equal(resumen.fuera_sla, 2, 'los sembrados de 30 y 52 horas');
  assert.ok(resumen.horas_promedio_resolucion > 0);
  const alertas = (await api('GET', '/api/tickets-alertas', undefined, admin)).data;
  assert.deepEqual(alertas.map((a) => a.titulo), ['#3 fuera de SLA', '#1 fuera de SLA']);
  assert.equal((await api('DELETE', `/api/tickets/${nuevo.id}`, undefined, admin)).status, 409);
});

test('tickets: actividad sembrada (historial, comentarios y fechas coherentes)', async (t) => {
  const { db, api, entrar } = await abrirApp(t, ['tickets']);
  const admin = await entrar('admin@correo.cr', 'clave-admin-1');
  const agente = await entrar('agente@correo.cr', 'clave-agente-1');

  // GET /api/tickets/3/historial devuelve estado y asignacion, el más reciente primero
  const hist3 = (await api('GET', '/api/tickets/3/historial', undefined, agente)).data;
  assert.equal(hist3.length, 2, 'ticket 3 debe tener 2 registros de historial');
  assert.deepEqual(hist3.map((h) => h.accion), ['estado', 'asignacion'], 'el más reciente primero: estado y asignacion');
  assert.equal(hist3[0].detalle, 'abierto → en_proceso');
  assert.match(hist3[1].detalle, /^Asignado a /);

  // GET /api/tickets/5/comentarios tiene 1 comentario, del agente
  const com5 = (await api('GET', '/api/tickets/5/comentarios', undefined, agente)).data;
  assert.equal(com5.length, 1, 'ticket 5 tiene 1 comentario');
  assert.equal(com5[0].usuario, 'Esteban Rojas', 'el comentario es del agente');

  // Todos los comentarios e historiales sembrados tienen fecha posterior a la creación de su ticket
  const comentarios = db.prepare('SELECT c.*, t.creado FROM comentarios c JOIN tickets t ON t.id = c.ticket_id').all();
  assert.ok(comentarios.length > 0, 'hay comentarios sembrados');
  for (const c of comentarios) {
    assert.ok(c.fecha > c.creado, `comentario ${c.id} fecha (${c.fecha}) debe ser posterior a creado (${c.creado})`);
  }

  const historiales = db.prepare("SELECT h.*, t.creado FROM historial h JOIN tickets t ON t.id = h.entidad_id WHERE h.entidad = 'tickets'").all();
  assert.ok(historiales.length > 0, 'hay historial sembrado');
  for (const h of historiales) {
    assert.ok(h.fecha > h.creado, `historial ${h.id} fecha (${h.fecha}) debe ser posterior a creado (${h.creado})`);
  }

  // Las pruebas de tickets-resumen y tickets-alertas dan lo mismo que antes
  const resumen = (await api('GET', '/api/tickets-resumen', undefined, admin)).data;
  assert.equal(resumen.fuera_sla, 2, 'mantiene 2 fuera de SLA');
  const alertas = (await api('GET', '/api/tickets-alertas', undefined, admin)).data;
  assert.deepEqual(alertas.map((a) => a.titulo), ['#3 fuera de SLA', '#1 fuera de SLA']);
});
