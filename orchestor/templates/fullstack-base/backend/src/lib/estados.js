import express from 'express';
import { crearError, noEncontrado } from './errores.js';
import { registrarHistorial, leerHistorial } from './historial.js';

// Flujo de estados de una tabla con columna `estado`.
//   const flujo = crearFlujo({
//     tabla: 'tickets', nombre: 'Ticket',
//     transiciones: { abierto: ['en_proceso', 'cerrado'], en_proceso: ['resuelto', 'abierto'], resuelto: ['cerrado', 'en_proceso'], cerrado: [] },
//     roles: { cerrado: ['admin'] },            // opcional: quién puede llevar a cada estado
//     alCambiar: (db, registro, nuevo) => {},   // opcional: efectos (por ejemplo fecha de cierre)
//   });
//   app.use('/api/tickets', requiereSesion(db), rutasFlujo(db, flujo), crearRecurso(db, {...}));
// rutasFlujo agrega POST /:id/estado { estado, nota } y GET /:id/historial, y registra cada cambio.
export function crearFlujo({ tabla, nombre = 'Registro', transiciones, roles = {}, alCambiar }) {
  const estados = Object.keys(transiciones);
  return {
    tabla,
    nombre,
    estados,
    transiciones,
    siguientes(actual, usuario) {
      return (transiciones[actual] || []).filter((e) => !roles[e] || (usuario && roles[e].includes(usuario.rol)));
    },
    transicionar(db, id, nuevo, { usuario = null, nota = null } = {}) {
      if (!estados.includes(nuevo)) throw crearError(400, `Estado desconocido: ${nuevo}`, { estado: 'Estado no válido' });
      db.exec('BEGIN');
      try {
        const registro = db.prepare(`SELECT * FROM ${tabla} WHERE id = ?`).get(id);
        if (!registro) throw noEncontrado(nombre);
        if (!(transiciones[registro.estado] || []).includes(nuevo)) {
          throw crearError(409, `No se puede pasar de «${registro.estado}» a «${nuevo}»`);
        }
        if (roles[nuevo] && !(usuario && roles[nuevo].includes(usuario.rol))) {
          throw crearError(403, 'Tu rol no puede aplicar este cambio de estado');
        }
        db.prepare(`UPDATE ${tabla} SET estado = ? WHERE id = ?`).run(nuevo, id);
        alCambiar?.(db, registro, nuevo);
        registrarHistorial(db, {
          entidad: tabla,
          entidadId: id,
          accion: 'estado',
          detalle: `${registro.estado} → ${nuevo}${nota ? ` · ${nota}` : ''}`,
          usuarioId: usuario?.id ?? null,
        });
        db.exec('COMMIT');
        return db.prepare(`SELECT * FROM ${tabla} WHERE id = ?`).get(id);
      } catch (err) {
        db.exec('ROLLBACK');
        throw err;
      }
    },
  };
}

export function rutasFlujo(db, flujo) {
  const router = express.Router();
  router.post('/:id/estado', (req, res) => {
    const id = Number(req.params.id);
    if (!Number.isInteger(id) || id <= 0) throw crearError(400, 'Identificador inválido');
    const nota = typeof req.body?.nota === 'string' ? req.body.nota.trim().slice(0, 300) : null;
    res.json(flujo.transicionar(db, id, req.body?.estado, { usuario: req.usuario, nota: nota || null }));
  });
  router.get('/:id/historial', (req, res) => {
    res.json(leerHistorial(db, flujo.tabla, Number(req.params.id)));
  });
  router.get('/flujo', (req, res) => {
    res.json({ estados: flujo.estados, transiciones: flujo.transiciones });
  });
  return router;
}
