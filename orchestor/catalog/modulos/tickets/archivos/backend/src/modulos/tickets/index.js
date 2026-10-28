import express from 'express';
import { requiereSesion, requiereRol } from '../../lib/auth.js';
import { crearRecurso, crearResumen } from '../../lib/recurso.js';
import { crearFlujo, rutasFlujo } from '../../lib/estados.js';
import { prepararHistorial, registrarHistorial } from '../../lib/historial.js';
import { crearAlertas } from '../../lib/alertas.js';
import { crearError } from '../../lib/errores.js';
import { validar } from '../../lib/validar.js';

// Módulo tickets (catálogo de Castor): mesa de ayuda / Help Desk (idea 7 del PDF).
//   /api/tickets               CRUD con búsqueda, filtros (estado, prioridad, agente_id) y CSV
//   /api/tickets/:id/estado    flujo abierto → en_proceso → resuelto → cerrado (solo admin cierra)
//   /api/tickets/:id/asignar   asigna un agente (solo admin)
//   /api/tickets/:id/comentarios  comentarios del caso
//   /api/tickets/:id/historial    cambios de estado, asignaciones y comentarios
//   /api/tickets-resumen       métricas: activos, fuera de SLA, horas promedio hasta resolver
//   /api/tickets-alertas       tickets activos fuera del SLA
// Ajustes: SLA_HORAS y las transiciones del flujo.
export const SLA_HORAS = 24;

export const flujoTickets = crearFlujo({
  tabla: 'tickets',
  nombre: 'Ticket',
  transiciones: {
    abierto: ['en_proceso'],
    en_proceso: ['resuelto', 'abierto'],
    resuelto: ['cerrado', 'en_proceso'],
    cerrado: [],
  },
  roles: { cerrado: ['admin'] },
  alCambiar: (db, ticket, nuevo) => {
    const ahora = new Date().toISOString();
    if (nuevo === 'resuelto') db.prepare('UPDATE tickets SET resuelto = ?, actualizado = ? WHERE id = ?').run(ahora, ahora, ticket.id);
    else db.prepare('UPDATE tickets SET actualizado = ? WHERE id = ?').run(ahora, ticket.id);
  },
});

const ESQUEMA = {
  titulo: { tipo: 'texto', requerido: true, max: 120, etiqueta: 'Título' },
  descripcion: { tipo: 'texto', max: 2000, etiqueta: 'Descripción' },
  solicitante: { tipo: 'texto', requerido: true, max: 80, etiqueta: 'Solicitante' },
  prioridad: { tipo: 'opcion', opciones: ['baja', 'media', 'alta'], defecto: 'media', etiqueta: 'Prioridad' },
};

export default {
  id: 'tickets',
  dependencias: ['auth'],
  esquema: `
    CREATE TABLE IF NOT EXISTS tickets (
      id INTEGER PRIMARY KEY,
      titulo TEXT NOT NULL,
      descripcion TEXT,
      solicitante TEXT NOT NULL,
      prioridad TEXT NOT NULL DEFAULT 'media' CHECK (prioridad IN ('baja', 'media', 'alta')),
      estado TEXT NOT NULL DEFAULT 'abierto',
      agente_id INTEGER REFERENCES usuarios(id),
      creado TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
      actualizado TEXT,
      resuelto TEXT
    );
    CREATE TABLE IF NOT EXISTS comentarios (
      id INTEGER PRIMARY KEY,
      ticket_id INTEGER NOT NULL REFERENCES tickets(id) ON DELETE CASCADE,
      usuario_id INTEGER REFERENCES usuarios(id),
      texto TEXT NOT NULL,
      fecha TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
    );
  `,
  preparar(db) {
    prepararHistorial(db);
  },
  sembrar(db) {
    if (db.prepare('SELECT COUNT(*) AS n FROM tickets').get().n > 0) return;
    const hace = (h) => new Date(Date.now() - h * 3600000).toISOString();
    const admin = db.prepare("SELECT id, nombre FROM usuarios WHERE rol = 'admin' ORDER BY id LIMIT 1").get();
    const agente = db.prepare("SELECT id, nombre FROM usuarios WHERE rol = 'agente' ORDER BY id LIMIT 1").get();
    const agenteId = agente?.id ?? null;

    const insertar = db.prepare('INSERT INTO tickets (titulo, descripcion, solicitante, prioridad, estado, agente_id, creado, resuelto) VALUES (?, ?, ?, ?, ?, ?, ?, ?)');
    const t1 = insertar.run('No imprime la impresora de recepción', 'Muestra error de papel atascado.', 'Hotel Arenal', 'alta', 'abierto', null, hace(30), null);
    const t2 = insertar.run('Correo rebotado en ventas', 'Los correos a clientes vuelven con error 550.', 'Ferretería El Roble', 'media', 'abierto', null, hace(3), null);
    const t3 = insertar.run('Licencia de antivirus vencida', null, 'Clínica Santa Ana', 'alta', 'en_proceso', agenteId, hace(52), null);
    const t4 = insertar.run('Usuario nuevo para contabilidad', null, 'Soda La Esquina', 'baja', 'en_proceso', agenteId, hace(8), null);
    const t5 = insertar.run('Wifi lento en la sala de juntas', null, 'Coopetarrazú', 'media', 'resuelto', agenteId, hace(70), hace(50));

    if (!admin || !agente) return;

    const insertarHistorial = db.prepare('INSERT INTO historial (entidad, entidad_id, accion, detalle, usuario_id, fecha) VALUES (?, ?, ?, ?, ?, ?)');
    const insertarComentario = db.prepare('INSERT INTO comentarios (ticket_id, usuario_id, texto, fecha) VALUES (?, ?, ?, ?)');

    // Ticket #3 («Licencia de antivirus vencida», en proceso desde hace 52 h):
    // Asignación por el admin, cambio de estado del agente y comentario del agente unas 2 h después de crearse.
    insertarHistorial.run('tickets', t3.lastInsertRowid, 'asignacion', `Asignado a ${agente.nombre}`, admin.id, hace(51));
    insertarHistorial.run('tickets', t3.lastInsertRowid, 'estado', 'abierto → en_proceso', agente.id, hace(50));
    insertarComentario.run(t3.lastInsertRowid, agente.id, 'Cotización de renovación solicitada al proveedor de antivirus.', hace(50));

    // Ticket #4 («Usuario nuevo para contabilidad», en proceso desde hace 8 h):
    // Asignación y cambio de estado del agente unos 30 min después de crearse, sin comentario.
    insertarHistorial.run('tickets', t4.lastInsertRowid, 'asignacion', `Asignado a ${agente.nombre}`, admin.id, hace(7.7));
    insertarHistorial.run('tickets', t4.lastInsertRowid, 'estado', 'abierto → en_proceso', agente.id, hace(7.5));

    // Ticket #5 («Wifi lento en la sala de juntas», resuelto):
    // Asignación, cambio de estado a en_proceso, comentario del agente unas 4 h después de crearse y cambio a resuelto con fecha hace(50).
    insertarHistorial.run('tickets', t5.lastInsertRowid, 'asignacion', `Asignado a ${agente.nombre}`, admin.id, hace(68));
    insertarHistorial.run('tickets', t5.lastInsertRowid, 'estado', 'abierto → en_proceso', agente.id, hace(66));
    insertarComentario.run(t5.lastInsertRowid, agente.id, 'Canal 5 GHz reconfigurado en punto de acceso principal.', hace(66));
    insertarHistorial.run('tickets', t5.lastInsertRowid, 'estado', 'en_proceso → resuelto', agente.id, hace(50));
  },
  montar(app, db) {
    const sesion = requiereSesion(db);

    const leer = (id) => db.prepare('SELECT * FROM tickets WHERE id = ?').get(id);
    const extra = express.Router();
    extra.post('/:id/asignar', requiereRol('admin'), (req, res) => {
      const id = Number(req.params.id);
      const ticket = leer(id);
      if (!ticket) throw crearError(404, 'Ticket no encontrado');
      const { agente_id: agenteId } = validar(req.body, { agente_id: { tipo: 'id', requerido: true, etiqueta: 'Agente' } });
      const agente = db.prepare("SELECT id, nombre FROM usuarios WHERE id = ? AND activo = 1 AND rol IN ('agente', 'admin')").get(agenteId);
      if (!agente) throw crearError(409, 'El agente no existe o está inactivo', { agente_id: 'Selecciona un agente activo' });
      db.prepare('UPDATE tickets SET agente_id = ?, actualizado = ? WHERE id = ?').run(agenteId, new Date().toISOString(), id);
      registrarHistorial(db, { entidad: 'tickets', entidadId: id, accion: 'asignacion', detalle: `Asignado a ${agente.nombre}`, usuarioId: req.usuario.id });
      res.json(leer(id));
    });
    extra.get('/:id/comentarios', (req, res) => {
      res.json(db.prepare(`
        SELECT c.*, u.nombre AS usuario FROM comentarios c LEFT JOIN usuarios u ON u.id = c.usuario_id
        WHERE c.ticket_id = ? ORDER BY c.fecha ASC, c.id ASC
      `).all(Number(req.params.id)));
    });
    extra.post('/:id/comentarios', (req, res) => {
      const id = Number(req.params.id);
      const ticket = leer(id);
      if (!ticket) throw crearError(404, 'Ticket no encontrado');
      if (ticket.estado === 'cerrado') throw crearError(409, 'El ticket está cerrado; no admite comentarios');
      const { texto } = validar(req.body, { texto: { tipo: 'texto', requerido: true, max: 2000, etiqueta: 'Comentario' } });
      const comentario = db.prepare('INSERT INTO comentarios (ticket_id, usuario_id, texto) VALUES (?, ?, ?) RETURNING *').get(id, req.usuario.id, texto);
      registrarHistorial(db, { entidad: 'tickets', entidadId: id, accion: 'comentario', detalle: 'Comentario agregado', usuarioId: req.usuario.id });
      res.status(201).json({ ...comentario, usuario: req.usuario.nombre });
    });

    app.use('/api/tickets', sesion, rutasFlujo(db, flujoTickets), extra, crearRecurso(db, {
      tabla: 'tickets',
      nombre: 'Ticket',
      esquema: ESQUEMA,
      seleccion: 'tickets.*, usuarios.nombre AS agente',
      desde: 'tickets LEFT JOIN usuarios ON usuarios.id = tickets.agente_id',
      buscarEn: ['tickets.titulo', 'tickets.solicitante', 'tickets.descripcion'],
      ordenables: ['tickets.creado', 'tickets.prioridad', 'tickets.titulo'],
      ordenDefecto: 'tickets.creado DESC',
      filtros: ['tickets.estado', 'tickets.prioridad', 'tickets.agente_id'],
      columnasCsv: [
        { campo: 'id', titulo: 'Número' }, { campo: 'titulo', titulo: 'Título' }, { campo: 'solicitante', titulo: 'Solicitante' },
        { campo: 'prioridad', titulo: 'Prioridad' }, { campo: 'estado', titulo: 'Estado' }, { campo: 'agente', titulo: 'Agente' },
        { campo: 'creado', titulo: 'Creado' }, { campo: 'resuelto', titulo: 'Resuelto' },
      ],
      reglas: {
        alEliminar: () => { throw crearError(409, 'Los tickets no se eliminan; ciérralos para conservar el historial'); },
      },
    }));

    app.use('/api/tickets-resumen', sesion, crearResumen(db, {
      activos: "SELECT COUNT(*) AS valor FROM tickets WHERE estado IN ('abierto', 'en_proceso')",
      fuera_sla: `SELECT COUNT(*) AS valor FROM tickets WHERE estado IN ('abierto', 'en_proceso') AND creado < strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-${SLA_HORAS} hours')`,
      resueltos: "SELECT COUNT(*) AS valor FROM tickets WHERE estado IN ('resuelto', 'cerrado')",
      horas_promedio_resolucion: 'SELECT ROUND(AVG((julianday(resuelto) - julianday(creado)) * 24), 1) AS valor FROM tickets WHERE resuelto IS NOT NULL',
    }));

    app.use('/api/tickets-alertas', sesion, crearAlertas(db, [{
      tipo: 'sla',
      tono: 'error',
      icono: 'alerta',
      sql: `SELECT id, titulo, solicitante, prioridad FROM tickets WHERE estado IN ('abierto', 'en_proceso')
            AND creado < strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-${SLA_HORAS} hours') ORDER BY creado ASC`,
      titulo: (t) => `#${t.id} fuera de SLA`,
      descripcion: (t) => `${t.titulo} · ${t.solicitante}`,
      enlace: (t) => `/tickets?id=${t.id}`,
    }]));
  },
};
