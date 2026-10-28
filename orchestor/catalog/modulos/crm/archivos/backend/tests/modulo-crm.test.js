import test from 'node:test';
import assert from 'node:assert/strict';
import { abrirApp } from './modulos-apoyo.js';

test('crm: empresas, contactos, flujo de oportunidades, reasignación, tareas, alertas y métricas', async (t) => {
  const { api, entrar, db } = await abrirApp(t, ['crm']);
  const admin = await entrar('admin@correo.cr', 'clave-admin-1');
  const agente = await entrar('agente@correo.cr', 'clave-agente-1');

  // 1. Requiere sesión
  assert.equal((await api('GET', '/api/empresas')).status, 401, 'empresas requiere sesión');
  assert.equal((await api('GET', '/api/oportunidades')).status, 401, 'oportunidades requiere sesión');

  // 2. Sembrado inicial verificado
  const empresasIni = (await api('GET', '/api/empresas', undefined, agente)).data;
  assert.equal(empresasIni.total, 3, 'se sembraron 3 empresas costarricenses');
  const contactosIni = (await api('GET', '/api/contactos', undefined, agente)).data;
  assert.equal(contactosIni.total, 3, 'se sembraron 3 contactos');

  // Búsqueda de empresas
  const busqueda = (await api('GET', '/api/empresas?q=Britt', undefined, agente)).data;
  assert.equal(busqueda.total, 1);
  assert.equal(busqueda.datos[0].nombre, 'Café Britt Costa Rica S.A.');

  // 3. Crear empresa y contacto
  const nuevaEmp = (await api('POST', '/api/empresas', {
    nombre: 'Tecnología Tica S.A.',
    identificacion: '3-101-999888',
    sector: 'Software',
    ciudad: 'Cartago',
    telefono: '2550-1234',
    correo: 'ventas@tecticacr.com',
  }, agente)).data;
  assert.ok(nuevaEmp.id);

  const nuevoCon = (await api('POST', '/api/contactos', {
    empresa_id: nuevaEmp.id,
    nombre: 'Karla Morales',
    puesto: 'Gerente TI',
    correo: 'kmorales@tecticacr.com',
    telefono: '8999-1122',
  }, agente)).data;
  assert.equal(nuevoCon.nombre, 'Karla Morales');

  // 4. Crear oportunidad
  const nuevaOp = (await api('POST', '/api/oportunidades', {
    titulo: 'Migración a la nube Cartago',
    empresa_id: nuevaEmp.id,
    contacto_id: nuevoCon.id,
    monto: 5000000,
    responsable_id: 2, // agente
    fecha_cierre: '2026-12-01',
  }, agente)).data;
  assert.equal(nuevaOp.estado, 'prospecto');
  assert.equal(nuevaOp.monto, 5000000);

  // 5. Flujo de etapas
  // Transición inválida: no se puede saltar de prospecto a propuesta directamente (409)
  const resSalto = await api('POST', `/api/oportunidades/${nuevaOp.id}/estado`, { estado: 'propuesta' }, agente);
  assert.equal(resSalto.status, 409, 'no se puede saltar etapas');

  // Transición válida: prospecto -> calificada -> propuesta -> negociacion
  await api('POST', `/api/oportunidades/${nuevaOp.id}/estado`, { estado: 'calificada' }, agente);
  await api('POST', `/api/oportunidades/${nuevaOp.id}/estado`, { estado: 'propuesta' }, agente);
  await api('POST', `/api/oportunidades/${nuevaOp.id}/estado`, { estado: 'negociacion' }, agente);

  // Ganar la oportunidad
  const opGanada = (await api('POST', `/api/oportunidades/${nuevaOp.id}/estado`, { estado: 'ganada' }, agente)).data;
  assert.equal(opGanada.estado, 'ganada');

  // Etapa final no permite nuevas transiciones
  const resCerrada = await api('POST', `/api/oportunidades/${nuevaOp.id}/estado`, { estado: 'perdida' }, agente);
  assert.equal(resCerrada.status, 409, 'oportunidad ganada no permite transiciones');

  // Probar pasar a perdida desde cualquier etapa abierta
  const opParaPerder = (await api('POST', '/api/oportunidades', {
    titulo: 'Venta descartada',
    empresa_id: nuevaEmp.id,
    monto: 1000000,
  }, agente)).data;
  const opPerdida = (await api('POST', `/api/oportunidades/${opParaPerder.id}/estado`, { estado: 'perdida', nota: 'Presupuesto no aprobado' }, agente)).data;
  assert.equal(opPerdida.estado, 'perdida');

  // 6. Restricción de rol: solo admin reasigna responsable
  // Intento por POST /:id/responsable -> 403
  const resReasignaAgente = await api('POST', `/api/oportunidades/${nuevaOp.id}/responsable`, { responsable_id: 1 }, agente);
  assert.equal(resReasignaAgente.status, 403, 'agente no puede reasignar responsable por POST (403)');

  // Intento por PUT /:id con responsable_id -> 403 (caso de auditoría)
  const resPutReasignaAgente = await api('PUT', '/api/oportunidades/1', { responsable_id: 2 }, agente);
  assert.equal(resPutReasignaAgente.status, 403, 'agente no puede reasignar responsable por PUT (403)');

  const resReasignaAdmin = await api('POST', `/api/oportunidades/${nuevaOp.id}/responsable`, { responsable_id: 1 }, admin);
  assert.equal(resReasignaAdmin.status, 200);
  assert.equal(resReasignaAdmin.data.responsable_id, 1);

  // 7. Tareas de seguimiento
  const opConTareas = (await api('POST', '/api/oportunidades', {
    titulo: 'Proyecto con tareas',
    empresa_id: nuevaEmp.id,
    monto: 2000000,
  }, agente)).data;

  const resTarea = await api('POST', `/api/oportunidades/${opConTareas.id}/tareas`, {
    titulo: 'Enviar demostración técnica',
    vencimiento: '2026-11-20',
  }, agente);
  assert.equal(resTarea.status, 201);
  const tareaId = resTarea.data.id;

  const tareas = (await api('GET', `/api/oportunidades/${opConTareas.id}/tareas`, undefined, agente)).data;
  assert.equal(tareas.length, 1);
  assert.equal(tareas[0].estado, 'pendiente');

  // Marcar tarea como hecha
  const resTareaHecha = await api('POST', `/api/oportunidades/${opConTareas.id}/tareas/${tareaId}/estado`, { estado: 'hecha' }, agente);
  assert.equal(resTareaHecha.status, 200);
  assert.equal(resTareaHecha.data.estado, 'hecha');

  // 8. Historial
  const historial = (await api('GET', `/api/oportunidades/${nuevaOp.id}/historial`, undefined, admin)).data;
  assert.ok(historial.length >= 4, 'registra transiciones y reasignaciones en historial');
  assert.ok(historial.some((h) => h.accion === 'reasignacion'));

  // 9. Resumen y tasa de conversión con valores exactos
  const resumen = (await api('GET', '/api/crm-resumen', undefined, admin)).data;
  assert.equal(resumen.monto_pipeline, 28300000, 'monto en pipeline abierto exacto (28.300.000)');
  assert.equal(resumen.ganado_mes, 9200000, 'ganado este mes exacto (4.200.000 + 5.000.000 = 9.200.000)');
  assert.equal(resumen.tasa_conversion, 0.5, 'tasa de conversión exacta (2 ganadas / 4 cerradas = 0.50)');
  assert.ok(Array.isArray(resumen.por_etapa));

  // 10. Alertas
  const alertas = (await api('GET', '/api/crm-alertas', undefined, admin)).data;
  assert.ok(alertas.some((a) => a.tipo === 'tarea_vencida'), 'alerta de tarea vencida generada');
  assert.ok(alertas.some((a) => a.tipo === 'sin_actividad'), 'alerta de inactividad generada');

  // 11. Reporte
  const reporte = (await api('GET', '/api/crm-reporte?periodo=mes', undefined, admin)).data;
  assert.equal(reporte.total, 9200000, 'reporte de montos ganados exacto (4.200.000 + 5.000.000 = 9.200.000)');

  // 12. Regla de no eliminación (409)
  const delOp = await api('DELETE', `/api/oportunidades/${nuevaOp.id}`, undefined, admin);
  assert.equal(delOp.status, 409, 'oportunidades no se eliminan');
});

test('crm: actividad sembrada (historial de oportunidades, ganada termina en ganada y alerta sin_actividad)', async (t) => {
  const { db, api, entrar } = await abrirApp(t, ['crm']);
  const admin = await entrar('admin@correo.cr', 'clave-admin-1');

  // Op 3 (ganada)
  const hist3 = (await api('GET', '/api/oportunidades/3/historial', undefined, admin)).data;
  assert.ok(hist3.length >= 4, 'op 3 tiene al menos 4 eventos de historial');
  // El más reciente en fecha DESC es negociacion → ganada
  assert.equal(hist3[0].detalle, 'negociacion → ganada');
  assert.deepEqual(hist3.map((h) => h.detalle), [
    'negociacion → ganada',
    'propuesta → negociacion',
    'calificada → propuesta',
    'prospecto → calificada',
  ]);

  // Alerta sin_actividad sigue trayendo la oportunidad 5 y ninguna otra
  const alertas = (await api('GET', '/api/crm-alertas', undefined, admin)).data;
  const sinActividad = alertas.filter((a) => a.tipo === 'sin_actividad');
  assert.equal(sinActividad.length, 1, 'exactamente una oportunidad en alerta sin_actividad');
  assert.match(sinActividad[0].titulo, /Consultoría de procesos y trazabilidad/);
  assert.equal(sinActividad[0].to, '/crm?id=5');

  // Fechas coherentes y transiciones permitidas
  const ahora = new Date().toISOString();
  const todos = db.prepare("SELECT h.*, o.creado FROM historial h JOIN oportunidades o ON o.id = h.entidad_id WHERE h.entidad = 'oportunidades'").all();
  assert.ok(todos.length >= 8, 'al menos 8 registros de historial sembrados en crm');
  for (const h of todos) {
    assert.ok(h.fecha >= h.creado, `historial ${h.id} fecha (${h.fecha}) debe ser >= creado (${h.creado})`);
    assert.ok(h.fecha <= ahora, `historial ${h.id} fecha (${h.fecha}) no puede ser posterior a ahora`);
    if (h.accion === 'estado') {
      assert.match(h.detalle, /^(prospecto → calificada|calificada → propuesta|propuesta → negociacion|negociacion → ganada|calificada → perdida)$/);
    }
  }
});
