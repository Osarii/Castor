import test from 'node:test';
import assert from 'node:assert/strict';
import { abrirApp } from './modulos-apoyo.js';

test('facturacion: líneas, totales backend, pagos, saldo 0 a pagada, bloqueo de anular con pagos y vencidas', async (t) => {
  const { api, entrar } = await abrirApp(t, ['facturacion']);
  const admin = await entrar('admin@correo.cr', 'clave-admin-1');
  const agente = await entrar('agente@correo.cr', 'clave-agente-1');

  // 1. Requiere sesión
  assert.equal((await api('GET', '/api/facturas')).status, 401);

  // 2. Sembrado inicial verificado
  const sembradas = (await api('GET', '/api/facturas', undefined, agente)).data;
  assert.equal(sembradas.total, 4);

  // La factura 1 sembrada venció hace 5 días
  const facVencida = sembradas.datos.find((f) => f.numero === 'FAC-0001');
  assert.ok(facVencida);
  assert.equal(facVencida.vencida, 1, 'se calcula como vencida');

  // 3. Crear factura con líneas y verificar cálculo de IVA (13%) y totales
  const nuevaFac = (await api('POST', '/api/facturas', {
    cliente_id: 1,
    fecha_emision: '2026-10-20',
    fecha_vencimiento: '2026-11-20',
    notas: 'Servicios mensuales de TI',
    lineas: [
      { descripcion: 'Soporte de servidores', cantidad: 2, precio_unitario: 50000, aplica_iva: true },
      { descripcion: 'Manual de usuario (exento)', cantidad: 1, precio_unitario: 20000, aplica_iva: false },
    ],
  }, agente)).data;

  assert.ok(nuevaFac.numero.startsWith('FAC-'));
  assert.equal(nuevaFac.estado, 'borrador');
  // Subtotal = (2 * 50000) + (1 * 20000) = 120000
  assert.equal(nuevaFac.subtotal, 120000);
  // Impuesto = 100000 * 0.13 = 13000
  assert.equal(nuevaFac.impuesto, 13000);
  // Total = 133000, Saldo = 133000
  assert.equal(nuevaFac.total, 133000);
  assert.equal(nuevaFac.saldo, 133000);

  // 4. No se pueden registrar pagos en borrador (409)
  const pagoBorrador = await api('POST', `/api/facturas/${nuevaFac.id}/pagos`, {
    monto: 50000,
    metodo: 'sinpe_movil',
  }, agente);
  assert.equal(pagoBorrador.status, 409, 'borrador no admite pagos');

  // 5. Emitir factura (borrador -> emitida)
  const emitida = (await api('POST', `/api/facturas/${nuevaFac.id}/estado`, { estado: 'emitida' }, agente)).data;
  assert.equal(emitida.estado, 'emitida');

  // Solo admin anula (agente recibe 403)
  const intentoAnularAgente = await api('POST', `/api/facturas/${nuevaFac.id}/estado`, { estado: 'anulada' }, agente);
  assert.equal(intentoAnularAgente.status, 403, 'solo admin anula');

  // PUT sobre factura emitida responde 409 (solo se edita en borrador)
  const intentoPutEmitida = await api('PUT', `/api/facturas/${nuevaFac.id}`, { notas: 'Cambio indebido' }, admin);
  assert.equal(intentoPutEmitida.status, 409, 'factura emitida no se puede editar por PUT (409)');

  // 6. Registrar pago que supera el saldo (409)
  const pagoExcesivo = await api('POST', `/api/facturas/${nuevaFac.id}/pagos`, {
    monto: 200000,
    metodo: 'transferencia',
  }, agente);
  assert.equal(pagoExcesivo.status, 409, 'pago no puede superar saldo');

  // 7. Pago parcial
  const pago1 = (await api('POST', `/api/facturas/${nuevaFac.id}/pagos`, {
    monto: 33000,
    metodo: 'sinpe_movil',
    referencia: 'SINPE-123456',
  }, agente)).data;
  assert.equal(pago1.factura.saldo, 100000);
  assert.equal(pago1.factura.estado, 'emitida');

  // 8. Intentar anular factura con pagos registrados (debe dar 409 incluso con rol admin)
  const resAnularConPagos = await api('POST', `/api/facturas/${nuevaFac.id}/estado`, { estado: 'anulada' }, admin);
  assert.equal(resAnularConPagos.status, 409, 'factura con pagos no se puede anular');

  // 9. Segundo pago que liquida el saldo restante a 0 -> pasa automáticamente a 'pagada'
  const pago2 = (await api('POST', `/api/facturas/${nuevaFac.id}/pagos`, {
    monto: 100000,
    metodo: 'transferencia',
    referencia: 'TR-778899',
  }, agente)).data;
  assert.equal(pago2.factura.saldo, 0);
  assert.equal(pago2.factura.estado, 'pagada', 'saldo 0 pasa automáticamente a pagada');

  // 10. Historial contiene creación, emisión y pagos
  const historial = (await api('GET', `/api/facturas/${nuevaFac.id}/historial`, undefined, admin)).data;
  assert.ok(historial.some((h) => h.accion === 'creacion'));
  assert.ok(historial.some((h) => h.accion === 'estado' && h.detalle.includes('emitida')));
  assert.ok(historial.some((h) => h.accion === 'pago'));

  // 11. Resumen y alertas con valores exactos
  const resumen = (await api('GET', '/api/facturacion-resumen', undefined, admin)).data;
  assert.equal(resumen.por_cobrar, 165550, 'total por cobrar exacto (FAC-0001: 96.050 + FAC-0002: 69.500)');
  assert.equal(resumen.vencido, 96050, 'saldo vencido exacto (FAC-0001: 96.050)');
  assert.equal(resumen.cobrado_mes, 289500, 'cobrado del mes exacto (100.000 + 56.500 + 33.000 + 100.000)');
  assert.equal(resumen.facturas_emitidas, 4, '4 facturas emitidas en total');

  const alertas = (await api('GET', '/api/facturacion-alertas', undefined, admin)).data;
  assert.ok(alertas.some((a) => a.titulo.includes('FAC-0001 vencida')));

  // 12. Reporte de cobrado por mes con valor exacto
  const reporte = (await api('GET', '/api/facturacion-reporte?periodo=mes', undefined, admin)).data;
  assert.equal(reporte.total, 289500, 'total cobrado en el reporte mensual exacto');

  // 13. Las facturas no se eliminan (409)
  const del = await api('DELETE', `/api/facturas/${nuevaFac.id}`, undefined, admin);
  assert.equal(del.status, 409, 'facturas no se eliminan');
});

test('facturacion: actividad sembrada (historial de facturas, pagos y transiciones)', async (t) => {
  const { db, api, entrar } = await abrirApp(t, ['facturacion']);
  const admin = await entrar('admin@correo.cr', 'clave-admin-1');

  // Historial de FAC-0003 (id 3)
  const hist3 = (await api('GET', '/api/facturas/3/historial', undefined, admin)).data;
  assert.equal(hist3.length, 4, 'FAC-0003 debe tener 4 registros en historial');
  assert.deepEqual(hist3.map((h) => h.accion), ['pago', 'estado', 'estado', 'creacion'], 'del más reciente al más viejo');
  assert.match(hist3[0].detalle, /Pago de ₡56500.*Factura cancelada en su totalidad/);
  assert.equal(hist3[1].detalle, 'emitida → pagada');
  assert.equal(hist3[2].detalle, 'borrador → emitida');
  assert.equal(hist3[3].detalle, 'Factura FAC-0003 creada en borrador por ₡56500');

  // Historial de FAC-0004 (borrador) solo tiene creacion
  const hist4 = (await api('GET', '/api/facturas/4/historial', undefined, admin)).data;
  assert.equal(hist4.length, 1);
  assert.equal(hist4[0].accion, 'creacion');

  // Fechas coherentes y no en el futuro
  const ahora = new Date().toISOString();
  const todos = db.prepare("SELECT h.*, f.fecha_emision FROM historial h JOIN facturas f ON f.id = h.entidad_id WHERE h.entidad = 'facturas'").all();
  assert.ok(todos.length >= 8, 'al menos 8 registros de historial sembrados');
  for (const h of todos) {
    assert.ok(h.fecha <= ahora, `historial ${h.id} fecha (${h.fecha}) no puede ser posterior a ahora`);
    if (h.accion === 'estado') {
      assert.ok(['borrador → emitida', 'emitida → pagada'].includes(h.detalle), 'transición permitida por flujoFacturas');
    }
  }
});
