import express from 'express';
import { crearError } from './errores.js';

// Reportes por periodo calculados en SQL.
//   app.use('/api/reportes/ventas', crearReporte(db, { tabla: 'ventas', fecha: 'fecha', valor: 'SUM(monto)' }))
//   GET ?desde=2026-10-01&hasta=2026-10-31&periodo=dia|semana|mes
//   → { periodo, desde, hasta, filas: [{ periodo: '2026-10-01', valor }], total }
// `donde` (opcional) agrega una condición fija, por ejemplo "estado = 'pagada'".
const FORMATOS = { dia: '%Y-%m-%d', semana: '%Y-S%W', mes: '%Y-%m' };
const FECHA = /^\d{4}-\d{2}-\d{2}$/;

export function agruparPorPeriodo(db, { tabla, fecha, valor = 'COUNT(*)', donde = '' }, { desde, hasta, periodo = 'dia' }) {
  if (!FORMATOS[periodo]) throw crearError(400, 'Periodo inválido', { periodo: 'Usa dia, semana o mes' });
  if (!FECHA.test(desde) || !FECHA.test(hasta) || desde > hasta) throw crearError(400, 'Rango de fechas inválido', { desde: 'Revisa el rango de fechas' });
  const filas = db.prepare(`
    SELECT strftime('${FORMATOS[periodo]}', ${fecha}) AS periodo, ${valor} AS valor
    FROM ${tabla}
    WHERE date(${fecha}) BETWEEN ? AND ? ${donde ? `AND (${donde})` : ''}
    GROUP BY 1 ORDER BY 1
  `).all(desde, hasta);
  const total = filas.reduce((suma, f) => suma + (Number(f.valor) || 0), 0);
  return { periodo, desde, hasta, filas, total };
}

export function crearReporte(db, config) {
  const router = express.Router();
  router.get('/', (req, res) => {
    const hoy = new Date().toISOString().slice(0, 10);
    const hace30 = new Date(Date.now() - 29 * 86400000).toISOString().slice(0, 10);
    res.json(agruparPorPeriodo(db, config, {
      desde: req.query.desde || hace30,
      hasta: req.query.hasta || hoy,
      periodo: req.query.periodo || 'dia',
    }));
  });
  return router;
}
