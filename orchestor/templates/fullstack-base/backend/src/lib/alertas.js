import express from 'express';

// Alertas calculadas por el backend para el panel «Requiere atención».
//   app.use('/api/alertas', crearAlertas(db, [
//     { tipo: 'stock_minimo', tono: 'aviso', icono: 'alerta',
//       sql: 'SELECT id, nombre, stock, stock_minimo FROM productos WHERE stock <= stock_minimo',
//       titulo: (f) => `${f.nombre}: quedan ${f.stock}`, descripcion: (f) => `Mínimo ${f.stock_minimo}`,
//       enlace: (f) => `/productos?id=${f.id}` },
//   ]))
// GET → [{ id, tipo, tono, icono, titulo, descripcion, enlace }] lista lista para ListaPendientes.
export function calcularAlertas(db, definiciones) {
  return definiciones.flatMap((def) => db.prepare(def.sql).all().map((fila) => ({
    id: `${def.tipo}-${fila.id}`,
    tipo: def.tipo,
    tono: def.tono || 'aviso',
    icono: def.icono || 'alerta',
    titulo: def.titulo(fila),
    descripcion: def.descripcion ? def.descripcion(fila) : null,
    to: def.enlace ? def.enlace(fila) : null,
  })));
}

export function crearAlertas(db, definiciones) {
  const router = express.Router();
  router.get('/', (req, res) => res.json(calcularAlertas(db, definiciones)));
  return router;
}
