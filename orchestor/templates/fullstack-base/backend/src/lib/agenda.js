import { crearError } from './errores.js';

// Reservas sin traslapes. Las fechas son texto ISO local 'AAAA-MM-DDTHH:MM' (tipo 'fechahora' en validar).
//   reglas: sinTraslapes({ tabla: 'citas', recurso: 'profesional_id', ignorarEstados: ['cancelada'] })
// devuelve { alCrear, alActualizar } para pasar en `reglas` de crearRecurso.
export function validarRango(inicio, fin) {
  if (!inicio || !fin || inicio >= fin) {
    throw crearError(400, 'El fin debe ser posterior al inicio', { fin: 'Debe ser posterior al inicio' });
  }
}

export function buscarTraslape(db, { tabla, recurso, inicio = 'inicio', fin = 'fin', ignorarEstados = [] }, { recursoId, desde, hasta, excluirId = null }) {
  const filtroEstados = ignorarEstados.length ? `AND estado NOT IN (${ignorarEstados.map(() => '?').join(', ')})` : '';
  return db.prepare(`
    SELECT * FROM ${tabla}
    WHERE ${recurso} = ? AND ${inicio} < ? AND ${fin} > ? AND (? IS NULL OR id <> ?) ${filtroEstados}
    LIMIT 1
  `).get(recursoId, hasta, desde, excluirId, excluirId, ...ignorarEstados);
}

export function sinTraslapes(config) {
  const { recurso, inicio = 'inicio', fin = 'fin', mensaje = 'Ese horario ya está ocupado' } = config;
  const comprobar = (db, datos, excluirId) => {
    validarRango(datos[inicio], datos[fin]);
    const choque = buscarTraslape(db, config, { recursoId: datos[recurso], desde: datos[inicio], hasta: datos[fin], excluirId });
    if (choque) {
      throw crearError(409, `${mensaje} (${choque[inicio].slice(11, 16)}–${choque[fin].slice(11, 16)})`, { [inicio]: mensaje });
    }
  };
  return {
    alCrear: (db, datos) => comprobar(db, datos, null),
    alActualizar: (db, id, datos, actual) => comprobar(db, { ...actual, ...datos }, id),
  };
}
