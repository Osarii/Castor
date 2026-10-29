import test from 'node:test';
import assert from 'node:assert/strict';
import { abrirApp } from './modulos-apoyo.js';
import { calcularDiasHabiles } from '../src/modulos/vacaciones/index.js';

test('vacaciones: días hábiles, traslapes, saldo insuficiente, visibilidad por rol, flujo con notas y alertas', async (t) => {
  const { api, entrar, db } = await abrirApp(t, ['vacaciones']);
  const admin = await entrar('admin@correo.cr', 'clave-admin-1');
  const agente = await entrar('agente@correo.cr', 'clave-agente-1');

  // 1. Prueba unitaria de cálculo de días hábiles: lunes a viernes = 5 días; sábado y domingo = 0 días
  assert.equal(calcularDiasHabiles('2026-11-02', '2026-11-06'), 5, 'lunes a viernes son 5 días hábiles');
  assert.equal(calcularDiasHabiles('2026-11-07', '2026-11-08'), 0, 'sábado y domingo son 0 días hábiles');
  assert.equal(calcularDiasHabiles('2026-11-02', '2026-11-08'), 5, 'semana completa cuenta 5 días hábiles');

  // 2. Requiere sesión
  assert.equal((await api('GET', '/api/solicitudes')).status, 401);

  // 3. Consulta de saldo del colaborador agente
  const saldoAgente = (await api('GET', '/api/colaboradores/2/saldo', undefined, agente)).data;
  assert.ok(saldoAgente.saldo > 0, 'tiene saldo calculado proporcional a sus semanas de ingreso');

  // 4. Visibilidad por rol: agente solo ve sus propias solicitudes; admin ve todas
  const solicitudesAdmin = (await api('GET', '/api/solicitudes', undefined, admin)).data;
  assert.equal(solicitudesAdmin.total, 3, 'admin ve todas las sembradas');

  const solicitudesAgente = (await api('GET', '/api/solicitudes', undefined, agente)).data;
  assert.equal(solicitudesAgente.total, 2, 'agente solo ve las suyas');
  assert.ok(solicitudesAgente.datos.every((s) => s.colaborador === 'Esteban Rojas'));

  // 5. Crear solicitud de vacaciones válida
  // Del lunes 2026-12-07 al miércoles 2026-12-09 (3 días hábiles)
  const nuevaSol = (await api('POST', '/api/solicitudes', {
    tipo: 'vacaciones',
    fecha_inicio: '2026-12-07',
    fecha_fin: '2026-12-09',
    motivo: 'Días libres de fin de año',
  }, agente)).data;

  assert.equal(nuevaSol.estado, 'pendiente');
  assert.equal(nuevaSol.dias_habiles, 3);

  // 6. Regla de traslape: intentar crear otra solicitud que se traslape con la anterior (409)
  const traslape = await api('POST', '/api/solicitudes', {
    tipo: 'permiso_con_goce',
    fecha_inicio: '2026-12-08',
    fecha_fin: '2026-12-10',
    motivo: 'Trámite personal',
  }, agente);
  assert.equal(traslape.status, 409, 'rechaza solicitud traslapada');

  // 7. Regla de saldo insuficiente: solicitar más días que el saldo disponible (409)
  const excesoSaldo = await api('POST', '/api/solicitudes', {
    tipo: 'vacaciones',
    fecha_inicio: '2027-01-04',
    fecha_fin: '2027-02-15', // más de 30 días hábiles
    motivo: 'Vacaciones largas sin saldo',
  }, agente);
  assert.equal(excesoSaldo.status, 409, 'rechaza vacaciones que superan el saldo');

  // 8. Flujo de aprobación: agente no puede aprobar (403); admin sí
  const intentoAprobarAgente = await api('POST', `/api/solicitudes/${nuevaSol.id}/estado`, { estado: 'aprobada' }, agente);
  assert.equal(intentoAprobarAgente.status, 403, 'agente no puede aprobar');

  const aprobada = (await api('POST', `/api/solicitudes/${nuevaSol.id}/estado`, { estado: 'aprobada' }, admin)).data;
  assert.equal(aprobada.estado, 'aprobada');

  // 9. Rechazar con nota obligatoria
  const solRechazar = (await api('POST', '/api/solicitudes', {
    tipo: 'permiso_sin_goce',
    fecha_inicio: '2026-12-14',
    fecha_fin: '2026-12-15',
    motivo: 'Asunto particular',
  }, agente)).data;

  // Rechazar sin nota debe dar 400
  const sinNota = await api('POST', `/api/solicitudes/${solRechazar.id}/estado`, { estado: 'rechazada' }, admin);
  assert.equal(sinNota.status, 400, 'rechazar exige nota');

  // Rechazar con nota
  const rechazada = (await api('POST', `/api/solicitudes/${solRechazar.id}/estado`, {
    estado: 'rechazada',
    nota: 'Alta demanda operativa en esas fechas',
  }, admin)).data;
  assert.equal(rechazada.estado, 'rechazada');
  assert.equal(rechazada.nota_resolucion, 'Alta demanda operativa en esas fechas');

  // 10. Cancelar solicitud propia aprobada en fecha futura (permitido)
  const cancelada = (await api('POST', `/api/solicitudes/${nuevaSol.id}/estado`, { estado: 'cancelada' }, agente)).data;
  assert.equal(cancelada.estado, 'cancelada');

  // Intentar cancelar una solicitud aprobada que ya inició (sembrada 1 o fecha pasada) debe dar 409
  // La solicitud 1 del seed es una vacación que empezó hace 30 días
  const intentoCancelarIniciada = await api('POST', '/api/solicitudes/1/estado', { estado: 'cancelada' }, admin);
  assert.equal(intentoCancelarIniciada.status, 409, 'no se puede cancelar una ausencia que ya inició');


  // 11. Casos de permisos de la auditoría (confirmados):
  // a) Agente intentando editar su propio colaborador (subirse saldo) -> 403
  const resSubirSaldo = await api('PUT', '/api/colaboradores/2', { dias_anuales: 365 }, agente);
  assert.equal(resSubirSaldo.status, 403, 'agente no puede editar colaborador (403)');

  // b) Agente intentando listar todos los colaboradores -> 403
  const resListarColabAgente = await api('GET', '/api/colaboradores', undefined, agente);
  assert.equal(resListarColabAgente.status, 403, 'agente no puede listar colaboradores (403)');

  // c) Agente intentando consultar saldo de otro colaborador -> 403
  const resSaldoOtro = await api('GET', '/api/colaboradores/1/saldo', undefined, agente);
  assert.equal(resSaldoOtro.status, 403, 'agente no puede consultar saldo ajeno (403)');

  // d) Agente consultando solicitud de otra persona (solicitud 3 es de col 1) -> 404
  const resVerAjena = await api('GET', '/api/solicitudes/3', undefined, agente);
  assert.equal(resVerAjena.status, 404, 'solicitud ajena responde 404');

  // e) Agente intentando consultar historial de solicitud de otra persona -> 404
  const resHistorialAjeno = await api('GET', '/api/solicitudes/3/historial', undefined, agente);
  assert.equal(resHistorialAjeno.status, 404, 'historial de solicitud ajena responde 404');

  // f) Agente consultando historial de su propia solicitud (solicitud 2) -> 200
  const resHistorialPropio = await api('GET', '/api/solicitudes/2/historial', undefined, agente);
  assert.equal(resHistorialPropio.status, 200, 'historial propio responde 200');

  // g) Admin consultando historial de cualquier solicitud (solicitud 3) -> 200
  const resHistorialAdmin = await api('GET', '/api/solicitudes/3/historial', undefined, admin);
  assert.equal(resHistorialAdmin.status, 200, 'admin consulta cualquier historial');

  // h) Intento de editar solicitud después de creada por PUT -> 409
  const resPutSolicitud = await api('PUT', '/api/solicitudes/2', { fecha_fin: '2099-12-31' }, agente);
  assert.equal(resPutSolicitud.status, 409, 'solicitud no se edita después de creada (409)');

  // 12. Saldo exacto con fecha de ingreso fija (50 semanas = 12 días ganados)
  const fecha50Semanas = new Date(Date.now() - 50 * 7 * 86400000).toISOString().slice(0, 10);
  const uTest = db.prepare("INSERT INTO usuarios (nombre, correo, clave, rol) VALUES ('Prueba Saldo', 'saldo@correo.cr', 'clave123', 'agente') RETURNING id").get().id;
  const colFijo = db.prepare('INSERT INTO colaboradores (usuario_id, puesto, departamento, fecha_ingreso, dias_anuales) VALUES (?, ?, ?, ?, ?) RETURNING id').get(uTest, 'Puesto Fijo', 'Operaciones', fecha50Semanas, 12);
  const saldoFijo = (await api('GET', `/api/colaboradores/${colFijo.id}/saldo`, undefined, admin)).data;
  assert.equal(saldoFijo.dias_ganados, 12, '50 semanas a 12 días anuales = 12 días ganados exactos');
  assert.equal(saldoFijo.dias_tomados, 0, 'sin vacaciones tomadas');
  assert.equal(saldoFijo.saldo, 12, 'saldo exacto es 12');

  // 13. Resumen y alertas con valores exactos
  const resumen = (await api('GET', '/api/vacaciones-resumen', undefined, agente)).data;
  assert.equal(resumen.pendientes, 1, 'exactamente 1 solicitud pendiente');
  assert.equal(resumen.ausentes_hoy, 1, 'exactamente 1 persona ausente hoy');

  const alertas = (await api('GET', '/api/vacaciones-alertas', undefined, admin)).data;
  assert.ok(alertas.some((a) => a.titulo.includes('pendiente')), 'alerta por solicitud pendiente con más de 2 días');

  // 14. No se eliminan solicitudes (409)
  const del = await api('DELETE', `/api/solicitudes/${nuevaSol.id}`, undefined, admin);
  assert.equal(del.status, 409, 'solicitudes no se eliminan');

  // 15. Exportar CSV de solicitudes (corrección 2)
  // Con admin: 200, content-type CSV y contiene todas las solicitudes (incluye a Directora de Operaciones)
  const resCsvAdmin = await api('GET', '/api/solicitudes/exportar.csv', undefined, admin);
  assert.equal(resCsvAdmin.status, 200, 'admin exporta CSV con éxito (200)');
  assert.match(resCsvAdmin.headers['content-type'], /text\/csv/, 'content-type es text/csv');
  assert.ok(resCsvAdmin.data.includes('Daniela Mora'), 'admin ve solicitudes de otros en CSV');
  assert.ok(resCsvAdmin.data.includes('Esteban Rojas'), 'admin ve solicitudes del agente en CSV');

  // Con agente: 200, content-type CSV y solo sus filas (no aparece otra persona)
  const resCsvAgente = await api('GET', '/api/solicitudes/exportar.csv', undefined, agente);
  assert.equal(resCsvAgente.status, 200, 'agente exporta CSV con éxito (200)');
  assert.match(resCsvAgente.headers['content-type'], /text\/csv/, 'content-type es text/csv para agente');
  assert.ok(!resCsvAgente.data.includes('Daniela Mora'), 'agente no ve solicitudes de otros en CSV');
  assert.ok(resCsvAgente.data.includes('Esteban Rojas'), 'agente ve sus propias solicitudes en CSV');

  // 16. Aislamiento de alertas de vacaciones (corrección 2)
  // Crear una solicitud pendiente de otra persona (colaborador 1) con creado de hace 3 días
  const hace3Dias = new Date(Date.now() - 3 * 86400000).toISOString();
  const solAjenaPendiente = db.prepare(`
    INSERT INTO solicitudes_ausencia (colaborador_id, tipo, fecha_inicio, fecha_fin, dias_habiles, motivo, estado, creado)
    VALUES (?, 'vacaciones', '2027-04-05', '2027-04-09', 5, 'Vacaciones pendientes de otra persona', 'pendiente', ?)
    RETURNING id
  `).get(1, hace3Dias).id;

  // El admin ve la alerta
  const resAlertasAdmin = await api('GET', '/api/vacaciones-alertas', undefined, admin);
  assert.equal(resAlertasAdmin.status, 200, 'admin consulta alertas (200)');
  assert.ok(resAlertasAdmin.data.some((a) => a.to?.includes(String(solAjenaPendiente))), 'admin ve la alerta de solicitud ajena pendiente');

  // El agente no tiene acceso a las alertas de jefatura (403)
  const resAlertasAgente = await api('GET', '/api/vacaciones-alertas', undefined, agente);
  assert.equal(resAlertasAgente.status, 403, 'agente no ve alertas ajenas (403)');
});

test('vacaciones: actividad sembrada (historial, transiciones válidas y fechas coherentes)', async (t) => {
  const { db, api, entrar } = await abrirApp(t, ['vacaciones']);
  const admin = await entrar('admin@correo.cr', 'clave-admin-1');

  // Historial de la solicitud 1 (aprobada)
  const hist1 = (await api('GET', '/api/solicitudes/1/historial', undefined, admin)).data;
  assert.equal(hist1.length, 2, 'solicitud 1 aprobada debe tener 2 registros de historial');
  assert.deepEqual(hist1.map((h) => h.accion), ['estado', 'creacion'], 'en ese orden: estado y creacion');
  assert.equal(hist1[0].detalle, 'pendiente → aprobada');
  assert.match(hist1[1].detalle, /^Solicitud de vacaciones/);

  // Historial de la solicitud 2 (pendiente) solo tiene creacion
  const hist2 = (await api('GET', '/api/solicitudes/2/historial', undefined, admin)).data;
  assert.equal(hist2.length, 1, 'solicitud 2 pendiente solo tiene 1 registro');
  assert.equal(hist2[0].accion, 'creacion');

  // Todas las fechas sembradas en historial son >= fecha de creacion de la solicitud y <= ahora
  const ahora = new Date().toISOString();
  const filas = db.prepare("SELECT h.*, s.creado, s.fecha_inicio FROM historial h JOIN solicitudes_ausencia s ON s.id = h.entidad_id WHERE h.entidad = 'solicitudes_ausencia'").all();
  assert.ok(filas.length >= 5, 'al menos 5 eventos de historial sembrados');
  for (const h of filas) {
    assert.ok(h.fecha >= h.creado, `historial ${h.id} fecha (${h.fecha}) debe ser >= creado (${h.creado})`);
    assert.ok(h.fecha <= ahora, `historial ${h.id} fecha (${h.fecha}) no puede ser posterior a ahora`);
    if (h.accion === 'estado') {
      assert.equal(h.detalle, 'pendiente → aprobada', 'transición permitida por flujoAusencias');
    }
  }
});
